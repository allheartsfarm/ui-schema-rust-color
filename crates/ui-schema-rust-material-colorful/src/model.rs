// Written from the step model by convert/src/steps/writers/rust-js.mjs: do not edit by hand.
// @ui-schema/ao-screen-host-color@0.0.0 (MIT)
#![allow(unused_mut, unused_variables, unused_assignments, unreachable_code, non_snake_case, dead_code, unused_parens, unused_braces)]
use crate::rt::*;
use crate::adapters;
#[allow(unused_imports)]
pub use ui_schema_rust_ds_material::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust_engine::model::*;
#[allow(unused_imports)]
pub use ui_schema_rust::model::*;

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
/// the library's own record WidgetColorfulWidgetColorful_DisplayAlignItemsJustifyContent (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_WidgetColorfulWidgetColorful_DisplayAlignItemsJustifyContent {
    pub f_display: Option<V>,
    pub f_alignItems: Option<V>,
    pub f_justifyContent: Option<V>,
    pub f_border: Option<V>,
    pub f_fontSize: Option<V>,
    pub f_lineHeight: Option<V>,
    pub f_height: Option<V>,
    pub f_width: Option<V>,
    pub f_borderRadius: Option<V>,
    pub f_color: Option<V>,
    pub f_backgroundColor: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 11), an extra key by 11 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_WidgetColorfulWidgetColorful_DisplayAlignItemsJustifyContent {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_WidgetColorfulWidgetColorful_DisplayAlignItemsJustifyContent { f_display: None, f_alignItems: None, f_justifyContent: None, f_border: None, f_fontSize: None, f_lineHeight: None, f_height: None, f_width: None, f_borderRadius: None, f_color: None, f_backgroundColor: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_WidgetColorfulWidgetColorful_DisplayAlignItemsJustifyContent {
    pub const KEYS: [&'static str; 11] = ["display", "alignItems", "justifyContent", "border", "fontSize", "lineHeight", "height", "width", "borderRadius", "color", "backgroundColor"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_display.as_ref().map(|x| (*x).clone()),
            1 => self.f_alignItems.as_ref().map(|x| (*x).clone()),
            2 => self.f_justifyContent.as_ref().map(|x| (*x).clone()),
            3 => self.f_border.as_ref().map(|x| (*x).clone()),
            4 => self.f_fontSize.as_ref().map(|x| (*x).clone()),
            5 => self.f_lineHeight.as_ref().map(|x| (*x).clone()),
            6 => self.f_height.as_ref().map(|x| (*x).clone()),
            7 => self.f_width.as_ref().map(|x| (*x).clone()),
            8 => self.f_borderRadius.as_ref().map(|x| (*x).clone()),
            9 => self.f_color.as_ref().map(|x| (*x).clone()),
            10 => self.f_backgroundColor.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(11 + self.extra.len() - 1) as u16]);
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
            if c < 11 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 11) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_display = Some(x.clone()); }
                    1 => { r.f_alignItems = Some(x.clone()); }
                    2 => { r.f_justifyContent = Some(x.clone()); }
                    3 => { r.f_border = Some(x.clone()); }
                    4 => { r.f_fontSize = Some(x.clone()); }
                    5 => { r.f_lineHeight = Some(x.clone()); }
                    6 => { r.f_height = Some(x.clone()); }
                    7 => { r.f_width = Some(x.clone()); }
                    8 => { r.f_borderRadius = Some(x.clone()); }
                    9 => { r.f_color = Some(x.clone()); }
                    10 => { r.f_backgroundColor = Some(x.clone()); }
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
                Some(0) => { r.f_display = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_alignItems = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_justifyContent = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_border = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_fontSize = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_lineHeight = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_height = Some(x.clone()); order.push(6); }
                Some(7) => { r.f_width = Some(x.clone()); order.push(7); }
                Some(8) => { r.f_borderRadius = Some(x.clone()); order.push(8); }
                Some(9) => { r.f_color = Some(x.clone()); order.push(9); }
                Some(10) => { r.f_backgroundColor = Some(x.clone()); order.push(10); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((11 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record WidgetColorfulWidgetColorful_ScopesTypeData (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_WidgetColorfulWidgetColorful_ScopesTypeData {
    pub f_scopes: Option<V>,
    pub f_type: Option<V>,
    pub f_data: Option<V>,
    pub f_storeKeys: Option<V>,
    pub f_schema: Option<V>,
    pub f_required: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 6), an extra key by 6 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_WidgetColorfulWidgetColorful_ScopesTypeData {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_WidgetColorfulWidgetColorful_ScopesTypeData { f_scopes: None, f_type: None, f_data: None, f_storeKeys: None, f_schema: None, f_required: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_WidgetColorfulWidgetColorful_ScopesTypeData {
    pub const KEYS: [&'static str; 6] = ["scopes", "type", "data", "storeKeys", "schema", "required"];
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
        self.order = crate::rt::order_add(&self.order, &[(6 + self.extra.len() - 1) as u16]);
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
            if c < 6 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 6) { kv.push((k.clone(), v.clone())); }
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
                _ => { r.extra.push((k.clone(), x.clone())); order.push((6 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}

/// typed entry of WidgetColorful_WidgetColorful (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetColorful_WidgetColorful(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetColorful_WidgetColorful(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_opt_16 = crate::rt::Lv::undef();
    let mut v_opt_18 = crate::rt::Lv::undef();
    let mut v_opt_20 = crate::rt::Lv::undef();
    let mut v_opt_23 = crate::rt::Lv::undef();
    let mut v_t_30 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_t_36 = crate::rt::Lv::undef();
    let mut v_opt_34 = crate::rt::Lv::undef();
    let mut v_t_35 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_t_42 = crate::rt::Lv::undef();
    let mut v_port_44 = crate::rt::Lv::undef();
    let mut v_port_45 = crate::rt::Lv::undef();
    let mut v_port_46 = crate::rt::Lv::undef();
    let mut v_t_51 = crate::rt::Lv::undef();
    let mut v_opt_48 = crate::rt::Lv::undef();
    let mut v_opt_50 = crate::rt::Lv::undef();
    let mut v_port_52 = crate::rt::Lv::undef();
    let mut v_t_54 = crate::rt::Lv::undef();
    let mut t_prop_43: Option<std::rc::Rc<R_WidgetColorfulWidgetColorful_DisplayAlignItemsJustifyContent>> = None;
    let mut g_prop_43 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(&v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(&v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&v_arg_0, "onChange")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(&v_arg_0, "showValidity")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(&v_arg_0, "valid")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(&v_arg_0, "errors")?));
    let mut v_required = crate::rt::Lv::of((member_lit(&v_arg_0, "required")?));
    let mut v_ColorfulPicker = crate::rt::Lv::of((member_lit(&v_arg_0, "ColorfulPicker")?));
    let mut v_handleOnChange = crate::rt::Lv::of((adapters::derived_fn(&[crate::rt::with_typed(proc_value(p_WidgetColorful_WidgetColorful_lambda_16, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""), 2322239162, t_WidgetColorful_WidgetColorful_lambda_16 as usize), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()])]) /* state.derived-function */?));
    let mut v_port_12 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_13 = crate::rt::Lv::of(destructure(&*v_port_12, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_12, "palette")?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_16, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_16, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema?.getIn")?));
    }
    let mut v_hideTitle = crate::rt::Lv::of(v_opt_16.clone());
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_18, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_18, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("pickerWidth")])], "schema?.getIn")?));
    }
    let mut v_pickerWidth = crate::rt::Lv::of(v_opt_18.clone());
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_20, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_20, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("pickerHeight")])], "schema?.getIn")?));
    }
    let mut v_pickerHeight = crate::rt::Lv::of(v_opt_20.clone());
    let mut v_pickerStyles = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetColorful_WidgetColorful_lambda_17, vec![v_valid.clone(), v_palette.clone(), v_pickerWidth.clone(), v_pickerHeight.clone()], ""), arr(vec![v_palette.clone(), v_pickerWidth.clone(), v_pickerHeight.clone(), v_valid.clone()])]) /* state.derived */?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_23, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_23, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showValueText")])], "schema?.getIn")?));
    }
    let mut v_showValueText = crate::rt::Lv::of(v_opt_23.clone());
    let mut v_colorString = crate::rt::Lv::of((p_WidgetColorful_getColorString(&[], &[v_value.clone()])?));
    let mut v_port_25 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&*v_hideTitle)) {
        crate::rt::put_v(&mut *v_t_30, V::Null);
    } else {
        crate::rt::put_v(&mut *v_port_26, adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?);
        crate::rt::put_v(&mut *v_t_27, not(&V::Bool(truthy(&*v_valid))));
        crate::rt::put_v(&mut *v_port_28, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_t_30, (adapters::element(v_port_26.clone(), &[("error", (if truthy(&*v_t_27) { v_showValidity.clone() } else { v_t_27.clone() }))], &[v_port_28.clone(), (if (truthy(&*v_required)) { crate::lit!(" *") } else { V::Null })], "")?));
    }
    let mut v_port_31 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    if (type_is(&*v_value, "string")) {
        crate::rt::put_v(&mut *v_t_36, v_value.clone());
    } else {
        if (truthy(&(adapters::is_map_of(&*v_value)?))) {
            if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_34, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_34, (adapters::lib_method("immutable.toJS", &[v_value.clone()], "value?.toJS")?));
            }
            crate::rt::put_v(&mut *v_t_35, v_opt_34.clone());
        } else {
            crate::rt::put_v(&mut *v_t_35, (if (truthy(&(if (truthy(&*v_value)) { V::Bool(type_is(&*v_value, "object")) } else { v_value.clone() }))) { v_value.clone() } else { crate::lit!("") }));
        }
        crate::rt::put_v(&mut *v_t_36, v_t_35.clone());
    }
    let mut v_port_37 = crate::rt::Lv::of(adapters::element(v_ColorfulPicker.clone(), &[("color", v_t_36.clone()), ("onChange", v_handleOnChange.clone()), ("style", v_pickerStyles.clone())], &[], "")?);
    let mut v_port_38 = crate::rt::Lv::of(adapters::element(v_port_31.clone(), &[("style", obj_lit(vec![("display", crate::lit!("flex")), ("width", crate::lit!("100%"))]))], &[v_port_37.clone()], "")?);
    if (truthy(&(if (truthy(&*v_showValueText)) { v_value.clone() } else { v_showValueText.clone() }))) {
        crate::rt::put_v(&mut *v_port_39, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        crate::rt::put_v(&mut *v_port_40, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        if (truthy(&*v_colorString)) {
            crate::rt::put_v(&mut *v_t_42, (method_call(&*v_palette, &crate::lit!("getContrastText"), &[v_colorString.clone()], false, false, "palette.getContrastText")?));
        } else {
            crate::rt::put_v(&mut *v_t_42, V::Undef);
        }
        t_prop_43 = Some({ let s0 = crate::lit!("inline-flex"); let s1 = crate::lit!("center"); let s2 = crate::lit!("center"); let s3 = add(&crate::lit!("1px solid "), &member_lit(&*v_palette, "divider")?)?; let s4 = crate::lit!("14px"); let s5 = n(0.0_f64); let s6 = crate::lit!("18px"); let s7 = crate::lit!("18px"); let s8 = n(1.0_f64); let s9 = v_colorString.clone(); let s10 = v_t_42.clone(); let mut r: R_WidgetColorfulWidgetColorful_DisplayAlignItemsJustifyContent = R_WidgetColorfulWidgetColorful_DisplayAlignItemsJustifyContent { f_display: Some(s0), f_alignItems: Some(s1), f_justifyContent: Some(s2), f_border: Some(s3), f_fontSize: Some(s4), f_lineHeight: Some(s5), f_height: Some(s6), f_width: Some(s7), f_borderRadius: Some(s8), f_color: Some(s10), f_backgroundColor: Some(s9), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3, 4, 5, 6, 7, 8, 10, 9]), ..Default::default() }; std::rc::Rc::new(r) });
        crate::rt::put_v(&mut *v_port_44, adapters::port("framework.element", &[crate::lit!("span"), V::Null, crate::lit!("a")], "")?);
        crate::rt::put_v(&mut *v_port_45, adapters::element(v_port_40.clone(), &[("sx", (match &t_prop_43 { Some(r) => r.to_v(), None => g_prop_43.clone() }))], &[v_port_44.clone()], "")?);
        crate::rt::put_v(&mut *v_port_46, adapters::port("@mui/material/FormHelperText.value.FormHelperText", &[], "")?);
        if (type_is(&*v_value, "string")) {
            crate::rt::put_v(&mut *v_t_51, v_value.clone());
        } else {
            if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_48, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_48, (adapters::lib_method("immutable.map", &[v_value.clone(), crate::rt::with_typed(proc_value(p_WidgetColorful_WidgetColorful_lambda_18, vec![], ""), 591552515, t_WidgetColorful_WidgetColorful_lambda_18 as usize)], "")?));
            }
            if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_50, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_50, (adapters::lib_method("immutable.valueSeq", &[v_opt_48.clone()], "")?));
            }
            crate::rt::put_v(&mut *v_t_51, v_opt_50.clone());
        }
        crate::rt::put_v(&mut *v_port_52, adapters::port("framework.element", &[v_port_46.clone(), V::Null, v_t_51.clone()], "")?);
        crate::rt::put_v(&mut *v_t_54, (adapters::element(v_port_39.clone(), &[("ml", n(0.5_f64)), ("sx", obj_lit(vec![("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("gap", n(0.75_f64))]))], &[v_port_45.clone(), v_port_52.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_54, V::Null);
    }
    let mut v_port_55 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_25.clone(), V::Null, v_t_30.clone(), v_port_38.clone(), v_t_54.clone(), v_port_55.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetColorful (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:29#WidgetColorful
pub fn p_WidgetColorful_WidgetColorful(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetColorful_WidgetColorful(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_16 = crate::rt::Lv::undef();
    let mut v_opt_18 = crate::rt::Lv::undef();
    let mut v_opt_20 = crate::rt::Lv::undef();
    let mut v_opt_23 = crate::rt::Lv::undef();
    let mut v_t_30 = crate::rt::Lv::undef();
    let mut v_port_26 = crate::rt::Lv::undef();
    let mut v_t_27 = crate::rt::Lv::undef();
    let mut v_port_28 = crate::rt::Lv::undef();
    let mut v_t_36 = crate::rt::Lv::undef();
    let mut v_opt_34 = crate::rt::Lv::undef();
    let mut v_t_35 = crate::rt::Lv::undef();
    let mut v_port_39 = crate::rt::Lv::undef();
    let mut v_port_40 = crate::rt::Lv::undef();
    let mut v_t_42 = crate::rt::Lv::undef();
    let mut v_prop_43 = crate::rt::Lv::undef();
    let mut v_port_44 = crate::rt::Lv::undef();
    let mut v_port_45 = crate::rt::Lv::undef();
    let mut v_port_46 = crate::rt::Lv::undef();
    let mut v_t_51 = crate::rt::Lv::undef();
    let mut v_opt_48 = crate::rt::Lv::undef();
    let mut v_opt_50 = crate::rt::Lv::undef();
    let mut v_port_52 = crate::rt::Lv::undef();
    let mut v_t_54 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_showValidity = crate::rt::Lv::of((member_lit(v_arg_0, "showValidity")?));
    let mut v_valid = crate::rt::Lv::of((member_lit(v_arg_0, "valid")?));
    let mut v_errors = crate::rt::Lv::of((member_lit(v_arg_0, "errors")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_ColorfulPicker = crate::rt::Lv::of((member_lit(v_arg_0, "ColorfulPicker")?));
    let mut v_handleOnChange = crate::rt::Lv::of((adapters::derived_fn(&[crate::rt::with_typed(proc_value(p_WidgetColorful_WidgetColorful_lambda_16, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""), 2322239162, t_WidgetColorful_WidgetColorful_lambda_16 as usize), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()])]) /* state.derived-function */?));
    let mut v_port_12 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_13 = crate::rt::Lv::of(destructure(&*v_port_12, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_12, "palette")?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_16, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_16, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema?.getIn")?));
    }
    let mut v_hideTitle = crate::rt::Lv::of(v_opt_16.clone());
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_18, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_18, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("pickerWidth")])], "schema?.getIn")?));
    }
    let mut v_pickerWidth = crate::rt::Lv::of(v_opt_18.clone());
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_20, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_20, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("pickerHeight")])], "schema?.getIn")?));
    }
    let mut v_pickerHeight = crate::rt::Lv::of(v_opt_20.clone());
    let mut v_pickerStyles = crate::rt::Lv::of((adapters::derived(&[proc_value(p_WidgetColorful_WidgetColorful_lambda_17, vec![v_valid.clone(), v_palette.clone(), v_pickerWidth.clone(), v_pickerHeight.clone()], ""), arr(vec![v_palette.clone(), v_pickerWidth.clone(), v_pickerHeight.clone(), v_valid.clone()])]) /* state.derived */?));
    if ((strict_eq(&*v_schema, &V::Null)) || matches!(*v_schema, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_23, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_23, (adapters::lib_method("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showValueText")])], "schema?.getIn")?));
    }
    let mut v_showValueText = crate::rt::Lv::of(v_opt_23.clone());
    let mut v_colorString = crate::rt::Lv::of((p_WidgetColorful_getColorString(&[], &[v_value.clone()])?));
    let mut v_port_25 = crate::rt::Lv::of(adapters::port("framework.fragment", &[], "")?);
    if (truthy(&*v_hideTitle)) {
        crate::rt::put_v(&mut *v_t_30, V::Null);
    } else {
        crate::rt::put_v(&mut *v_port_26, adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?);
        crate::rt::put_v(&mut *v_t_27, not(&V::Bool(truthy(&*v_valid))));
        crate::rt::put_v(&mut *v_port_28, adapters::element(declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), &[("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())], &[], "")?);
        crate::rt::put_v(&mut *v_t_30, (adapters::element(v_port_26.clone(), &[("error", (if truthy(&*v_t_27) { v_showValidity.clone() } else { v_t_27.clone() }))], &[v_port_28.clone(), (if (truthy(&*v_required)) { crate::lit!(" *") } else { V::Null })], "")?));
    }
    let mut v_port_31 = crate::rt::Lv::of(adapters::port("@mui/material/Box.value.Box", &[], "")?);
    if (type_is(&*v_value, "string")) {
        crate::rt::put_v(&mut *v_t_36, v_value.clone());
    } else {
        if (truthy(&(adapters::is_map_of(&*v_value)?))) {
            if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_34, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_34, (adapters::lib_method("immutable.toJS", &[v_value.clone()], "value?.toJS")?));
            }
            crate::rt::put_v(&mut *v_t_35, v_opt_34.clone());
        } else {
            crate::rt::put_v(&mut *v_t_35, (if (truthy(&(if (truthy(&*v_value)) { V::Bool(type_is(&*v_value, "object")) } else { v_value.clone() }))) { v_value.clone() } else { crate::lit!("") }));
        }
        crate::rt::put_v(&mut *v_t_36, v_t_35.clone());
    }
    let mut v_port_37 = crate::rt::Lv::of(adapters::element(v_ColorfulPicker.clone(), &[("color", v_t_36.clone()), ("onChange", v_handleOnChange.clone()), ("style", v_pickerStyles.clone())], &[], "")?);
    let mut v_port_38 = crate::rt::Lv::of(adapters::element(v_port_31.clone(), &[("style", obj_lit(vec![("display", crate::lit!("flex")), ("width", crate::lit!("100%"))]))], &[v_port_37.clone()], "")?);
    if (truthy(&(if (truthy(&*v_showValueText)) { v_value.clone() } else { v_showValueText.clone() }))) {
        crate::rt::put_v(&mut *v_port_39, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        crate::rt::put_v(&mut *v_port_40, adapters::port("@mui/material/Box.value.Box", &[], "")?);
        if (truthy(&*v_colorString)) {
            crate::rt::put_v(&mut *v_t_42, (method_call(&*v_palette, &crate::lit!("getContrastText"), &[v_colorString.clone()], false, false, "palette.getContrastText")?));
        } else {
            crate::rt::put_v(&mut *v_t_42, V::Undef);
        }
        crate::rt::put_v(&mut *v_prop_43, obj_lit(vec![("display", crate::lit!("inline-flex")), ("alignItems", crate::lit!("center")), ("justifyContent", crate::lit!("center")), ("border", add(&crate::lit!("1px solid "), &member_lit(&*v_palette, "divider")?)?), ("fontSize", crate::lit!("14px")), ("lineHeight", n(0.0_f64)), ("height", crate::lit!("18px")), ("width", crate::lit!("18px")), ("borderRadius", n(1.0_f64)), ("backgroundColor", v_colorString.clone()), ("color", v_t_42.clone())]));
        crate::rt::put_v(&mut *v_port_44, adapters::port("framework.element", &[crate::lit!("span"), V::Null, crate::lit!("a")], "")?);
        crate::rt::put_v(&mut *v_port_45, adapters::element(v_port_40.clone(), &[("sx", v_prop_43.clone())], &[v_port_44.clone()], "")?);
        crate::rt::put_v(&mut *v_port_46, adapters::port("@mui/material/FormHelperText.value.FormHelperText", &[], "")?);
        if (type_is(&*v_value, "string")) {
            crate::rt::put_v(&mut *v_t_51, v_value.clone());
        } else {
            if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_48, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_48, (adapters::lib_method("immutable.map", &[v_value.clone(), crate::rt::with_typed(proc_value(p_WidgetColorful_WidgetColorful_lambda_18, vec![], ""), 591552515, t_WidgetColorful_WidgetColorful_lambda_18 as usize)], "")?));
            }
            if ((strict_eq(&*v_value, &V::Null)) || matches!(*v_value, V::Undef)) {
                crate::rt::put_v(&mut *v_opt_50, V::Undef);
            } else {
                crate::rt::put_v(&mut *v_opt_50, (adapters::lib_method("immutable.valueSeq", &[v_opt_48.clone()], "")?));
            }
            crate::rt::put_v(&mut *v_t_51, v_opt_50.clone());
        }
        crate::rt::put_v(&mut *v_port_52, adapters::port("framework.element", &[v_port_46.clone(), V::Null, v_t_51.clone()], "")?);
        crate::rt::put_v(&mut *v_t_54, (adapters::element(v_port_39.clone(), &[("ml", n(0.5_f64)), ("sx", obj_lit(vec![("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("gap", n(0.75_f64))]))], &[v_port_45.clone(), v_port_52.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_54, V::Null);
    }
    let mut v_port_55 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), &[("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())], &[], "")?);
    return Ok((adapters::port("framework.element", &[v_port_25.clone(), V::Null, v_t_30.clone(), v_port_38.clone(), v_t_54.clone(), v_port_55.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetColorful_WidgetColorful_lambda_16 (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetColorful_WidgetColorful_lambda_16(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetColorful_WidgetColorful_lambda_16(bound, a_0)); }
    let mut t_color: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_color = crate::rt::Lv::undef();
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = bound_lent(bound, 0, &mut ao_h_onChange);
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = bound_lent(bound, 1, &mut ao_h_storeKeys);
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = bound_lent(bound, 2, &mut ao_h_schema);
    let mut ao_h_required = V::Undef;
    let v_required: &V = bound_lent(bound, 3, &mut ao_h_required);
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_acc_4 = crate::rt::Lv::undef();
    let mut v_i_3 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_done_8 = crate::rt::Lv::undef();
    let mut v_part_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_k = crate::rt::Lv::undef();
    let mut v_part_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_v = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_ret_14 = crate::rt::Lv::undef();
    if (type_is(&(match &t_color { Some(r) => r.to_v(), None => g_color.clone() }), "string")) {
        crate::rt::put_v(&mut *v_t_18, (match &t_color { Some(r) => r.to_v(), None => g_color.clone() }));
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::port("js.Object.entries", &[(match &t_color { Some(r) => r.to_v(), None => g_color.clone() })], "Object.entries")?);
        if (!(kind_is(&*v_port_2, "list")) && !(kind_is(&property(&*v_port_2, &crate::lit!("map"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.entries(color).map is not a function")], "")?));
        } else {
            crate::rt::put_v(&mut *v_acc_4, arr(vec![]));
            crate::rt::put_v(&mut *v_i_3, n(1.0_f64));
            while truthy(&compare("le", &*v_i_3, &count(&coalesce(&*v_port_2, &arr(vec![])))?)?) {
                crate::rt::put_v(&mut *v_port_7, adapters::loop_port("iterator", &[(at(&*v_port_2, &*v_i_3)?)], "")?);
                crate::rt::put_v(&mut *v_done_8, V::Bool(false));
                crate::rt::put_v(&mut *v_part_9, V::Undef);
                if truthy(&not(&*v_done_8)) {
                    crate::rt::put_v(&mut *v_port_10, adapters::loop_port("next", &[v_port_7.clone()], "")?);
                    if truthy(&member_lit(&*v_port_10, "done")?) {
                        crate::rt::put_v(&mut *v_done_8, V::Bool(true));
                    } else {
                        crate::rt::put_v(&mut *v_part_9, member_lit(&*v_port_10, "value")?);
                    }
                }
                crate::rt::put_v(&mut *v_k, v_part_9.clone());
                crate::rt::put_v(&mut *v_part_11, V::Undef);
                if truthy(&not(&*v_done_8)) {
                    crate::rt::put_v(&mut *v_port_12, adapters::loop_port("next", &[v_port_7.clone()], "")?);
                    if truthy(&member_lit(&*v_port_12, "done")?) {
                        crate::rt::put_v(&mut *v_done_8, V::Bool(true));
                    } else {
                        crate::rt::put_v(&mut *v_part_11, member_lit(&*v_port_12, "value")?);
                    }
                }
                crate::rt::put_v(&mut *v_v, v_part_11.clone());
                if truthy(&not(&*v_done_8)) {
                    crate::rt::put_v(&mut *v_port_13, adapters::port("js.iteratorClose", &[v_port_7.clone()], "")?);
                }
                crate::rt::put_v(&mut *v_ret_14, V::Null);
                if (true) {
                    if truthy(&(adapters::port("js.Number.isNaN", &[v_v.clone()], "Number.isNaN")?)) {
                        if (strict_eq(&*v_k, &crate::lit!("a"))) {
                            crate::rt::put_v(&mut *v_v, n(1.0_f64));
                        } else if (strict_eq(&*v_k, &crate::lit!("l"))) {
                            crate::rt::put_v(&mut *v_v, n(100.0_f64));
                        } else if truthy(&{ let t = { let t = V::Bool(strict_eq(&*v_k, &crate::lit!("h"))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_k, &crate::lit!("s"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_k, &crate::lit!("v"))) } }) {
                            crate::rt::put_v(&mut *v_v, n(0.0_f64));
                        } else if truthy(&{ let t = { let t = V::Bool(strict_eq(&*v_k, &crate::lit!("r"))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_k, &crate::lit!("g"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_k, &crate::lit!("b"))) } }) {
                            crate::rt::put_v(&mut *v_v, n(0.0_f64));
                        }
                    }
                    crate::rt::put_v(&mut *v_ret_14, arr(vec![v_k.clone(), v_v.clone()]));
                }
                append_in_place(&mut *v_acc_4, &[v_ret_14.clone()])?;
                *v_i_3 = add(&*v_i_3, &n(1.0_f64))?;
            }
            crate::rt::put_v(&mut *v_t_18, (p_createMap_fromJSOrdered(&[], &[(adapters::port("js.Object.fromEntries", &[v_acc_4.clone()], "Object.fromEntries")?)])?));
        }
    }
    let mut v_called_1 = crate::rt::Lv::of((match crate::rt::typed_entry(&v_onChange, 1767891529) { Some((e, b)) => { let t: fn(&[V], &std::rc::Rc<R_WidgetColorfulWidgetColorful_ScopesTypeData>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &std::rc::Rc<R_WidgetColorfulWidgetColorful_ScopesTypeData>) -> R>(e) }; t(b, &{ let s0 = v_storeKeys.clone(); let s1 = arr(vec![crate::lit!("value")]); let s2 = crate::lit!("set"); let s3 = obj_lit(vec![("value", v_t_18.clone())]); let s4 = v_schema.clone(); let s5 = v_required.clone(); let mut r: R_WidgetColorfulWidgetColorful_ScopesTypeData = R_WidgetColorfulWidgetColorful_ScopesTypeData { f_scopes: Some(s1), f_type: Some(s2), f_data: Some(s3), f_storeKeys: Some(s0), f_schema: Some(s4), f_required: Some(s5), order: crate::rt::order_add(&crate::rt::order_empty(), &[3, 0, 1, 2, 4, 5]), ..Default::default() }; std::rc::Rc::new(r) }) } None => (match crate::rt::typed_entry(&v_onChange, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_t_18.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange") }) })?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetColorful_WidgetColorful_lambda_16 (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:36#WidgetColorful_WidgetColorful_lambda_16
pub fn p_WidgetColorful_WidgetColorful_lambda_16(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_WidgetColorful_WidgetColorful_lambda_16(bound, &a_0);
        }
    }
    let v_color: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_required) };
    let mut v_t_18 = crate::rt::Lv::undef();
    let mut v_port_2 = crate::rt::Lv::undef();
    let mut v_acc_4 = crate::rt::Lv::undef();
    let mut v_i_3 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_done_8 = crate::rt::Lv::undef();
    let mut v_part_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_k = crate::rt::Lv::undef();
    let mut v_part_11 = crate::rt::Lv::undef();
    let mut v_port_12 = crate::rt::Lv::undef();
    let mut v_v = crate::rt::Lv::undef();
    let mut v_port_13 = crate::rt::Lv::undef();
    let mut v_ret_14 = crate::rt::Lv::undef();
    if (type_is(&v_color, "string")) {
        crate::rt::put_v(&mut *v_t_18, v_color.clone());
    } else {
        crate::rt::put_v(&mut *v_port_2, adapters::port("js.Object.entries", &[v_color.clone()], "Object.entries")?);
        if (!(kind_is(&*v_port_2, "list")) && !(kind_is(&property(&*v_port_2, &crate::lit!("map"))?, "function"))) {
            return Err((adapters::port("js.new.TypeError", &[crate::lit!("Object.entries(color).map is not a function")], "")?));
        } else {
            crate::rt::put_v(&mut *v_acc_4, arr(vec![]));
            crate::rt::put_v(&mut *v_i_3, n(1.0_f64));
            while truthy(&compare("le", &*v_i_3, &count(&coalesce(&*v_port_2, &arr(vec![])))?)?) {
                crate::rt::put_v(&mut *v_port_7, adapters::loop_port("iterator", &[(at(&*v_port_2, &*v_i_3)?)], "")?);
                crate::rt::put_v(&mut *v_done_8, V::Bool(false));
                crate::rt::put_v(&mut *v_part_9, V::Undef);
                if truthy(&not(&*v_done_8)) {
                    crate::rt::put_v(&mut *v_port_10, adapters::loop_port("next", &[v_port_7.clone()], "")?);
                    if truthy(&member_lit(&*v_port_10, "done")?) {
                        crate::rt::put_v(&mut *v_done_8, V::Bool(true));
                    } else {
                        crate::rt::put_v(&mut *v_part_9, member_lit(&*v_port_10, "value")?);
                    }
                }
                crate::rt::put_v(&mut *v_k, v_part_9.clone());
                crate::rt::put_v(&mut *v_part_11, V::Undef);
                if truthy(&not(&*v_done_8)) {
                    crate::rt::put_v(&mut *v_port_12, adapters::loop_port("next", &[v_port_7.clone()], "")?);
                    if truthy(&member_lit(&*v_port_12, "done")?) {
                        crate::rt::put_v(&mut *v_done_8, V::Bool(true));
                    } else {
                        crate::rt::put_v(&mut *v_part_11, member_lit(&*v_port_12, "value")?);
                    }
                }
                crate::rt::put_v(&mut *v_v, v_part_11.clone());
                if truthy(&not(&*v_done_8)) {
                    crate::rt::put_v(&mut *v_port_13, adapters::port("js.iteratorClose", &[v_port_7.clone()], "")?);
                }
                crate::rt::put_v(&mut *v_ret_14, V::Null);
                if (true) {
                    if truthy(&(adapters::port("js.Number.isNaN", &[v_v.clone()], "Number.isNaN")?)) {
                        if (strict_eq(&*v_k, &crate::lit!("a"))) {
                            crate::rt::put_v(&mut *v_v, n(1.0_f64));
                        } else if (strict_eq(&*v_k, &crate::lit!("l"))) {
                            crate::rt::put_v(&mut *v_v, n(100.0_f64));
                        } else if truthy(&{ let t = { let t = V::Bool(strict_eq(&*v_k, &crate::lit!("h"))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_k, &crate::lit!("s"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_k, &crate::lit!("v"))) } }) {
                            crate::rt::put_v(&mut *v_v, n(0.0_f64));
                        } else if truthy(&{ let t = { let t = V::Bool(strict_eq(&*v_k, &crate::lit!("r"))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_k, &crate::lit!("g"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_k, &crate::lit!("b"))) } }) {
                            crate::rt::put_v(&mut *v_v, n(0.0_f64));
                        }
                    }
                    crate::rt::put_v(&mut *v_ret_14, arr(vec![v_k.clone(), v_v.clone()]));
                }
                append_in_place(&mut *v_acc_4, &[v_ret_14.clone()])?;
                *v_i_3 = add(&*v_i_3, &n(1.0_f64))?;
            }
            crate::rt::put_v(&mut *v_t_18, (p_createMap_fromJSOrdered(&[], &[(adapters::port("js.Object.fromEntries", &[v_acc_4.clone()], "Object.fromEntries")?)])?));
        }
    }
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj_lit(vec![("value", v_t_18.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetColorful_WidgetColorful_lambda_17 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetColorful_WidgetColorful_lambda_17(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetColorful_WidgetColorful_lambda_17(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_valid = V::Undef;
    let v_valid: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_valid) };
    let mut ao_h_palette = V::Undef;
    let v_palette: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_palette) };
    let mut ao_h_pickerWidth = V::Undef;
    let v_pickerWidth: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_pickerWidth) };
    let mut ao_h_pickerHeight = V::Undef;
    let v_pickerHeight: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_pickerHeight) };
    return Ok(obj_lit(vec![("borderColor", (if (truthy(&v_valid)) { member_lit(&v_palette, "divider")? } else { member_lit(&member_lit(&v_palette, "error")?, "main")? })), ("width", (if (truthy(&v_pickerWidth)) { v_pickerWidth.clone() } else { crate::lit!("100%") })), ("height", v_pickerHeight.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetColorful_WidgetColorful_lambda_17 (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:79#WidgetColorful_WidgetColorful_lambda_17
pub fn p_WidgetColorful_WidgetColorful_lambda_17(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_valid = V::Undef;
    let v_valid: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_valid) };
    let mut ao_h_palette = V::Undef;
    let v_palette: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_palette) };
    let mut ao_h_pickerWidth = V::Undef;
    let v_pickerWidth: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_pickerWidth) };
    let mut ao_h_pickerHeight = V::Undef;
    let v_pickerHeight: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_pickerHeight) };
    return Ok(obj_lit(vec![("borderColor", (if (truthy(&v_valid)) { member_lit(&v_palette, "divider")? } else { member_lit(&member_lit(&v_palette, "error")?, "main")? })), ("width", (if (truthy(&v_pickerWidth)) { v_pickerWidth.clone() } else { crate::lit!("100%") })), ("height", v_pickerHeight.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getColorString (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:143#getColorString
pub fn p_WidgetColorful_getColorString(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_4 = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_port_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_port_10 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_15 = crate::rt::Lv::undef();
    let mut v_port_16 = crate::rt::Lv::undef();
    let mut v_port_17 = crate::rt::Lv::undef();
    let mut v_port_18 = crate::rt::Lv::undef();
    let mut v_port_19 = crate::rt::Lv::undef();
    if (type_is(v_value, "string")) {
        return Ok((*v_value).clone());
    } else {
        if (truthy(&(adapters::is_map_of(&(*v_value))?))) {
            crate::rt::put_v(&mut *v_t_4, (adapters::im_has_slot(&(*v_value), crate::slot!("r"), &crate::lit!("r"), "value.has")?));
            if (truthy(&*v_t_4)) {
                crate::rt::put_v(&mut *v_t_4, (adapters::im_has_slot(&(*v_value), crate::slot!("g"), &crate::lit!("g"), "value.has")?));
            }
            crate::rt::put_v(&mut *v_t_6, v_t_4.clone());
            if (truthy(&*v_t_6)) {
                crate::rt::put_v(&mut *v_t_6, (adapters::im_has_slot(&(*v_value), crate::slot!("b"), &crate::lit!("b"), "value.has")?));
            }
            if (truthy(&*v_t_6)) {
                crate::rt::put_v(&mut *v_port_7, adapters::im_get_slot(&(*v_value), crate::slot!("r"), &crate::lit!("r"), "value.get")?);
                crate::rt::put_v(&mut *v_port_8, adapters::im_get_slot(&(*v_value), crate::slot!("g"), &crate::lit!("g"), "value.get")?);
                crate::rt::put_v(&mut *v_port_9, adapters::im_get_slot(&(*v_value), crate::slot!("b"), &crate::lit!("b"), "value.get")?);
                crate::rt::put_v(&mut *v_port_10, adapters::lib_method("immutable.get", &[(*v_value).clone(), crate::lit!("a"), n(1.0_f64)], "value.get")?);
                return Ok(add(&add(&add(&add(&add(&add(&add(&add(&crate::lit!("rgb("), &string_of(&*v_port_7)?)?, &crate::lit!(", "))?, &string_of(&*v_port_8)?)?, &crate::lit!(", "))?, &string_of(&*v_port_9)?)?, &crate::lit!(", "))?, &string_of(&*v_port_10)?)?, &crate::lit!(")"))?);
            } else {
                crate::rt::put_v(&mut *v_t_13, (adapters::im_has_slot(&(*v_value), crate::slot!("h"), &crate::lit!("h"), "value.has")?));
                if (truthy(&*v_t_13)) {
                    crate::rt::put_v(&mut *v_t_13, (adapters::im_has_slot(&(*v_value), crate::slot!("s"), &crate::lit!("s"), "value.has")?));
                }
                crate::rt::put_v(&mut *v_t_15, v_t_13.clone());
                if (truthy(&*v_t_15)) {
                    crate::rt::put_v(&mut *v_t_15, (adapters::im_has_slot(&(*v_value), crate::slot!("l"), &crate::lit!("l"), "value.has")?));
                }
                if (truthy(&*v_t_15)) {
                    crate::rt::put_v(&mut *v_port_16, adapters::im_get_slot(&(*v_value), crate::slot!("h"), &crate::lit!("h"), "value.get")?);
                    crate::rt::put_v(&mut *v_port_17, adapters::im_get_slot(&(*v_value), crate::slot!("s"), &crate::lit!("s"), "value.get")?);
                    crate::rt::put_v(&mut *v_port_18, adapters::im_get_slot(&(*v_value), crate::slot!("l"), &crate::lit!("l"), "value.get")?);
                    crate::rt::put_v(&mut *v_port_19, adapters::lib_method("immutable.get", &[(*v_value).clone(), crate::lit!("a"), n(1.0_f64)], "value.get")?);
                    return Ok(add(&add(&add(&add(&add(&add(&add(&add(&crate::lit!("hsl("), &string_of(&*v_port_16)?)?, &crate::lit!(", "))?, &string_of(&*v_port_17)?)?, &crate::lit!("%, "))?, &string_of(&*v_port_18)?)?, &crate::lit!("%, "))?, &string_of(&*v_port_19)?)?, &crate::lit!(")"))?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of WidgetColorful_WidgetColorful_lambda_18 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_WidgetColorful_WidgetColorful_lambda_18(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_WidgetColorful_WidgetColorful_lambda_18(bound, a_0, a_1)); }
    let v_val: &V = a_0;
    let v_k: &V = a_1;
    return Ok((adapters::element(crate::lit!("span"), &[("key", (*v_k).clone())], &[(*v_k).clone(), crate::lit!(": "), (*v_val).clone(), crate::lit!(" ")], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WidgetColorful_WidgetColorful_lambda_18 (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:130#WidgetColorful_WidgetColorful_lambda_18
pub fn p_WidgetColorful_WidgetColorful_lambda_18(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_WidgetColorful_WidgetColorful_lambda_18(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_val = args.get(0).unwrap_or(&V::Undef);
    let v_k = args.get(1).unwrap_or(&V::Undef);
    return Ok((adapters::element(crate::lit!("span"), &[("key", (*v_k).clone())], &[(*v_k).clone(), crate::lit!(": "), (*v_val).clone(), crate::lit!(" ")], "")?));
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
        "WidgetColorful_WidgetColorful" => Some((p_WidgetColorful_WidgetColorful as ProcFn, &["arg_0"])),
        "WidgetColorful_WidgetColorful_lambda_16" => Some((p_WidgetColorful_WidgetColorful_lambda_16 as ProcFn, &["color", "onChange", "storeKeys", "schema", "required"])),
        "WidgetColorful_WidgetColorful_lambda_17" => Some((p_WidgetColorful_WidgetColorful_lambda_17 as ProcFn, &["valid", "palette", "pickerWidth", "pickerHeight"])),
        "WidgetColorful_getColorString" => Some((p_WidgetColorful_getColorString as ProcFn, &["value"])),
        "WidgetColorful_WidgetColorful_lambda_18" => Some((p_WidgetColorful_WidgetColorful_lambda_18 as ProcFn, &["val", "k"])),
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
