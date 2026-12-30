//! A UI Schema form drawn with egui: the translated React widgets (UI Schema's `react` and `ds-material` packages, with
//! the demo's binding) rendered by the Rust React runtime, Material UI's parts drawn with egui-material3.
//!
//! Hand-written (not generated): part of the release template in convert/src/steps/writers/rust-api/. It only builds
//! the root element and hands it to the egui adapter; every widget, plugin and validator under it is translated code.
use crate::adapters;
use crate::rt::{self, V};
use crate::support::{Error, Key, Result, Value};
use std::cell::RefCell;
use std::rc::Rc;

/// One form: a JSON Schema (and optional starting data), drawn each frame with [`Form::show`].
///
/// The form keeps its state (what was typed, validity) between frames, as a mounted React tree does. Several forms can
/// be shown at once, each with its own state (as several React roots); dropping a form unmounts it alone.
pub struct Form {
    root: V,
    values: Rc<RefCell<Heard>>,
    validity: Rc<RefCell<Heard>>,
    // room kept above the form for its first field's raised label, decided on its first draw (see show)
    label_room: Option<f32>,
}

/// how far an outlined field's raised label reaches above the field's box (Material's notched label: 12px text
/// centred on the outline, so half its 16px line)
const RAISED_LABEL: f32 = 8.0;

impl Form {
    /// A form for `schema` (a JSON Schema as a [`Value`], for example from [`Value::from_json`]).
    pub fn new(schema: &Value) -> Result<Form> { Form::with(schema, None, false) }
    /// A form for `schema` starting from `data`, showing validity messages from the start when `show_validity`.
    pub fn with(schema: &Value, data: Option<&Value>, show_validity: bool) -> Result<Form> {
        let mut screen = vec![("schema", schema.0.clone()), ("showValidity", V::Bool(show_validity))];
        if let Some(d) = data { screen.push(("data", d.0.clone())); }
        Form::from_screen(&Value(rt::obj(screen)))
    }
    /// A form like [`Form::with`] that also validates with `validators`, after the standard set: UI Schema's optional
    /// validators (such as `ui_schema_rust_json_schema::email_validator()?`, which checks `format: "email"`) and the
    /// app's own, each a validator value as UI Schema's `Validator([...])` takes it. Format checks are off unless one
    /// is passed here, as in the original.
    /// Each validator is a [`Value`] or a typed one, such as the `EmailValidator` that `email_validator()` gives.
    pub fn with_validators<T: crate::support::IntoJs + Clone>(schema: &Value, data: Option<&Value>, show_validity: bool, validators: &[T]) -> Result<Form> {
        let mut screen = vec![("schema", schema.0.clone()), ("showValidity", V::Bool(show_validity)), ("validators", rt::arr(validators.iter().map(|v| v.clone().into_js()).collect()))];
        if let Some(d) = data { screen.push(("data", d.0.clone())); }
        Form::from_screen(&Value(rt::obj(screen)))
    }
    /// A form from a screen value `{schema, data?, showValidity?, look?, validators?}` (the shape of the demo's screen files); `look: "bootstrap"` draws it with ds-bootstrap's binding and Bootstrap's look, Material UI's otherwise.
    pub fn from_screen(screen: &Value) -> Result<Form> {
        // the store's values and validity as the store keeps them (Immutable, shared with the store): plain JSON is made
        // from them only when asked for, once per new value, not on every render
        let values = Rc::new(RefCell::new(Heard::default()));
        let seen = values.clone();
        let on_store = rt::native(move |args: &[V]| { seen.borrow_mut().hear(rt::arg(args, 0)); Ok(V::Undef) });
        let validity = Rc::new(RefCell::new(Heard::default()));
        let heard = validity.clone();
        let on_validity = rt::native(move |args: &[V]| { heard.borrow_mut().hear(rt::arg(args, 0)); Ok(V::Undef) });
        let props = rt::obj(vec![("screen", screen.0.clone()), ("onStoreRaw", on_store), ("onValidityRaw", on_validity)]);
        let component = rt::export_value(crate::model::p_ao_screen_host_color_src_index_Screen, "Screen", "ao_screen_host_color_src_index_Screen");
        let root = crate::support::run(|| adapters::react::element(&[component, props]))?.0;
        Ok(Form { root, values, validity, label_room: None })
    }
    /// Draws the form into `ui` (call once per frame).
    ///
    /// A form drawn at the very top of something that clips (a panel, a scroll area, a window) starts as far down as
    /// its first field's raised label needs, so the label is never cut; with room above it the form starts where it
    /// is put. The room is decided on the first draw and kept, so scrolling never moves the form.
    pub fn show(&mut self, ui: &mut egui::Ui) -> Result<()> {
        let room = *self.label_room.get_or_insert_with(|| (RAISED_LABEL - (ui.cursor().min.y - ui.clip_rect().min.y).max(0.0)).max(0.0));
        if room > 0.0 { ui.add_space(room); }
        let root = self.root.clone();
        crate::support::run(move || adapters::egui::draw(ui, &root).map(|_| V::Undef)).map(|_| ())
    }
    /// The form's values now, as plain JSON values.
    pub fn values(&self) -> Value { self.values.borrow_mut().plain() }
    /// The form's validity now, as UI Schema's store keeps it: per field (by its keys) `__valid` and `errors`, plain JSON.
    pub fn validity(&self) -> Value { self.validity.borrow_mut().plain() }
    /// Whether every field is valid now: no node of [`Form::validity`] has `valid: false` (the root's own `valid`
    /// stays `true` while a child is invalid, so the whole tree is read).
    pub fn is_valid(&self) -> bool { !walk_invalid(&self.validity().0) }
    /// Every validation error now, field by field in the schema's order: where it is (`path`, and
    /// [`FieldError::pointer`] as a JSON Pointer), the validator's error name (`"min-length"`, `"required"`, ...: the
    /// keys ds-material's messages are looked up by) and its `context` (such as `{"min": 3}`).
    pub fn errors(&self) -> Vec<FieldError> {
        let mut out = Vec::new();
        collect_errors(&self.validity().0, &mut Vec::new(), &mut out);
        out
    }
    /// The errors of one field (by its path), empty when it is valid.
    pub fn errors_at<K: Into<Key>>(&self, path: impl IntoIterator<Item = K>) -> Vec<FieldError> {
        let want: Vec<Key> = path.into_iter().map(Into::into).collect();
        self.errors().into_iter().filter(|e| e.path == want).collect()
    }
}

/// a value the form's host hands over after every render (the store's values or validity, as the store keeps them) and
/// its plain JSON, made when first asked for and kept until the host hands over another value
#[derive(Default)]
struct Heard { raw: Option<V>, plain: Option<Value> }
impl Heard {
    fn hear(&mut self, v: V) {
        if self.raw.as_ref().is_some_and(|r| rt::strict_eq(r, &v)) { return; }
        self.raw = Some(v); self.plain = None;
    }
    /// as the JavaScript host reads it: `v && v.toJS ? v.toJS() : v ?? null`
    fn plain(&mut self) -> Value {
        if let Some(p) = &self.plain { return p.clone(); }
        let v = self.raw.clone().unwrap_or(V::Null);
        let p = crate::support::run(move || {
            if rt::truthy(&v) && rt::truthy(&rt::member_lit(&v, "toJS")?) { rt::method_call(&v, &rt::s("toJS"), &[], false, false, "v.toJS") }
            else if matches!(v, V::Undef) { Ok(V::Null) } else { Ok(v) }
        }).unwrap_or_else(|_| Value::null());
        self.plain = Some(p.clone());
        p
    }
}

/// One validation error of one field, read from the store's validity.
#[derive(Clone, Debug, PartialEq)]
pub struct FieldError {
    /// the field's keys from the form's root (property names and array indexes)
    pub path: Vec<Key>,
    /// the validator's error name, such as `"min-length"`, `"required"` or `"type"`
    pub error: String,
    /// details the message is filled from, such as `{"min": 3}` (`null` when the validator gave none)
    pub context: Value,
}

impl FieldError {
    /// The field's path as a JSON Pointer (`""` for the root, `"/tags/0"` for the first tag).
    pub fn pointer(&self) -> String {
        self.path.iter().map(|k| match k { Key::Name(t) => format!("/{}", t.replace('~', "~0").replace('/', "~1")), Key::Index(i) => format!("/{i}") }).collect()
    }
}

/// the children of a validity node, keyed by property name (object) or index (array)
fn children(node: &V) -> Vec<(Key, V)> {
    match rt::property(node, &rt::s("children")).unwrap_or(V::Undef) {
        V::Obj(o) => { let o = o.borrow(); o.keys.iter().cloned().zip(o.vals.iter().cloned()).map(|(k, v)| (Key::Name(k.to_string()), v)).collect() }
        V::Arr(xs) => xs.borrow().iter().cloned().enumerate().map(|(i, v)| (Key::Index(i as f64), v)).collect(),
        _ => vec![],
    }
}

fn walk_invalid(node: &V) -> bool {
    matches!(rt::property(node, &rt::s("valid")), Ok(V::Bool(false))) || children(node).iter().any(|(_, c)| walk_invalid(c))
}

fn collect_errors(node: &V, path: &mut Vec<Key>, out: &mut Vec<FieldError>) {
    if let Ok(V::Arr(errs)) = rt::property(node, &rt::s("errors")) {
        for e in errs.borrow().iter() {
            let error = match rt::property(e, &rt::s("error")) { Ok(V::Str(t)) => t.to_string(), _ => continue };
            let context = Value(match rt::property(e, &rt::s("context")) { Ok(V::Undef) | Err(_) => V::Null, Ok(c) => c });
            out.push(FieldError { path: path.clone(), error, context });
        }
    }
    for (k, c) in children(node) { path.push(k); collect_errors(&c, path, out); path.pop(); }
}

impl Drop for Form {
    fn drop(&mut self) {
        // this form's tree alone: other forms drawn on the thread stay mounted (unmount_root resets its drag state too)
        let _ = adapters::react::unmount_root(adapters::react::root_key(&self.root)).map_err(|e| Error::from_v(e));
    }
}
