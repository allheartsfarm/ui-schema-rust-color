// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host-color@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_dictionary::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_pointer::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_json_schema::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_material_color::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_material_colorful::model::*;

/// the library's own record AlphaColorAlpha_ColorPickerErrorContext (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_AlphaColorAlpha_ColorPickerErrorContext {
    pub f_ColorPicker: Option<V>,
    pub f_error: Option<V>,
    pub f_context: Option<V>,
    pub f_widgetName: Option<V>,
    pub f_schemaType: Option<V>,
    pub f_widgets: Option<V>,
    pub f_Next: Option<V>,
    pub f_keywordLocation: Option<V>,
    pub f_instanceLocation: Option<V>,
    pub f_styles: Option<V>,
    pub f_ColorfulPicker: Option<V>,
    pub f_width: Option<V>,
    pub f_value: Option<V>,
    pub f_setCustomError: Option<V>,
    pub f_valid: Option<V>,
    pub f_showValidity: Option<V>,
    pub f_pickerProps: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 17), an extra key by 17 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_AlphaColorAlpha_ColorPickerErrorContext {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_AlphaColorAlpha_ColorPickerErrorContext { f_ColorPicker: None, f_error: None, f_context: None, f_widgetName: None, f_schemaType: None, f_widgets: None, f_Next: None, f_keywordLocation: None, f_instanceLocation: None, f_styles: None, f_ColorfulPicker: None, f_width: None, f_value: None, f_setCustomError: None, f_valid: None, f_showValidity: None, f_pickerProps: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_AlphaColorAlpha_ColorPickerErrorContext {
    pub const KEYS: [&'static str; 17] = ["ColorPicker", "error", "context", "widgetName", "schemaType", "widgets", "Next", "keywordLocation", "instanceLocation", "styles", "ColorfulPicker", "width", "value", "setCustomError", "valid", "showValidity", "pickerProps"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_ColorPicker.as_ref().map(|x| (*x).clone()),
            1 => self.f_error.as_ref().map(|x| (*x).clone()),
            2 => self.f_context.as_ref().map(|x| (*x).clone()),
            3 => self.f_widgetName.as_ref().map(|x| (*x).clone()),
            4 => self.f_schemaType.as_ref().map(|x| (*x).clone()),
            5 => self.f_widgets.as_ref().map(|x| (*x).clone()),
            6 => self.f_Next.as_ref().map(|x| (*x).clone()),
            7 => self.f_keywordLocation.as_ref().map(|x| (*x).clone()),
            8 => self.f_instanceLocation.as_ref().map(|x| (*x).clone()),
            9 => self.f_styles.as_ref().map(|x| (*x).clone()),
            10 => self.f_ColorfulPicker.as_ref().map(|x| (*x).clone()),
            11 => self.f_width.as_ref().map(|x| (*x).clone()),
            12 => self.f_value.as_ref().map(|x| (*x).clone()),
            13 => self.f_setCustomError.as_ref().map(|x| (*x).clone()),
            14 => self.f_valid.as_ref().map(|x| (*x).clone()),
            15 => self.f_showValidity.as_ref().map(|x| (*x).clone()),
            16 => self.f_pickerProps.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(17 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 17 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 17) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_ColorPicker = Some(x.clone()); }
                    1 => { r.f_error = Some(x.clone()); }
                    2 => { r.f_context = Some(x.clone()); }
                    3 => { r.f_widgetName = Some(x.clone()); }
                    4 => { r.f_schemaType = Some(x.clone()); }
                    5 => { r.f_widgets = Some(x.clone()); }
                    6 => { r.f_Next = Some(x.clone()); }
                    7 => { r.f_keywordLocation = Some(x.clone()); }
                    8 => { r.f_instanceLocation = Some(x.clone()); }
                    9 => { r.f_styles = Some(x.clone()); }
                    10 => { r.f_ColorfulPicker = Some(x.clone()); }
                    11 => { r.f_width = Some(x.clone()); }
                    12 => { r.f_value = Some(x.clone()); }
                    13 => { r.f_setCustomError = Some(x.clone()); }
                    14 => { r.f_valid = Some(x.clone()); }
                    15 => { r.f_showValidity = Some(x.clone()); }
                    16 => { r.f_pickerProps = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_ColorPicker = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_error = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_context = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_widgetName = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_schemaType = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_widgets = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_Next = Some(x.clone()); order.push(6); }
                Some(7) => { r.f_keywordLocation = Some(x.clone()); order.push(7); }
                Some(8) => { r.f_instanceLocation = Some(x.clone()); order.push(8); }
                Some(9) => { r.f_styles = Some(x.clone()); order.push(9); }
                Some(10) => { r.f_ColorfulPicker = Some(x.clone()); order.push(10); }
                Some(11) => { r.f_width = Some(x.clone()); order.push(11); }
                Some(12) => { r.f_value = Some(x.clone()); order.push(12); }
                Some(13) => { r.f_setCustomError = Some(x.clone()); order.push(13); }
                Some(14) => { r.f_valid = Some(x.clone()); order.push(14); }
                Some(15) => { r.f_showValidity = Some(x.clone()); order.push(15); }
                Some(16) => { r.f_pickerProps = Some(x.clone()); order.push(16); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((17 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record ColorBaseColorBase_ScopesTypeData (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ColorBaseColorBase_ScopesTypeData {
    pub f_scopes: Option<V>,
    pub f_type: Option<V>,
    pub f_data: Option<V>,
    pub f_storeKeys: Option<V>,
    pub f_schema: Option<V>,
    pub f_required: Option<V>,
    pub f_ColorfulPicker: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 7), an extra key by 7 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ColorBaseColorBase_ScopesTypeData {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ColorBaseColorBase_ScopesTypeData { f_scopes: None, f_type: None, f_data: None, f_storeKeys: None, f_schema: None, f_required: None, f_ColorfulPicker: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ColorBaseColorBase_ScopesTypeData {
    pub const KEYS: [&'static str; 7] = ["scopes", "type", "data", "storeKeys", "schema", "required", "ColorfulPicker"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_scopes.as_ref().map(|x| (*x).clone()),
            1 => self.f_type.as_ref().map(|x| (*x).clone()),
            2 => self.f_data.as_ref().map(|x| (*x).clone()),
            3 => self.f_storeKeys.as_ref().map(|x| (*x).clone()),
            4 => self.f_schema.as_ref().map(|x| (*x).clone()),
            5 => self.f_required.as_ref().map(|x| (*x).clone()),
            6 => self.f_ColorfulPicker.as_ref().map(|x| (*x).clone()),
            _ => None,
        }
    }
    /// a key read by its text (a key the code computes, or one the types don't declare)
    pub fn get_dyn(&self, k: &str) -> V {
        if let Some(i) = Self::KEYS.iter().position(|x| *x == k) { return self.field_v(i).unwrap_or(V::Undef); }
        self.extra.iter().find(|(x, _)| &**x == k).map_or(V::Undef, |(_, v)| v.clone())
    }
    pub fn set_extra(&mut self, k: &str, v: V) {
        if let Some(i) = self.extra.iter().position(|(x, _)| &**x == k) { self.extra[i].1 = v; return; }
        self.extra.push((crate::rt::key_text(k), v));
        self.order = crate::rt::order_add(&self.order, &[(7 + self.extra.len() - 1) as u16]);
    }
    /// the record as a plain object, its keys in the order they were set (a new object each time: the model proved
    /// its identity is never seen)
    pub fn to_v(self: &std::rc::Rc<Self>) -> V {
        if let Some(v) = self.view.get() { return v.clone(); }
        let v = self.view.get_or_init(|| self.make_view()).clone();
        crate::rt::view_back_put(&v, self.clone());
        v
    }
    pub fn make_view(&self) -> V {
        // the keys of one order are one shared list (objects of one shape share their keys, as the runtime's spreads do)
        if self.extra.is_empty() {
            thread_local! { static K: std::cell::RefCell<Option<(std::rc::Rc<[u16]>, Vec<u16>, std::rc::Rc<Vec<std::rc::Rc<str>>>)>> = std::cell::RefCell::new(None); }
            let mut vals: Vec<V> = Vec::with_capacity(self.order.len()); let mut have: Vec<u16> = Vec::with_capacity(self.order.len());
            for &c in self.order.iter() { if let Some(v) = self.field_v(c as usize) { vals.push(v); have.push(c); } }
            let keys = K.with(|k| {
                let mut k = k.borrow_mut();
                if let Some((o, h, ks)) = &*k { if std::rc::Rc::ptr_eq(o, &self.order) && *h == have { return ks.clone(); } }
                let ks: std::rc::Rc<Vec<std::rc::Rc<str>>> = std::rc::Rc::new(have.iter().map(|&c| crate::rt::lit_key(Self::KEYS[c as usize])).collect());
                *k = Some((self.order.clone(), have.clone(), ks.clone()));
                ks
            });
            return crate::rt::obj_shared(&keys, vals);
        }
        let mut kv: Vec<(std::rc::Rc<str>, V)> = Vec::with_capacity(self.order.len());
        for &c in self.order.iter() {
            let c = c as usize;
            if c < 7 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 7) { kv.push((k.clone(), v.clone())); }
        }
        crate::rt::obj_of(kv)
    }
    /// a plain object read as this record: None for anything else (a class instance, an object with accessors or a
    /// prototype, a declared key holding a value of another kind), which takes the general path
    pub fn from_v(v: &V) -> Option<std::rc::Rc<Self>> {
        // a view this record (or one like it) made, read back: the record itself
        if let Some(r) = crate::rt::view_back_get::<Self>(v) { return Some(r); }
        let V::Obj(o) = v else { return None };
        let o = o.try_borrow().ok()?;
        if o.class.is_some() || o.proto.is_some() || o.pobj.is_some() || !o.getters.is_empty() || o.class_of.is_some() || o.proto_of.is_some() { return None; }
        let mut r = Self::default();
        // one key list read before: its field codes and order are kept (objects of one shape share their key list)
        thread_local! { static LAST: std::cell::RefCell<Vec<Option<(std::rc::Rc<Vec<std::rc::Rc<str>>>, std::rc::Rc<[u16]>, std::rc::Rc<[u16]>)>>> = std::cell::RefCell::new(vec![None; 64]); }
        let slot = |kr: &std::rc::Rc<Vec<std::rc::Rc<str>>>| (std::rc::Rc::as_ptr(kr) as usize >> 4) & 63;
        let known = o.keys.rc().and_then(|kr| LAST.with(|l| l.borrow()[slot(kr)].as_ref().filter(|(k, _, _)| std::rc::Rc::ptr_eq(k, kr)).map(|(_, c, ord)| (c.clone(), ord.clone()))));
        if let Some((codes, ord)) = known {
            for (&c, x) in codes.iter().zip(&o.vals) {
                match c {
                    0 => { r.f_scopes = Some(x.clone()); }
                    1 => { r.f_type = Some(x.clone()); }
                    2 => { r.f_data = Some(x.clone()); }
                    3 => { r.f_storeKeys = Some(x.clone()); }
                    4 => { r.f_schema = Some(x.clone()); }
                    5 => { r.f_required = Some(x.clone()); }
                    6 => { r.f_ColorfulPicker = Some(x.clone()); }
                    _ => {}
                }
            }
            r.order = ord;
            let _ = r.view.set(v.clone());
            let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone());
            return Some(r);
        }
        let mut order: Vec<u16> = Vec::with_capacity(o.keys.len());
        for (k, x) in o.keys.iter().zip(&o.vals) {
            match Self::KEYS.iter().position(|y| *y == &**k) {
                Some(0) => { r.f_scopes = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_type = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_data = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_storeKeys = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_schema = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_required = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_ColorfulPicker = Some(x.clone()); order.push(6); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((7 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}

/// Screen (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:59#Screen
pub fn p_ao_screen_host_color_src_index_Screen(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_v = crate::rt::Lv::undef();
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_called_16 = crate::rt::Lv::undef();
    let mut v_t_22 = crate::rt::Lv::undef();
    let mut v_called_20 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("screen"), &V::Null)?);
    let mut v_screen = crate::rt::Lv::of((member_lit(v_arg_0, "screen")?));
    let mut v_onStore = crate::rt::Lv::of((member_lit(v_arg_0, "onStore")?));
    let mut v_onValidity = crate::rt::Lv::of((member_lit(v_arg_0, "onValidity")?));
    let mut v_port_6 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[proc_value(p_ao_screen_host_color_src_index_Screen_lambda_1, vec![v_screen.clone()], "")]) /* state.cell */)?)], "")?);
    let mut v_done_7 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_8 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_9, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_9, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_8, member_lit(&*v_port_9, "value")?);
        }
    }
    let mut v_store = crate::rt::Lv::of(v_part_8.clone());
    let mut v_part_10 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_11, adapters::loop_port("next", &[v_port_6.clone()], "")?);
        if truthy(&member_lit(&*v_port_11, "done")?) {
            crate::rt::put_v(&mut *v_done_7, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_10, member_lit(&*v_port_11, "value")?);
        }
    }
    let mut v_setStore = crate::rt::Lv::of(v_part_10.clone());
    if truthy(&not(&*v_done_7)) {
        crate::rt::put_v(&mut *v_port_12, adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?);
    }
    let mut v_schema = crate::rt::Lv::of((adapters::derived(&[proc_value(p_ao_screen_host_color_src_index_Screen_lambda_2, vec![v_screen.clone()], ""), arr(vec![v_screen.clone()])]) /* state.derived */?));
    let mut v_onChange = crate::rt::Lv::of((adapters::derived_fn(&[crate::rt::with_typed(proc_value(p_ao_screen_host_color_src_index_Screen_lambda_3, vec![v_setStore.clone()], ""), 2322239162, t_ao_screen_host_color_src_index_Screen_lambda_3 as usize), arr(vec![])]) /* state.derived-function */?));
    if (truthy(&*v_onStore)) {
        crate::rt::put_v(&mut *v_v, (method_call(&*v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?));
        if (truthy(&(if (truthy(&*v_v)) { member_lit(&*v_v, "toJS")? } else { v_v.clone() }))) {
            crate::rt::put_v(&mut *v_t_18, (method_call(&*v_v, &crate::lit!("toJS"), &[], false, false, "v.toJS")?));
        } else {
            crate::rt::put_v(&mut *v_t_18, (if ((strict_eq(&*v_v, &V::Null)) || matches!(*v_v, V::Undef)) { V::Null } else { v_v.clone() }));
        }
        crate::rt::put_v(&mut *v_called_16, call_text(&*v_onStore, &[v_t_18.clone()], "onStore")?);
    }
    if (truthy(&*v_onValidity)) {
        crate::rt::put_v(&mut *v_v, (method_call(&*v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?));
        if (truthy(&(if (truthy(&*v_v)) { member_lit(&*v_v, "toJS")? } else { v_v.clone() }))) {
            crate::rt::put_v(&mut *v_t_22, (method_call(&*v_v, &crate::lit!("toJS"), &[], false, false, "v.toJS")?));
        } else {
            crate::rt::put_v(&mut *v_t_22, (if ((strict_eq(&*v_v, &V::Null)) || matches!(*v_v, V::Undef)) { V::Null } else { v_v.clone() }));
        }
        crate::rt::put_v(&mut *v_called_20, call_text(&*v_onValidity, &[v_t_22.clone()], "onValidity")?);
    }
    let mut v_value_23 = crate::rt::Lv::of(p_ao_screen_host_color_src_index_binding_value(&[], &[])?);
    let mut v_value_24 = crate::rt::Lv::of(p_ao_screen_host_color_src_index_t_value(&[], &[])?);
    let mut v_value_25 = crate::rt::Lv::of(p_ao_screen_host_color_src_index_validate_value(&[], &[])?);
    let mut v_port_26 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), &[("isRoot", V::Bool(true)), ("schema", v_schema.clone())], &[], "")?);
    let mut v_port_27 = crate::rt::Lv::of(adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_26.clone()], "")?);
    let mut v_port_28 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), &[("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member_lit(&*v_screen, "showValidity")?)))))], &[v_port_27.clone()], "")?);
    return Ok((adapters::element(declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), &[("binding", v_value_23.clone()), ("t", v_value_24.clone()), ("validate", v_value_25.clone())], &[v_port_28.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_material_color (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:92#__package_material_color (made once)
pub fn p_ao_screen_host_color_src_index___package_material_color_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_item_2 = crate::rt::Lv::undef();
    let mut v_item_3 = crate::rt::Lv::undef();
    let mut v_item_4 = crate::rt::Lv::undef();
    let mut v_item_5 = crate::rt::Lv::undef();
    let mut v_item_6 = crate::rt::Lv::undef();
    let mut v_item_7 = crate::rt::Lv::undef();
    let mut v_item_8 = crate::rt::Lv::undef();
    let mut v_item_9 = crate::rt::Lv::undef();
    let mut v_item_10 = crate::rt::Lv::undef();
    let mut v_item_11 = crate::rt::Lv::undef();
    let mut v_item_12 = crate::rt::Lv::undef();
    let mut v_item_13 = crate::rt::Lv::undef();
    let mut v_item_14 = crate::rt::Lv::undef();
    let mut v_item_15 = crate::rt::Lv::undef();
    let mut v_item_16 = crate::rt::Lv::undef();
    let mut v_item_17 = crate::rt::Lv::undef();
    let mut v_item_18 = crate::rt::Lv::undef();
    let mut v_item_19 = crate::rt::Lv::undef();
    let mut v_item_20 = crate::rt::Lv::undef();
    let mut v_item_21 = crate::rt::Lv::undef();
    let mut v_item_22 = crate::rt::Lv::undef();
    let mut v_item_23 = crate::rt::Lv::undef();
    let mut v_item_24 = crate::rt::Lv::undef();
    let mut v_item_25 = crate::rt::Lv::undef();
    let mut v_item_26 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_color_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_color_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_transformers_converters_value(&[], &[])?);
        crate::rt::put_v(&mut *v_item_2, declared_value(proc_value(p_Alpha_ColorAlpha, vec![], "ColorAlpha"), p_Alpha_ColorAlpha as ProcFn));
        crate::rt::put_v(&mut *v_item_3, declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn));
        crate::rt::put_v(&mut *v_item_4, declared_value(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), p_ColorDialogBase_ColorDialogBase as ProcFn));
        crate::rt::put_v(&mut *v_item_5, declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn));
        crate::rt::put_v(&mut *v_item_6, declared_value(proc_value(p_restrictColors_restrictColors, vec![], "restrictColors"), p_restrictColors_restrictColors as ProcFn));
        crate::rt::put_v(&mut *v_item_7, declared_value(proc_value(p_transformers_convertColor, vec![], "convertColor"), p_transformers_convertColor as ProcFn));
        crate::rt::put_v(&mut *v_item_8, declared_value(proc_value(p_Block_ColorBlock, vec![], "ColorBlock"), p_Block_ColorBlock as ProcFn));
        crate::rt::put_v(&mut *v_item_9, declared_value(proc_value(p_Circle_ColorCircle, vec![], "ColorCircle"), p_Circle_ColorCircle as ProcFn));
        crate::rt::put_v(&mut *v_item_10, declared_value(proc_value(p_Circle_ColorCircleStatic, vec![], "ColorCircleStatic"), p_Circle_ColorCircleStatic as ProcFn));
        crate::rt::put_v(&mut *v_item_11, declared_value(proc_value(p_Color_Color, vec![], "Color"), p_Color_Color as ProcFn));
        crate::rt::put_v(&mut *v_item_12, declared_value(proc_value(p_Color_ColorDialog, vec![], "ColorDialog"), p_Color_ColorDialog as ProcFn));
        crate::rt::put_v(&mut *v_item_13, declared_value(proc_value(p_Color_ColorStatic, vec![], "ColorStatic"), p_Color_ColorStatic as ProcFn));
        crate::rt::put_v(&mut *v_item_14, declared_value(proc_value(p_Compact_ColorCompact, vec![], "ColorCompact"), p_Compact_ColorCompact as ProcFn));
        crate::rt::put_v(&mut *v_item_15, declared_value(proc_value(p_Hue_ColorHue, vec![], "ColorHue"), p_Hue_ColorHue as ProcFn));
        crate::rt::put_v(&mut *v_item_16, declared_value(proc_value(p_Material_ColorMaterial, vec![], "ColorMaterial"), p_Material_ColorMaterial as ProcFn));
        crate::rt::put_v(&mut *v_item_17, declared_value(proc_value(p_mergeStyles_mergeStyles, vec![], "mergeStyles"), p_mergeStyles_mergeStyles as ProcFn));
        crate::rt::put_v(&mut *v_item_18, declared_value(proc_value(p_Sketch_ColorSketch, vec![], "ColorSketch"), p_Sketch_ColorSketch as ProcFn));
        crate::rt::put_v(&mut *v_item_19, declared_value(proc_value(p_Sketch_ColorSketchDialog, vec![], "ColorSketchDialog"), p_Sketch_ColorSketchDialog as ProcFn));
        crate::rt::put_v(&mut *v_item_20, declared_value(proc_value(p_Sketch_ColorSketchStatic, vec![], "ColorSketchStatic"), p_Sketch_ColorSketchStatic as ProcFn));
        crate::rt::put_v(&mut *v_item_21, declared_value(proc_value(p_Slider_ColorSlider, vec![], "ColorSlider"), p_Slider_ColorSlider as ProcFn));
        crate::rt::put_v(&mut *v_item_22, declared_value(proc_value(p_Slider_ColorSliderStatic, vec![], "ColorSliderStatic"), p_Slider_ColorSliderStatic as ProcFn));
        crate::rt::put_v(&mut *v_item_23, declared_value(proc_value(p_Swatches_ColorSwatches, vec![], "ColorSwatches"), p_Swatches_ColorSwatches as ProcFn));
        crate::rt::put_v(&mut *v_item_24, declared_value(proc_value(p_Twitter_ColorTwitter, vec![], "ColorTwitter"), p_Twitter_ColorTwitter as ProcFn));
        crate::rt::put_v(&mut *v_item_25, declared_value(proc_value(p_Twitter_ColorTwitterStatic, vec![], "ColorTwitterStatic"), p_Twitter_ColorTwitterStatic as ProcFn));
        crate::rt::put_v(&mut *v_item_26, declared_value(proc_value(p_styleWrapper_styleWrapper, vec![], "styleWrapper"), p_styleWrapper_styleWrapper as ProcFn));
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_color_value"), arr(vec![v_item_2.clone(), v_item_3.clone(), v_item_4.clone(), v_item_5.clone(), v_item_6.clone(), v_value_1.clone(), v_item_7.clone(), v_item_8.clone(), v_item_9.clone(), v_item_10.clone(), v_item_11.clone(), v_item_12.clone(), v_item_13.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_item_18.clone(), v_item_19.clone(), v_item_20.clone(), v_item_21.clone(), v_item_22.clone(), v_item_23.clone(), v_item_24.clone(), v_item_25.clone(), v_item_26.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_color_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_material_colorful (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:94#__package_material_colorful (made once)
pub fn p_ao_screen_host_color_src_index___package_material_colorful_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_ao_screen_host_color_src_index___package_material_colorful_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_ao_screen_host_color_src_index___package_material_colorful_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_colorful_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_colorful_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_colorful_value"), arr(vec![declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn)])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_colorful_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_color_src_index_Screen_lambda_1 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_color_src_index_Screen_lambda_1(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_color_src_index_Screen_lambda_1(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    let mut v_t_1 = crate::rt::Lv::of(member_lit(&v_screen, "data")?);
    return Ok((p_UIStore_createStore(&[], &[(p_createMap_createOrdered(&[], &[(if ((strict_eq(&*v_t_1, &V::Null)) || matches!(*v_t_1, V::Undef)) { obj(vec![]) } else { v_t_1.clone() })])?)])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_color_src_index_Screen_lambda_1 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:60#ao_screen_host_color_src_index_Screen_lambda_1
pub fn p_ao_screen_host_color_src_index_Screen_lambda_1(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    let mut v_t_1 = crate::rt::Lv::of(member_lit(&v_screen, "data")?);
    return Ok((p_UIStore_createStore(&[], &[(p_createMap_createOrdered(&[], &[(if ((strict_eq(&*v_t_1, &V::Null)) || matches!(*v_t_1, V::Undef)) { obj(vec![]) } else { v_t_1.clone() })])?)])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_color_src_index_Screen_lambda_2 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_color_src_index_Screen_lambda_2(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_color_src_index_Screen_lambda_2(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    return Ok((p_createMap_createOrderedMap(&[], &[member_lit(&v_screen, "schema")?])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_color_src_index_Screen_lambda_2 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:61#ao_screen_host_color_src_index_Screen_lambda_2
pub fn p_ao_screen_host_color_src_index_Screen_lambda_2(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_screen = V::Undef;
    let v_screen: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_screen) };
    return Ok((p_createMap_createOrderedMap(&[], &[member_lit(&v_screen, "schema")?])?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_color_src_index_Screen_lambda_3 (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_color_src_index_Screen_lambda_3(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_color_src_index_Screen_lambda_3(bound, a_0)); }
    let mut t_actions: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_actions = crate::rt::Lv::undef();
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = bound_lent(bound, 0, &mut ao_h_setStore);
    return Ok((call_text(&v_setStore, &[crate::rt::with_typed(proc_value(p_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4, vec![(match &t_actions { Some(r) => r.to_v(), None => g_actions.clone() })], ""), 2209869151, t_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4 as usize)], "setStore")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_color_src_index_Screen_lambda_3 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:62#ao_screen_host_color_src_index_Screen_lambda_3
pub fn p_ao_screen_host_color_src_index_Screen_lambda_3(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_color_src_index_Screen_lambda_3(bound, &a_0);
        }
    }
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    return Ok((call_text(&v_setStore, &[crate::rt::with_typed(proc_value(p_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4, vec![v_actions.clone()], ""), 2209869151, t_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4 as usize)], "setStore")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// binding (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:43#binding (made once)
pub fn p_ao_screen_host_color_src_index_binding_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_field_5 = crate::rt::Lv::undef();
    let mut v_value_6 = crate::rt::Lv::undef();
    let mut v_fields_7 = crate::rt::Lv::undef();
    let mut v_field_8 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index_binding_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_binding_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_ds_material_src_Binding_Components_Components_bindingComponents_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_ValidatorPlugin_validatorPlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_RequiredPlugin_requiredPlugin_value(&[], &[])?);
        crate::rt::put_v(&mut *v_r_4, p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_2.clone(), v_value_3.clone()])])?);
        crate::rt::put_v(&mut *v_field_5, arr(vec![declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_4.clone(), declared_value(proc_value(p_GridItemPlugin_GridItemPlugin, vec![], "GridItemPlugin"), p_GridItemPlugin_GridItemPlugin as ProcFn), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)]));
        crate::rt::put_v(&mut *v_value_6, p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?);
        crate::rt::put_v(&mut *v_fields_7, obj_lit(vec![("Color", declared_value(proc_value(p_Color_Color, vec![], "Color"), p_Color_Color as ProcFn)), ("ColorDialog", declared_value(proc_value(p_Color_ColorDialog, vec![], "ColorDialog"), p_Color_ColorDialog as ProcFn)), ("ColorStatic", declared_value(proc_value(p_Color_ColorStatic, vec![], "ColorStatic"), p_Color_ColorStatic as ProcFn)), ("ColorSwatches", declared_value(proc_value(p_Swatches_ColorSwatches, vec![], "ColorSwatches"), p_Swatches_ColorSwatches as ProcFn)), ("ColorCircle", declared_value(proc_value(p_Circle_ColorCircle, vec![], "ColorCircle"), p_Circle_ColorCircle as ProcFn)), ("ColorCompact", declared_value(proc_value(p_Compact_ColorCompact, vec![], "ColorCompact"), p_Compact_ColorCompact as ProcFn)), ("ColorMaterial", declared_value(proc_value(p_Material_ColorMaterial, vec![], "ColorMaterial"), p_Material_ColorMaterial as ProcFn)), ("ColorTwitter", declared_value(proc_value(p_Twitter_ColorTwitter, vec![], "ColorTwitter"), p_Twitter_ColorTwitter as ProcFn)), ("ColorBlock", declared_value(proc_value(p_Block_ColorBlock, vec![], "ColorBlock"), p_Block_ColorBlock as ProcFn)), ("ColorSlider", declared_value(proc_value(p_Slider_ColorSlider, vec![], "ColorSlider"), p_Slider_ColorSlider as ProcFn)), ("ColorAlpha", declared_value(proc_value(p_Alpha_ColorAlpha, vec![], "ColorAlpha"), p_Alpha_ColorAlpha as ProcFn)), ("ColorHue", declared_value(proc_value(p_Hue_ColorHue, vec![], "ColorHue"), p_Hue_ColorHue as ProcFn)), ("ColorSketch", declared_value(proc_value(p_Sketch_ColorSketch, vec![], "ColorSketch"), p_Sketch_ColorSketch as ProcFn)), ("ColorSliderStatic", declared_value(proc_value(p_Slider_ColorSliderStatic, vec![], "ColorSliderStatic"), p_Slider_ColorSliderStatic as ProcFn)), ("ColorCircleStatic", declared_value(proc_value(p_Circle_ColorCircleStatic, vec![], "ColorCircleStatic"), p_Circle_ColorCircleStatic as ProcFn))]));
        crate::rt::put_v(&mut *v_field_8, merge_then(&[v_value_6.clone(), v_fields_7.clone()], vec![("ColorTwitterStatic", declared_value(proc_value(p_Twitter_ColorTwitterStatic, vec![], "ColorTwitterStatic"), p_Twitter_ColorTwitterStatic as ProcFn)), ("ColorSketchStatic", declared_value(proc_value(p_Sketch_ColorSketchStatic, vec![], "ColorSketchStatic"), p_Sketch_ColorSketchStatic as ProcFn)), ("ColorSketchDialog", declared_value(proc_value(p_Sketch_ColorSketchDialog, vec![], "ColorSketchDialog"), p_Sketch_ColorSketchDialog as ProcFn)), ("Colorful", declared_value(crate::rt::with_typed(proc_value(p_ao_screen_host_color_src_index_ColorfulHex, vec![], "ColorfulHex"), 2322239162, t_ao_screen_host_color_src_index_ColorfulHex as usize), p_ao_screen_host_color_src_index_ColorfulHex as ProcFn)), ("ColorfulHsla", declared_value(crate::rt::with_typed(proc_value(p_ao_screen_host_color_src_index_ColorfulHslaBase, vec![], "ColorfulHslaBase"), 2322239162, t_ao_screen_host_color_src_index_ColorfulHslaBase as usize), p_ao_screen_host_color_src_index_ColorfulHslaBase as ProcFn)), ("ColorfulRgba", declared_value(crate::rt::with_typed(proc_value(p_ao_screen_host_color_src_index_ColorfulRgbaBase, vec![], "ColorfulRgbaBase"), 1900186765, t_ao_screen_host_color_src_index_ColorfulRgbaBase as usize), p_ao_screen_host_color_src_index_ColorfulRgbaBase as ProcFn))])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index_binding_value"), merge_then(&[v_value_1.clone()], vec![("widgetPlugins", v_field_5.clone()), ("widgets", v_field_8.clone()), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn))])?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_binding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// t (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:57#t (made once)
pub fn p_ao_screen_host_color_src_index_t_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index_t_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_t_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_makeTranslator_makeTranslator(&[], &[(p_ao_screen_host_color_src_index_dicEN_value(&[], &[])?), crate::lit!("en")])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index_t_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_t_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:55#validate (made once)
pub fn p_ao_screen_host_color_src_index_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_r_2 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index_validate_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_validate_value"))?);
    } else {
        crate::rt::put_v(&mut *v_r_2, p_Validator_Validator(&[], &[(p_StandardValidators_standardValidators_value(&[], &[])?)])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index_validate_value"), member_lit(&*v_r_2, "validate")?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_color_src_index_Screen_lambda_3_lambda_4 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4(bound, a_0)); }
    let v_prev: &V = a_0;
    let mut t_actions: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = None;
    let mut g_actions = crate::rt::Lv::undef();
    { let x = bound_arg(bound, 0); match R_AlphaColorAlpha_ColorPickerErrorContext::from_v(&x) { Some(r) => { t_actions = Some(r); } None => { t_actions = None; *g_actions = x; } } }
    return Ok((call_text(&(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[(match &t_actions { Some(r) => r.to_v(), None => g_actions.clone() })], "fn_1")?), &[v_prev.clone()], "called_2")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ao_screen_host_color_src_index_Screen_lambda_3_lambda_4 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:62#ao_screen_host_color_src_index_Screen_lambda_3_lambda_4
pub fn p_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            
            return t_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_prev: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_actions = V::Undef;
    let v_actions: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_actions) };
    return Ok((call_text(&(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[v_actions.clone()], "fn_1")?), &[v_prev.clone()], "called_2")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_color_src_index_ColorfulHex (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_color_src_index_ColorfulHex(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_color_src_index_ColorfulHex(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::color_port("react-colorful.value.HexColorPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_list(&[obj_lit(vec![("ColorfulPicker", v_port_1.clone())]), (match &t_props { Some(r) => r.to_v(), None => g_props.clone() })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorfulHex (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:39#ColorfulHex
pub fn p_ao_screen_host_color_src_index_ColorfulHex(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_color_src_index_ColorfulHex(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::color_port("react-colorful.value.HexColorPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_list(&[obj_lit(vec![("ColorfulPicker", v_port_1.clone())]), (*v_props).clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_color_src_index_ColorfulHslaBase (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_color_src_index_ColorfulHslaBase(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_color_src_index_ColorfulHslaBase(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::color_port("react-colorful.value.HslaColorPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_list(&[obj_lit(vec![("ColorfulPicker", v_port_1.clone())]), (match &t_props { Some(r) => r.to_v(), None => g_props.clone() })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorfulHslaBase (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:40#ColorfulHslaBase
pub fn p_ao_screen_host_color_src_index_ColorfulHslaBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_color_src_index_ColorfulHslaBase(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::color_port("react-colorful.value.HslaColorPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_list(&[obj_lit(vec![("ColorfulPicker", v_port_1.clone())]), (*v_props).clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ao_screen_host_color_src_index_ColorfulRgbaBase (&std::rc::Rc<R_ColorBaseColorBase_ScopesTypeData>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ao_screen_host_color_src_index_ColorfulRgbaBase(bound: &[V], a_0: &std::rc::Rc<R_ColorBaseColorBase_ScopesTypeData>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ao_screen_host_color_src_index_ColorfulRgbaBase(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_ColorBaseColorBase_ScopesTypeData>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut v_t_4 = crate::rt::Lv::undef();
    if (strict_eq(&(method_call(&(match &t_props { Some(r) => r.f_schema.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "schema")? }), &crate::lit!("get"), &[crate::lit!("type")], false, false, "props.schema.get")?), &crate::lit!("string"))) {
        crate::rt::put_v(&mut *v_t_4, (adapters::color_port("react-colorful.value.RgbaStringColorPicker", &[], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, (adapters::color_port("react-colorful.value.RgbaColorPicker", &[], "")?));
    }
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_list(&[obj_lit(vec![("ColorfulPicker", v_t_4.clone())]), (match &t_props { Some(r) => r.to_v(), None => g_props.clone() })])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorfulRgbaBase (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:41#ColorfulRgbaBase
pub fn p_ao_screen_host_color_src_index_ColorfulRgbaBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_ColorBaseColorBase_ScopesTypeData::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ao_screen_host_color_src_index_ColorfulRgbaBase(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_4 = crate::rt::Lv::undef();
    if (strict_eq(&(method_call(&member_lit(v_props, "schema")?, &crate::lit!("get"), &[crate::lit!("type")], false, false, "props.schema.get")?), &crate::lit!("string"))) {
        crate::rt::put_v(&mut *v_t_4, (adapters::color_port("react-colorful.value.RgbaStringColorPicker", &[], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_4, (adapters::color_port("react-colorful.value.RgbaColorPicker", &[], "")?));
    }
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_list(&[obj_lit(vec![("ColorfulPicker", v_t_4.clone())]), (*v_props).clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dicEN (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:56#dicEN (made once)
pub fn p_ao_screen_host_color_src_index_dicEN_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1 = crate::rt::Lv::undef();
    let mut v_value_2 = crate::rt::Lv::undef();
    let mut v_value_3 = crate::rt::Lv::undef();
    let mut v_r_4 = crate::rt::Lv::undef();
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index_dicEN_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_dicEN_value"))?);
    } else {
        crate::rt::put_v(&mut *v_value_1, p_en_errors_errors_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_2, p_en_labels_labels_value(&[], &[])?);
        crate::rt::put_v(&mut *v_value_3, p_en_formats_formats_value(&[], &[])?);
        crate::rt::put_v(&mut *v_r_4, p_createMap_createMap(&[], &[obj_lit(vec![("error", v_value_1.clone()), ("labels", merge_list(&[v_value_2.clone()])?), ("formats", merge_list(&[v_value_3.clone()])?)])])?);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index_dicEN_value"), v_r_4.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_dicEN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {

        _ => crate::by_name!(process_by_name(id), None),
    }
}
/// every other process by its model id (the runtime's "by-name" feature)
fn process_by_name(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
    match id {
        "ao_screen_host_color_src_index_Screen" => Some((p_ao_screen_host_color_src_index_Screen as ProcFn, &["arg_0"])),
        "ao_screen_host_color_src_index___package_material_color_value" => Some((p_ao_screen_host_color_src_index___package_material_color_value as ProcFn, &[])),
        "ao_screen_host_color_src_index___package_material_colorful_value" => Some((p_ao_screen_host_color_src_index___package_material_colorful_value as ProcFn, &[])),
        "ao_screen_host_color_src_index_Screen_lambda_1" => Some((p_ao_screen_host_color_src_index_Screen_lambda_1 as ProcFn, &["screen"])),
        "ao_screen_host_color_src_index_Screen_lambda_2" => Some((p_ao_screen_host_color_src_index_Screen_lambda_2 as ProcFn, &["screen"])),
        "ao_screen_host_color_src_index_Screen_lambda_3" => Some((p_ao_screen_host_color_src_index_Screen_lambda_3 as ProcFn, &["actions", "setStore"])),
        "ao_screen_host_color_src_index_binding_value" => Some((p_ao_screen_host_color_src_index_binding_value as ProcFn, &[])),
        "ao_screen_host_color_src_index_t_value" => Some((p_ao_screen_host_color_src_index_t_value as ProcFn, &[])),
        "ao_screen_host_color_src_index_validate_value" => Some((p_ao_screen_host_color_src_index_validate_value as ProcFn, &[])),
        "ao_screen_host_color_src_index_Screen_lambda_3_lambda_4" => Some((p_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4 as ProcFn, &["prev", "actions"])),
        "ao_screen_host_color_src_index_ColorfulHex" => Some((p_ao_screen_host_color_src_index_ColorfulHex as ProcFn, &["props"])),
        "ao_screen_host_color_src_index_ColorfulHslaBase" => Some((p_ao_screen_host_color_src_index_ColorfulHslaBase as ProcFn, &["props"])),
        "ao_screen_host_color_src_index_ColorfulRgbaBase" => Some((p_ao_screen_host_color_src_index_ColorfulRgbaBase as ProcFn, &["props"])),
        "ao_screen_host_color_src_index_dicEN_value" => Some((p_ao_screen_host_color_src_index_dicEN_value as ProcFn, &[])),
        _ => None,
    }
}



/// the error boundary handler (static getDerivedStateFromError) of a React class component, by its model id
pub fn react_error_handler(id: &str) -> Option<ProcFn> {
    match id {

        _ => None,
    }
}

/// the library's module top levels (biz:init: a mixin onto a class's prototype, caches), run once, in module order,
/// whether class instances and prototypes cross the bridge live
pub const LIVE_OBJECTS: bool = false;

/// before anything else is called
pub fn init_library() -> Result<(), V> {
    library_init(&[])
}

/// one module's top level, run when the face loads that module
pub fn init_module(module: &str) -> Result<(), V> {
    match module {

        _ => Ok(()),
    }
}

/// every class by its model id
pub fn class(id: &str) -> Option<std::rc::Rc<Class>> {
    match id {

        _ => None,
    }
}
