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
/// the library's own record BlockColorBlock_BackgroundMarginTopBoxShadow (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_BlockColorBlock_BackgroundMarginTopBoxShadow {
    pub f_background: Option<V>,
    pub f_marginTop: Option<V>,
    pub f_boxShadow: Option<V>,
    pub f_borderRadius: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_BlockColorBlock_BackgroundMarginTopBoxShadow {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_BlockColorBlock_BackgroundMarginTopBoxShadow { f_background: None, f_marginTop: None, f_boxShadow: None, f_borderRadius: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_BlockColorBlock_BackgroundMarginTopBoxShadow {
    pub const KEYS: [&'static str; 4] = ["background", "marginTop", "boxShadow", "borderRadius"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_background.as_ref().map(|x| (*x).clone()),
            1 => self.f_marginTop.as_ref().map(|x| (*x).clone()),
            2 => self.f_boxShadow.as_ref().map(|x| (*x).clone()),
            3 => self.f_borderRadius.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(4 + self.extra.len() - 1) as u16]);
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
            if c < 4 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 4) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_background = Some(x.clone()); }
                    1 => { r.f_marginTop = Some(x.clone()); }
                    2 => { r.f_boxShadow = Some(x.clone()); }
                    3 => { r.f_borderRadius = Some(x.clone()); }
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
                Some(0) => { r.f_background = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_marginTop = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_boxShadow = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_borderRadius = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record BlockColorBlock_BodyCardInput (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_BlockColorBlock_BodyCardInput {
    pub f_body: Option<V>,
    pub f_card: Option<V>,
    pub f_input: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 3), an extra key by 3 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_BlockColorBlock_BodyCardInput {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_BlockColorBlock_BodyCardInput { f_body: None, f_card: None, f_input: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_BlockColorBlock_BodyCardInput {
    pub const KEYS: [&'static str; 3] = ["body", "card", "input"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_body.as_ref().map(|x| (*x).clone()),
            1 => self.f_card.as_ref().map(|x| (*x).clone()),
            2 => self.f_input.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(3 + self.extra.len() - 1) as u16]);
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
            if c < 3 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 3) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_body = Some(x.clone()); }
                    1 => { r.f_card = Some(x.clone()); }
                    2 => { r.f_input = Some(x.clone()); }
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
                Some(0) => { r.f_body = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_card = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_input = Some(x.clone()); order.push(2); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((3 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record BlockColorBlock_Default (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_BlockColorBlock_Default {
    pub f_default: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_BlockColorBlock_Default {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_BlockColorBlock_Default { f_default: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_BlockColorBlock_Default {
    pub const KEYS: [&'static str; 1] = ["default"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_default.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(1 + self.extra.len() - 1) as u16]);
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
            if c < 1 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 1) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_default = Some(x.clone()); }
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
                Some(0) => { r.f_default = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record CircleColorCircle_PaletteCircleSpacing (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_CircleColorCircle_PaletteCircleSpacing {
    pub f_palette: Option<V>,
    pub f_circleSpacing: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_CircleColorCircle_PaletteCircleSpacing {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_CircleColorCircle_PaletteCircleSpacing { f_palette: None, f_circleSpacing: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_CircleColorCircle_PaletteCircleSpacing {
    pub const KEYS: [&'static str; 2] = ["palette", "circleSpacing"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_palette.as_ref().map(|x| (*x).clone()),
            1 => self.f_circleSpacing.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(2 + self.extra.len() - 1) as u16]);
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
            if c < 2 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 2) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_palette = Some(x.clone()); }
                    1 => { r.f_circleSpacing = Some(x.clone()); }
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
                Some(0) => { r.f_palette = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_circleSpacing = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record CircleColorCircle_CircleSpacingCircleSize (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_CircleColorCircle_CircleSpacingCircleSize {
    pub f_circleSpacing: Option<V>,
    pub f_circleSize: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_CircleColorCircle_CircleSpacingCircleSize {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_CircleColorCircle_CircleSpacingCircleSize { f_circleSpacing: None, f_circleSize: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_CircleColorCircle_CircleSpacingCircleSize {
    pub const KEYS: [&'static str; 2] = ["circleSpacing", "circleSize"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_circleSpacing.as_ref().map(|x| (*x).clone()),
            1 => self.f_circleSize.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(2 + self.extra.len() - 1) as u16]);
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
            if c < 2 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 2) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_circleSpacing = Some(x.clone()); }
                    1 => { r.f_circleSize = Some(x.clone()); }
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
                Some(0) => { r.f_circleSpacing = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_circleSize = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record CircleColorCircleStatic_PaletteCircleSpacing (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_CircleColorCircleStatic_PaletteCircleSpacing {
    pub f_palette: Option<V>,
    pub f_circleSpacing: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_CircleColorCircleStatic_PaletteCircleSpacing {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_CircleColorCircleStatic_PaletteCircleSpacing { f_palette: None, f_circleSpacing: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_CircleColorCircleStatic_PaletteCircleSpacing {
    pub const KEYS: [&'static str; 2] = ["palette", "circleSpacing"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_palette.as_ref().map(|x| (*x).clone()),
            1 => self.f_circleSpacing.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(2 + self.extra.len() - 1) as u16]);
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
            if c < 2 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 2) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_palette = Some(x.clone()); }
                    1 => { r.f_circleSpacing = Some(x.clone()); }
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
                Some(0) => { r.f_palette = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_circleSpacing = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record CircleColorCircleStatic_CircleSpacing (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_CircleColorCircleStatic_CircleSpacing {
    pub f_circleSpacing: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_CircleColorCircleStatic_CircleSpacing {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_CircleColorCircleStatic_CircleSpacing { f_circleSpacing: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_CircleColorCircleStatic_CircleSpacing {
    pub const KEYS: [&'static str; 1] = ["circleSpacing"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_circleSpacing.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(1 + self.extra.len() - 1) as u16]);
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
            if c < 1 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 1) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_circleSpacing = Some(x.clone()); }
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
                Some(0) => { r.f_circleSpacing = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record Circlestyles_Default (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_Circlestyles_Default {
    pub f_default: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_Circlestyles_Default {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_Circlestyles_Default { f_default: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_Circlestyles_Default {
    pub const KEYS: [&'static str; 1] = ["default"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_default.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(1 + self.extra.len() - 1) as u16]);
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
            if c < 1 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 1) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_default = Some(x.clone()); }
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
                Some(0) => { r.f_default = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record Circlestyles_CardPickerTriangle (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_Circlestyles_CardPickerTriangle {
    pub f_card: Option<V>,
    pub f_picker: Option<V>,
    pub f_triangle: Option<V>,
    pub f_hash: Option<V>,
    pub f_input: Option<V>,
    pub f_alpha: Option<V>,
    pub f_body: Option<V>,
    pub f_material: Option<V>,
    pub f_wrap: Option<V>,
    pub f_compact: Option<V>,
    pub f_overflow: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 11), an extra key by 11 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_Circlestyles_CardPickerTriangle {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_Circlestyles_CardPickerTriangle { f_card: None, f_picker: None, f_triangle: None, f_hash: None, f_input: None, f_alpha: None, f_body: None, f_material: None, f_wrap: None, f_compact: None, f_overflow: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_Circlestyles_CardPickerTriangle {
    pub const KEYS: [&'static str; 11] = ["card", "picker", "triangle", "hash", "input", "alpha", "body", "material", "wrap", "compact", "overflow"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_card.as_ref().map(|x| (*x).clone()),
            1 => self.f_picker.as_ref().map(|x| (*x).clone()),
            2 => self.f_triangle.as_ref().map(|x| (*x).clone()),
            3 => self.f_hash.as_ref().map(|x| (*x).clone()),
            4 => self.f_input.as_ref().map(|x| (*x).clone()),
            5 => self.f_alpha.as_ref().map(|x| (*x).clone()),
            6 => self.f_body.as_ref().map(|x| (*x).clone()),
            7 => self.f_material.as_ref().map(|x| (*x).clone()),
            8 => self.f_wrap.as_ref().map(|x| (*x).clone()),
            9 => self.f_compact.as_ref().map(|x| (*x).clone()),
            10 => self.f_overflow.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_card = Some(x.clone()); }
                    1 => { r.f_picker = Some(x.clone()); }
                    2 => { r.f_triangle = Some(x.clone()); }
                    3 => { r.f_hash = Some(x.clone()); }
                    4 => { r.f_input = Some(x.clone()); }
                    5 => { r.f_alpha = Some(x.clone()); }
                    6 => { r.f_body = Some(x.clone()); }
                    7 => { r.f_material = Some(x.clone()); }
                    8 => { r.f_wrap = Some(x.clone()); }
                    9 => { r.f_compact = Some(x.clone()); }
                    10 => { r.f_overflow = Some(x.clone()); }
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
                Some(0) => { r.f_card = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_picker = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_triangle = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_hash = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_input = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_alpha = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_body = Some(x.clone()); order.push(6); }
                Some(7) => { r.f_material = Some(x.clone()); order.push(7); }
                Some(8) => { r.f_wrap = Some(x.clone()); order.push(8); }
                Some(9) => { r.f_compact = Some(x.clone()); order.push(9); }
                Some(10) => { r.f_overflow = Some(x.clone()); order.push(10); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((11 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record Circlestyles_BackgroundBoxShadowPaddingTop (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_Circlestyles_BackgroundBoxShadowPaddingTop {
    pub f_background: Option<V>,
    pub f_boxShadow: Option<V>,
    pub f_paddingTop: Option<V>,
    pub f_paddingLeft: Option<V>,
    pub f_marginLeft: Option<V>,
    pub f_marginRight: Option<V>,
    pub f_boxSizing: Option<V>,
    pub f_justifyContent: Option<V>,
    pub f_marginTop: Option<V>,
    pub f_width: Option<V>,
    pub f_padding: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 11), an extra key by 11 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_Circlestyles_BackgroundBoxShadowPaddingTop {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_Circlestyles_BackgroundBoxShadowPaddingTop { f_background: None, f_boxShadow: None, f_paddingTop: None, f_paddingLeft: None, f_marginLeft: None, f_marginRight: None, f_boxSizing: None, f_justifyContent: None, f_marginTop: None, f_width: None, f_padding: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_Circlestyles_BackgroundBoxShadowPaddingTop {
    pub const KEYS: [&'static str; 11] = ["background", "boxShadow", "paddingTop", "paddingLeft", "marginLeft", "marginRight", "boxSizing", "justifyContent", "marginTop", "width", "padding"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_background.as_ref().map(|x| (*x).clone()),
            1 => self.f_boxShadow.as_ref().map(|x| (*x).clone()),
            2 => self.f_paddingTop.as_ref().map(|x| (*x).clone()),
            3 => self.f_paddingLeft.as_ref().map(|x| (*x).clone()),
            4 => self.f_marginLeft.as_ref().map(|x| (*x).clone()),
            5 => self.f_marginRight.as_ref().map(|x| (*x).clone()),
            6 => self.f_boxSizing.as_ref().map(|x| (*x).clone()),
            7 => self.f_justifyContent.as_ref().map(|x| (*x).clone()),
            8 => self.f_marginTop.as_ref().map(|x| (*x).clone()),
            9 => self.f_width.as_ref().map(|x| (*x).clone()),
            10 => self.f_padding.as_ref().map(|x| (*x).clone()),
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
                    0 => { r.f_background = Some(x.clone()); }
                    1 => { r.f_boxShadow = Some(x.clone()); }
                    2 => { r.f_paddingTop = Some(x.clone()); }
                    3 => { r.f_paddingLeft = Some(x.clone()); }
                    4 => { r.f_marginLeft = Some(x.clone()); }
                    5 => { r.f_marginRight = Some(x.clone()); }
                    6 => { r.f_boxSizing = Some(x.clone()); }
                    7 => { r.f_justifyContent = Some(x.clone()); }
                    8 => { r.f_marginTop = Some(x.clone()); }
                    9 => { r.f_width = Some(x.clone()); }
                    10 => { r.f_padding = Some(x.clone()); }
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
                Some(0) => { r.f_background = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_boxShadow = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_paddingTop = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_paddingLeft = Some(x.clone()); order.push(3); }
                Some(4) => { r.f_marginLeft = Some(x.clone()); order.push(4); }
                Some(5) => { r.f_marginRight = Some(x.clone()); order.push(5); }
                Some(6) => { r.f_boxSizing = Some(x.clone()); order.push(6); }
                Some(7) => { r.f_justifyContent = Some(x.clone()); order.push(7); }
                Some(8) => { r.f_marginTop = Some(x.clone()); order.push(8); }
                Some(9) => { r.f_width = Some(x.clone()); order.push(9); }
                Some(10) => { r.f_padding = Some(x.clone()); order.push(10); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((11 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record ColorBaseColorBase_StartAdornment (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ColorBaseColorBase_StartAdornment {
    pub f_startAdornment: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_ColorBaseColorBase_StartAdornment {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ColorBaseColorBase_StartAdornment { f_startAdornment: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ColorBaseColorBase_StartAdornment {
    pub const KEYS: [&'static str; 1] = ["startAdornment"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_startAdornment.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(1 + self.extra.len() - 1) as u16]);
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
            if c < 1 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 1) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_startAdornment = Some(x.clone()); }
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
                Some(0) => { r.f_startAdornment = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record ColorStaticBaseColorStaticBase_ScopesTypeData (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_ColorStaticBaseColorStaticBase_ScopesTypeData {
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
impl Default for R_ColorStaticBaseColorStaticBase_ScopesTypeData {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_ColorStaticBaseColorStaticBase_ScopesTypeData { f_scopes: None, f_type: None, f_data: None, f_storeKeys: None, f_schema: None, f_required: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_ColorStaticBaseColorStaticBase_ScopesTypeData {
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
/// the library's own record CompactColorCompact_Triangle (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_CompactColorCompact_Triangle {
    pub f_triangle: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 1), an extra key by 1 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_CompactColorCompact_Triangle {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_CompactColorCompact_Triangle { f_triangle: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_CompactColorCompact_Triangle {
    pub const KEYS: [&'static str; 1] = ["triangle"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_triangle.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(1 + self.extra.len() - 1) as u16]);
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
            if c < 1 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 1) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_triangle = Some(x.clone()); }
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
                Some(0) => { r.f_triangle = Some(x.clone()); order.push(0); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((1 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record SliderColorSlider_BackgroundBoxShadowWidth (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_SliderColorSlider_BackgroundBoxShadowWidth {
    pub f_background: Option<V>,
    pub f_boxShadow: Option<V>,
    pub f_width: Option<V>,
    pub f_padding: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_SliderColorSlider_BackgroundBoxShadowWidth {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_SliderColorSlider_BackgroundBoxShadowWidth { f_background: None, f_boxShadow: None, f_width: None, f_padding: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_SliderColorSlider_BackgroundBoxShadowWidth {
    pub const KEYS: [&'static str; 4] = ["background", "boxShadow", "width", "padding"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_background.as_ref().map(|x| (*x).clone()),
            1 => self.f_boxShadow.as_ref().map(|x| (*x).clone()),
            2 => self.f_width.as_ref().map(|x| (*x).clone()),
            3 => self.f_padding.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(4 + self.extra.len() - 1) as u16]);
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
            if c < 4 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 4) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_background = Some(x.clone()); }
                    1 => { r.f_boxShadow = Some(x.clone()); }
                    2 => { r.f_width = Some(x.clone()); }
                    3 => { r.f_padding = Some(x.clone()); }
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
                Some(0) => { r.f_background = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_boxShadow = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_width = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_padding = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record TwitterColorTwitter_PaletteValue (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_TwitterColorTwitter_PaletteValue {
    pub f_palette: Option<V>,
    pub f_value: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_TwitterColorTwitter_PaletteValue {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_TwitterColorTwitter_PaletteValue { f_palette: None, f_value: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_TwitterColorTwitter_PaletteValue {
    pub const KEYS: [&'static str; 2] = ["palette", "value"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_palette.as_ref().map(|x| (*x).clone()),
            1 => self.f_value.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(2 + self.extra.len() - 1) as u16]);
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
            if c < 2 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 2) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_palette = Some(x.clone()); }
                    1 => { r.f_value = Some(x.clone()); }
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
                Some(0) => { r.f_palette = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_value = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record TwitterColorTwitterStatic_PaletteValue (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_TwitterColorTwitterStatic_PaletteValue {
    pub f_palette: Option<V>,
    pub f_value: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 2), an extra key by 2 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_TwitterColorTwitterStatic_PaletteValue {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_TwitterColorTwitterStatic_PaletteValue { f_palette: None, f_value: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_TwitterColorTwitterStatic_PaletteValue {
    pub const KEYS: [&'static str; 2] = ["palette", "value"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_palette.as_ref().map(|x| (*x).clone()),
            1 => self.f_value.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(2 + self.extra.len() - 1) as u16]);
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
            if c < 2 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 2) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_palette = Some(x.clone()); }
                    1 => { r.f_value = Some(x.clone()); }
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
                Some(0) => { r.f_palette = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_value = Some(x.clone()); order.push(1); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((2 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}
/// the library's own record styleWrapperstyleWrapper_BoxShadowWidthBackground (typed regions): declared keys as fields, the rest in extra
#[derive(Clone)]
#[repr(C)]
pub struct R_styleWrapperstyleWrapper_BoxShadowWidthBackground {
    pub f_boxShadow: Option<V>,
    pub f_width: Option<V>,
    pub f_background: Option<V>,
    pub f_padding: Option<V>,
    pub extra: Vec<(std::rc::Rc<str>, V)>,
    /// the keys in the order they were set: a declared key by its place (below 4), an extra key by 4 + its place
    pub order: std::rc::Rc<[u16]>,
    /// the plain object this record answers as, made the first time something general asks for it (a record is never
    /// changed after it is made and its identity is never seen, so one object serves every asker)
    pub view: std::cell::OnceCell<V>,
}
impl Default for R_styleWrapperstyleWrapper_BoxShadowWidthBackground {
    // (the empty key order is one shared list: a record made empty allocates nothing for it)
    fn default() -> Self { R_styleWrapperstyleWrapper_BoxShadowWidthBackground { f_boxShadow: None, f_width: None, f_background: None, f_padding: None, extra: Vec::new(), order: crate::rt::order_empty(), view: Default::default() } }
}
impl R_styleWrapperstyleWrapper_BoxShadowWidthBackground {
    pub const KEYS: [&'static str; 4] = ["boxShadow", "width", "background", "padding"];
    /// a fresh view of this record holds its parts once more than the record does, and nothing else holds them through
    /// it: false when a field holds another record, whose own view (kept in that record) the caller may still reach
    pub const LENDS: bool = true;
    fn field_v(&self, i: usize) -> Option<V> {
        match i {
            0 => self.f_boxShadow.as_ref().map(|x| (*x).clone()),
            1 => self.f_width.as_ref().map(|x| (*x).clone()),
            2 => self.f_background.as_ref().map(|x| (*x).clone()),
            3 => self.f_padding.as_ref().map(|x| (*x).clone()),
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
        self.order = crate::rt::order_add(&self.order, &[(4 + self.extra.len() - 1) as u16]);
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
            if c < 4 { if let Some(v) = self.field_v(c) { kv.push((crate::rt::lit_key(Self::KEYS[c]), v)); } }
            else if let Some((k, v)) = self.extra.get(c - 4) { kv.push((k.clone(), v.clone())); }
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
                    0 => { r.f_boxShadow = Some(x.clone()); }
                    1 => { r.f_width = Some(x.clone()); }
                    2 => { r.f_background = Some(x.clone()); }
                    3 => { r.f_padding = Some(x.clone()); }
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
                Some(0) => { r.f_boxShadow = Some(x.clone()); order.push(0); }
                Some(1) => { r.f_width = Some(x.clone()); order.push(1); }
                Some(2) => { r.f_background = Some(x.clone()); order.push(2); }
                Some(3) => { r.f_padding = Some(x.clone()); order.push(3); }
                _ => { r.extra.push((k.clone(), x.clone())); order.push((4 + r.extra.len() - 1) as u16); }
            }
        }
        r.order = crate::rt::order_shared(order);
        let _ = r.view.set(v.clone());
        if r.extra.is_empty() { if let Some(kr) = o.keys.rc() { LAST.with(|l| l.borrow_mut()[slot(kr)] = Some((kr.clone(), o.keys.iter().map(|k| Self::KEYS.iter().position(|y| *y == &**k).unwrap_or(0) as u16).collect(), r.order.clone()))); } }
        { let r = std::rc::Rc::new(r); crate::rt::view_back_put(v, r.clone()); Some(r) }
    }
}

/// typed entry of Alpha_ColorAlpha (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Alpha_ColorAlpha(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Alpha_ColorAlpha(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", declared_value(crate::rt::with_typed(proc_value(p_Alpha_WrappedAlphaPicker, vec![], "WrappedAlphaPicker"), 2322239162, t_Alpha_WrappedAlphaPicker as usize), p_Alpha_WrappedAlphaPicker as ProcFn))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorAlpha (packages/material-color/src/Alpha/Alpha.tsx)
/// @origin @ui-schema/material-color@0.0.0/Alpha/Alpha.tsx:16#ColorAlpha
pub fn p_Alpha_ColorAlpha(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Alpha_ColorAlpha(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", declared_value(crate::rt::with_typed(proc_value(p_Alpha_WrappedAlphaPicker, vec![], "WrappedAlphaPicker"), 2322239162, t_Alpha_WrappedAlphaPicker as usize), p_Alpha_WrappedAlphaPicker as ProcFn))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorBase_ColorBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorBase_ColorBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorBase_ColorBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_t_42 = crate::rt::Lv::undef();
    let mut v_called_44 = crate::rt::Lv::undef();
    let mut v_prop_45 = crate::rt::Lv::undef();
    let mut v_prop_46 = crate::rt::Lv::undef();
    let mut v_port_47 = crate::rt::Lv::undef();
    let mut v_t_49 = crate::rt::Lv::undef();
    let mut v_t_51 = crate::rt::Lv::undef();
    let mut t_t_38: Option<std::rc::Rc<R_ColorBaseColorBase_StartAdornment>> = None;
    let mut g_t_38 = crate::rt::Lv::undef();
    let mut t_InputProps: Option<std::rc::Rc<R_ColorBaseColorBase_StartAdornment>> = None;
    let mut g_InputProps = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(&v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(&v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(&v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(&v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(&v_arg_0, "required")?));
    let mut v_PickerContainer = crate::rt::Lv::of((member_lit(&v_arg_0, "PickerContainer")?));
    let mut v_ColorPicker = crate::rt::Lv::of((member_lit(&v_arg_0, "ColorPicker")?));
    let mut v_part_9 = crate::rt::Lv::of(member_lit(&v_arg_0, "styles")?);
    if matches!(*v_part_9, V::Undef) {
        crate::rt::put_v(&mut *v_part_9, obj(vec![]));
    }
    let mut v_customStyles = crate::rt::Lv::of(v_part_9.clone());
    let mut v_part_10 = crate::rt::Lv::of(member_lit(&v_arg_0, "refocus")?);
    if matches!(*v_part_10, V::Undef) {
        crate::rt::put_v(&mut *v_part_10, V::Bool(true));
    }
    let mut v_refocus = crate::rt::Lv::of(v_part_10.clone());
    let mut v_part_11 = crate::rt::Lv::of(member_lit(&v_arg_0, "forceIcon")?);
    if matches!(*v_part_11, V::Undef) {
        crate::rt::put_v(&mut *v_part_11, V::Bool(false));
    }
    let mut v_forceIcon = crate::rt::Lv::of(v_part_11.clone());
    let mut v_part_12 = crate::rt::Lv::of(member_lit(&v_arg_0, "pickerProps")?);
    if matches!(*v_part_12, V::Undef) {
        crate::rt::put_v(&mut *v_part_12, obj(vec![]));
    }
    let mut v_pickerProps = crate::rt::Lv::of(v_part_12.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("storeKeys"), crate::lit!("schema"), crate::lit!("value"), crate::lit!("onChange"), crate::lit!("required"), crate::lit!("PickerContainer"), crate::lit!("ColorPicker"), crate::lit!("styles"), crate::lit!("refocus"), crate::lit!("forceIcon"), crate::lit!("pickerProps")])], "")?));
    let mut v_inputRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_port_16 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
    let mut v_done_17 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_18 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_17)) {
        crate::rt::put_v(&mut *v_port_19, adapters::loop_port("next", &[v_port_16.clone()], "")?);
        if truthy(&member_lit(&*v_port_19, "done")?) {
            crate::rt::put_v(&mut *v_done_17, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_18, member_lit(&*v_port_19, "value")?);
        }
    }
    let mut v_hasFocus = crate::rt::Lv::of(v_part_18.clone());
    let mut v_part_20 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_17)) {
        crate::rt::put_v(&mut *v_port_21, adapters::loop_port("next", &[v_port_16.clone()], "")?);
        if truthy(&member_lit(&*v_port_21, "done")?) {
            crate::rt::put_v(&mut *v_done_17, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_20, member_lit(&*v_port_21, "value")?);
        }
    }
    let mut v_setHasFocus = crate::rt::Lv::of(v_part_20.clone());
    if truthy(&not(&*v_done_17)) {
        crate::rt::put_v(&mut *v_port_22, adapters::port("js.iteratorClose", &[v_port_16.clone()], "")?);
    }
    let mut v_port_24 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[crate::lit!("")]) /* state.cell */)?)], "")?);
    let mut v_done_25 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_26 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_25)) {
        crate::rt::put_v(&mut *v_port_27, adapters::loop_port("next", &[v_port_24.clone()], "")?);
        if truthy(&member_lit(&*v_port_27, "done")?) {
            crate::rt::put_v(&mut *v_done_25, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_26, member_lit(&*v_port_27, "value")?);
        }
    }
    let mut v_inputType = crate::rt::Lv::of(v_part_26.clone());
    let mut v_part_28 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_25)) {
        crate::rt::put_v(&mut *v_port_29, adapters::loop_port("next", &[v_port_24.clone()], "")?);
        if truthy(&member_lit(&*v_port_29, "done")?) {
            crate::rt::put_v(&mut *v_done_25, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_28, member_lit(&*v_port_29, "value")?);
        }
    }
    let mut v_setInputType = crate::rt::Lv::of(v_part_28.clone());
    if truthy(&not(&*v_done_25)) {
        crate::rt::put_v(&mut *v_port_30, adapters::port("js.iteratorClose", &[v_port_24.clone()], "")?);
    }
    let mut v_stringValue = crate::rt::Lv::of((if (type_is(&*v_value, "string")) { v_value.clone() } else { V::Undef }));
    let mut v_t_31 = crate::rt::Lv::of((if (truthy(&*v_hasFocus)) { v_hasFocus.clone() } else { v_value.clone() }));
    let mut v_t_33 = crate::rt::Lv::of((if (truthy(&*v_t_31)) { v_t_31.clone() } else { v_forceIcon.clone() }));
    if !(truthy(&*v_t_33)) {
        crate::rt::put_v(&mut *v_t_33, (method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("iconOn")])], false, false, "schema.getIn")?));
    }
    if (truthy(&*v_t_33)) {
        crate::rt::put_v(&mut *v_port_34, adapters::port("@mui/material/InputAdornment.value.InputAdornment", &[], "")?);
        crate::rt::put_v(&mut *v_port_36, adapters::element((adapters::port("@mui/icons-material/Palette.value.Palette", &[], "")?), &[("style", obj_lit(vec![("fill", v_stringValue.clone())]))], &[], "")?);
        t_t_38 = Some({ let s0 = (adapters::element(v_port_34.clone(), &[("position", crate::lit!("start")), ("style", obj_lit(vec![("cursor", crate::lit!("pointer"))]))], &[v_port_36.clone()], "")?); let mut r: R_ColorBaseColorBase_StartAdornment = R_ColorBaseColorBase_StartAdornment { f_startAdornment: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    } else {
        t_t_38 = Some({ let mut r: R_ColorBaseColorBase_StartAdornment = R_ColorBaseColorBase_StartAdornment { f_startAdornment: None, ..Default::default() }; std::rc::Rc::new(r) });
    }
    t_InputProps = t_t_38.clone(); *g_InputProps = g_t_38.clone();
    let mut v_styles = crate::rt::Lv::of(v_customStyles.clone());
    let mut v_format = crate::rt::Lv::of((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?));
    let mut v_PickerWrapper = crate::rt::Lv::of((if (truthy(&*v_PickerContainer)) { v_PickerContainer.clone() } else { declared_value(crate::rt::with_typed(proc_value(p_ColorBase_PickerPosition, vec![], "PickerPosition"), 2209869151, t_ColorBase_PickerPosition as usize), p_ColorBase_PickerPosition as ProcFn) }));
    let mut v_port_40 = crate::rt::Lv::of(adapters::group(&[]) /* node.group */?);
    if (truthy(&*v_hasFocus)) {
        crate::rt::put_v(&mut *v_t_42, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorCloser, vec![], "ColorCloser"), 2209869151, t_ColorBase_ColorCloser as usize), p_ColorBase_ColorCloser as ProcFn), &[("setHasFocus", v_setHasFocus.clone())], &[], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_42, V::Null);
    }
    let mut v_port_43 = crate::rt::Lv::of(adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_list(&[obj_lit(vec![("schema", v_schema.clone()), ("value", v_stringValue.clone()), ("onChange", v_onChange.clone()), ("storeKeys", v_storeKeys.clone()), ("inputRef", v_inputRef.clone()), ("required", v_required.clone()), ("onClick", proc_value(p_ColorBase_ColorBase_lambda_7, vec![v_setHasFocus.clone()], "")), ("InputProps", (match &t_InputProps { Some(r) => r.to_v(), None => g_InputProps.clone() }))]), v_props.clone()])?], "")?);
    if (truthy(&*v_hasFocus)) {
        crate::rt::put_v(&mut *v_called_44, method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("alpha")])], false, false, "schema.getIn")?);
        crate::rt::put_v(&mut *v_prop_45, proc_value(p_ColorBase_ColorBase_lambda_8, vec![v_setInputType.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_format.clone()], ""));
        crate::rt::put_v(&mut *v_prop_46, proc_value(p_ColorBase_ColorBase_lambda_9, vec![v_inputType.clone(), v_setInputType.clone(), v_refocus.clone(), v_inputRef.clone()], ""));
        crate::rt::put_v(&mut *v_port_47, adapters::port("framework.element", &[v_ColorPicker.clone(), merge_list(&[obj_lit(vec![("color", (if (truthy(&*v_stringValue)) { v_stringValue.clone() } else { crate::lit!("") })), ("disableAlpha", { let t = { let t = V::Bool(!strict_eq(&*v_called_44, &V::Bool(true))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_format, &crate::lit!("hex"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_format, &crate::lit!("rgb"))) } }), ("onChange", v_prop_45.clone()), ("onChangeComplete", v_prop_46.clone()), ("styles", v_styles.clone())]), v_pickerProps.clone()])?], "")?);
        crate::rt::put_v(&mut *v_t_49, (adapters::element(v_PickerWrapper.clone(), &[("setFocus", v_setHasFocus.clone()), ("hasFocus", v_hasFocus.clone())], &[v_port_47.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_49, V::Null);
    }
    if (truthy(&*v_hasFocus)) {
        crate::rt::put_v(&mut *v_t_51, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorCloser, vec![], "ColorCloser"), 2209869151, t_ColorBase_ColorCloser as usize), p_ColorBase_ColorCloser as ProcFn), &[("setHasFocus", v_setHasFocus.clone())], &[], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_51, V::Null);
    }
    return Ok((adapters::port("framework.element", &[v_port_40.clone(), V::Null, v_t_42.clone(), v_port_43.clone(), v_t_49.clone(), v_t_51.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorBase (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:52#ColorBase
pub fn p_ColorBase_ColorBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ColorBase_ColorBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_19 = crate::rt::Lv::undef();
    let mut v_port_21 = crate::rt::Lv::undef();
    let mut v_port_22 = crate::rt::Lv::undef();
    let mut v_port_27 = crate::rt::Lv::undef();
    let mut v_port_29 = crate::rt::Lv::undef();
    let mut v_port_30 = crate::rt::Lv::undef();
    let mut v_port_34 = crate::rt::Lv::undef();
    let mut v_port_36 = crate::rt::Lv::undef();
    let mut v_t_38 = crate::rt::Lv::undef();
    let mut v_t_42 = crate::rt::Lv::undef();
    let mut v_called_44 = crate::rt::Lv::undef();
    let mut v_prop_45 = crate::rt::Lv::undef();
    let mut v_prop_46 = crate::rt::Lv::undef();
    let mut v_port_47 = crate::rt::Lv::undef();
    let mut v_t_49 = crate::rt::Lv::undef();
    let mut v_t_51 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_PickerContainer = crate::rt::Lv::of((member_lit(v_arg_0, "PickerContainer")?));
    let mut v_ColorPicker = crate::rt::Lv::of((member_lit(v_arg_0, "ColorPicker")?));
    let mut v_part_9 = crate::rt::Lv::of(member_lit(v_arg_0, "styles")?);
    if matches!(*v_part_9, V::Undef) {
        crate::rt::put_v(&mut *v_part_9, obj(vec![]));
    }
    let mut v_customStyles = crate::rt::Lv::of(v_part_9.clone());
    let mut v_part_10 = crate::rt::Lv::of(member_lit(v_arg_0, "refocus")?);
    if matches!(*v_part_10, V::Undef) {
        crate::rt::put_v(&mut *v_part_10, V::Bool(true));
    }
    let mut v_refocus = crate::rt::Lv::of(v_part_10.clone());
    let mut v_part_11 = crate::rt::Lv::of(member_lit(v_arg_0, "forceIcon")?);
    if matches!(*v_part_11, V::Undef) {
        crate::rt::put_v(&mut *v_part_11, V::Bool(false));
    }
    let mut v_forceIcon = crate::rt::Lv::of(v_part_11.clone());
    let mut v_part_12 = crate::rt::Lv::of(member_lit(v_arg_0, "pickerProps")?);
    if matches!(*v_part_12, V::Undef) {
        crate::rt::put_v(&mut *v_part_12, obj(vec![]));
    }
    let mut v_pickerProps = crate::rt::Lv::of(v_part_12.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("storeKeys"), crate::lit!("schema"), crate::lit!("value"), crate::lit!("onChange"), crate::lit!("required"), crate::lit!("PickerContainer"), crate::lit!("ColorPicker"), crate::lit!("styles"), crate::lit!("refocus"), crate::lit!("forceIcon"), crate::lit!("pickerProps")])], "")?));
    let mut v_inputRef = crate::rt::Lv::of((adapters::ref_cell(&[V::Null]) /* state.ref */?));
    let mut v_port_16 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[V::Bool(false)]) /* state.cell */)?)], "")?);
    let mut v_done_17 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_18 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_17)) {
        crate::rt::put_v(&mut *v_port_19, adapters::loop_port("next", &[v_port_16.clone()], "")?);
        if truthy(&member_lit(&*v_port_19, "done")?) {
            crate::rt::put_v(&mut *v_done_17, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_18, member_lit(&*v_port_19, "value")?);
        }
    }
    let mut v_hasFocus = crate::rt::Lv::of(v_part_18.clone());
    let mut v_part_20 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_17)) {
        crate::rt::put_v(&mut *v_port_21, adapters::loop_port("next", &[v_port_16.clone()], "")?);
        if truthy(&member_lit(&*v_port_21, "done")?) {
            crate::rt::put_v(&mut *v_done_17, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_20, member_lit(&*v_port_21, "value")?);
        }
    }
    let mut v_setHasFocus = crate::rt::Lv::of(v_part_20.clone());
    if truthy(&not(&*v_done_17)) {
        crate::rt::put_v(&mut *v_port_22, adapters::port("js.iteratorClose", &[v_port_16.clone()], "")?);
    }
    let mut v_port_24 = crate::rt::Lv::of(adapters::loop_port("iterator", &[(or_not_iterable(adapters::state_cell(&[crate::lit!("")]) /* state.cell */)?)], "")?);
    let mut v_done_25 = crate::rt::Lv::of(V::Bool(false));
    let mut v_part_26 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_25)) {
        crate::rt::put_v(&mut *v_port_27, adapters::loop_port("next", &[v_port_24.clone()], "")?);
        if truthy(&member_lit(&*v_port_27, "done")?) {
            crate::rt::put_v(&mut *v_done_25, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_26, member_lit(&*v_port_27, "value")?);
        }
    }
    let mut v_inputType = crate::rt::Lv::of(v_part_26.clone());
    let mut v_part_28 = crate::rt::Lv::undef();
    if truthy(&not(&*v_done_25)) {
        crate::rt::put_v(&mut *v_port_29, adapters::loop_port("next", &[v_port_24.clone()], "")?);
        if truthy(&member_lit(&*v_port_29, "done")?) {
            crate::rt::put_v(&mut *v_done_25, V::Bool(true));
        } else {
            crate::rt::put_v(&mut *v_part_28, member_lit(&*v_port_29, "value")?);
        }
    }
    let mut v_setInputType = crate::rt::Lv::of(v_part_28.clone());
    if truthy(&not(&*v_done_25)) {
        crate::rt::put_v(&mut *v_port_30, adapters::port("js.iteratorClose", &[v_port_24.clone()], "")?);
    }
    let mut v_stringValue = crate::rt::Lv::of((if (type_is(&*v_value, "string")) { v_value.clone() } else { V::Undef }));
    let mut v_t_31 = crate::rt::Lv::of((if (truthy(&*v_hasFocus)) { v_hasFocus.clone() } else { v_value.clone() }));
    let mut v_t_33 = crate::rt::Lv::of((if (truthy(&*v_t_31)) { v_t_31.clone() } else { v_forceIcon.clone() }));
    if !(truthy(&*v_t_33)) {
        crate::rt::put_v(&mut *v_t_33, (method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("iconOn")])], false, false, "schema.getIn")?));
    }
    if (truthy(&*v_t_33)) {
        crate::rt::put_v(&mut *v_port_34, adapters::port("@mui/material/InputAdornment.value.InputAdornment", &[], "")?);
        crate::rt::put_v(&mut *v_port_36, adapters::element((adapters::port("@mui/icons-material/Palette.value.Palette", &[], "")?), &[("style", obj_lit(vec![("fill", v_stringValue.clone())]))], &[], "")?);
        crate::rt::put_v(&mut *v_t_38, obj_lit(vec![("startAdornment", (adapters::element(v_port_34.clone(), &[("position", crate::lit!("start")), ("style", obj_lit(vec![("cursor", crate::lit!("pointer"))]))], &[v_port_36.clone()], "")?))]));
    } else {
        crate::rt::put_v(&mut *v_t_38, obj(vec![]));
    }
    let mut v_InputProps = crate::rt::Lv::of(v_t_38.clone());
    let mut v_styles = crate::rt::Lv::of(v_customStyles.clone());
    let mut v_format = crate::rt::Lv::of((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?));
    let mut v_PickerWrapper = crate::rt::Lv::of((if (truthy(&*v_PickerContainer)) { v_PickerContainer.clone() } else { declared_value(crate::rt::with_typed(proc_value(p_ColorBase_PickerPosition, vec![], "PickerPosition"), 2209869151, t_ColorBase_PickerPosition as usize), p_ColorBase_PickerPosition as ProcFn) }));
    let mut v_port_40 = crate::rt::Lv::of(adapters::group(&[]) /* node.group */?);
    if (truthy(&*v_hasFocus)) {
        crate::rt::put_v(&mut *v_t_42, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorCloser, vec![], "ColorCloser"), 2209869151, t_ColorBase_ColorCloser as usize), p_ColorBase_ColorCloser as ProcFn), &[("setHasFocus", v_setHasFocus.clone())], &[], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_42, V::Null);
    }
    let mut v_port_43 = crate::rt::Lv::of(adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_list(&[obj_lit(vec![("schema", v_schema.clone()), ("value", v_stringValue.clone()), ("onChange", v_onChange.clone()), ("storeKeys", v_storeKeys.clone()), ("inputRef", v_inputRef.clone()), ("required", v_required.clone()), ("onClick", proc_value(p_ColorBase_ColorBase_lambda_7, vec![v_setHasFocus.clone()], "")), ("InputProps", v_InputProps.clone())]), v_props.clone()])?], "")?);
    if (truthy(&*v_hasFocus)) {
        crate::rt::put_v(&mut *v_called_44, method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("alpha")])], false, false, "schema.getIn")?);
        crate::rt::put_v(&mut *v_prop_45, proc_value(p_ColorBase_ColorBase_lambda_8, vec![v_setInputType.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_format.clone()], ""));
        crate::rt::put_v(&mut *v_prop_46, proc_value(p_ColorBase_ColorBase_lambda_9, vec![v_inputType.clone(), v_setInputType.clone(), v_refocus.clone(), v_inputRef.clone()], ""));
        crate::rt::put_v(&mut *v_port_47, adapters::port("framework.element", &[v_ColorPicker.clone(), merge_list(&[obj_lit(vec![("color", (if (truthy(&*v_stringValue)) { v_stringValue.clone() } else { crate::lit!("") })), ("disableAlpha", { let t = { let t = V::Bool(!strict_eq(&*v_called_44, &V::Bool(true))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_format, &crate::lit!("hex"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_format, &crate::lit!("rgb"))) } }), ("onChange", v_prop_45.clone()), ("onChangeComplete", v_prop_46.clone()), ("styles", v_styles.clone())]), v_pickerProps.clone()])?], "")?);
        crate::rt::put_v(&mut *v_t_49, (adapters::element(v_PickerWrapper.clone(), &[("setFocus", v_setHasFocus.clone()), ("hasFocus", v_hasFocus.clone())], &[v_port_47.clone()], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_49, V::Null);
    }
    if (truthy(&*v_hasFocus)) {
        crate::rt::put_v(&mut *v_t_51, (adapters::element(declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorCloser, vec![], "ColorCloser"), 2209869151, t_ColorBase_ColorCloser as usize), p_ColorBase_ColorCloser as ProcFn), &[("setHasFocus", v_setHasFocus.clone())], &[], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_51, V::Null);
    }
    return Ok((adapters::port("framework.element", &[v_port_40.clone(), V::Null, v_t_42.clone(), v_port_43.clone(), v_t_49.clone(), v_t_51.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorDialogBase_ColorDialogBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorDialogBase_ColorDialogBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorDialogBase_ColorDialogBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("ColorPicker"), &V::Null)?);
    let mut v_ColorPicker = crate::rt::Lv::of((member_lit(v_arg_0, "ColorPicker")?));
    let mut v_PickerContainer = crate::rt::Lv::of((member_lit(v_arg_0, "PickerContainer")?));
    let mut v_CustomDialog = crate::rt::Lv::of((member_lit(v_arg_0, "CustomDialog")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("ColorPicker"), crate::lit!("PickerContainer"), crate::lit!("CustomDialog")])], "")?));
    let mut v_t_6 = crate::rt::Lv::of((if (truthy(&*v_PickerContainer)) { v_PickerContainer.clone() } else { v_CustomDialog.clone() }));
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("PickerContainer", (if (truthy(&*v_t_6)) { v_t_6.clone() } else { declared_value(crate::rt::with_typed(proc_value(p_ColorDialogBase_ColorDialogDialog, vec![], "ColorDialogDialog"), 2209869151, t_ColorDialogBase_ColorDialogDialog as usize), p_ColorDialogBase_ColorDialogDialog as ProcFn) })), ("ColorPicker", v_ColorPicker.clone()), ("refocus", V::Bool(false))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorDialogBase (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:25#ColorDialogBase
pub fn p_ColorDialogBase_ColorDialogBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ColorDialogBase_ColorDialogBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("ColorPicker"), &V::Null)?);
    let mut v_ColorPicker = crate::rt::Lv::of((member_lit(v_arg_0, "ColorPicker")?));
    let mut v_PickerContainer = crate::rt::Lv::of((member_lit(v_arg_0, "PickerContainer")?));
    let mut v_CustomDialog = crate::rt::Lv::of((member_lit(v_arg_0, "CustomDialog")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("ColorPicker"), crate::lit!("PickerContainer"), crate::lit!("CustomDialog")])], "")?));
    let mut v_t_6 = crate::rt::Lv::of((if (truthy(&*v_PickerContainer)) { v_PickerContainer.clone() } else { v_CustomDialog.clone() }));
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("PickerContainer", (if (truthy(&*v_t_6)) { v_t_6.clone() } else { declared_value(crate::rt::with_typed(proc_value(p_ColorDialogBase_ColorDialogDialog, vec![], "ColorDialogDialog"), 2209869151, t_ColorDialogBase_ColorDialogDialog as usize), p_ColorDialogBase_ColorDialogDialog as ProcFn) })), ("ColorPicker", v_ColorPicker.clone()), ("refocus", V::Bool(false))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorStaticBase_ColorStaticBase (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorStaticBase_ColorStaticBase(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorStaticBase_ColorStaticBase(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_ColorPicker = crate::rt::Lv::of((member_lit(v_arg_0, "ColorPicker")?));
    let mut v_part_7 = crate::rt::Lv::of(member_lit(v_arg_0, "styles")?);
    if matches!(*v_part_7, V::Undef) {
        crate::rt::put_v(&mut *v_part_7, obj(vec![]));
    }
    let mut v_customStyles = crate::rt::Lv::of(v_part_7.clone());
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_part_9 = crate::rt::Lv::of(member_lit(v_arg_0, "pickerProps")?);
    if matches!(*v_part_9, V::Undef) {
        crate::rt::put_v(&mut *v_part_9, obj(vec![]));
    }
    let mut v_pickerProps = crate::rt::Lv::of(v_part_9.clone());
    let mut v_styles = crate::rt::Lv::of(v_customStyles.clone());
    let mut v_format = crate::rt::Lv::of((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?));
    let mut v_called_11 = crate::rt::Lv::of(method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("alpha")])], false, false, "schema.getIn")?);
    let mut v_prop_12 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase_lambda_10, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_format.clone()], ""), 2322239162, t_ColorStaticBase_ColorStaticBase_lambda_10 as usize));
    return Ok((adapters::port("framework.element", &[v_ColorPicker.clone(), merge_list(&[obj_lit(vec![("color", (if (type_is(&*v_value, "string")) { v_value.clone() } else { crate::lit!("") })), ("disableAlpha", { let t = { let t = V::Bool(!strict_eq(&*v_called_11, &V::Bool(true))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_format, &crate::lit!("hex"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_format, &crate::lit!("rgb"))) } }), ("onChange", v_prop_12.clone()), ("styles", v_styles.clone())]), v_pickerProps.clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorStaticBase (packages/material-color/src/Base/ColorStaticBase/ColorStaticBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorStaticBase/ColorStaticBase.tsx:12#ColorStaticBase
pub fn p_ColorStaticBase_ColorStaticBase(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ColorStaticBase_ColorStaticBase(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?);
    let mut v_storeKeys = crate::rt::Lv::of((member_lit(v_arg_0, "storeKeys")?));
    let mut v_schema = crate::rt::Lv::of((member_lit(v_arg_0, "schema")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    let mut v_onChange = crate::rt::Lv::of((member_lit(v_arg_0, "onChange")?));
    let mut v_ColorPicker = crate::rt::Lv::of((member_lit(v_arg_0, "ColorPicker")?));
    let mut v_part_7 = crate::rt::Lv::of(member_lit(v_arg_0, "styles")?);
    if matches!(*v_part_7, V::Undef) {
        crate::rt::put_v(&mut *v_part_7, obj(vec![]));
    }
    let mut v_customStyles = crate::rt::Lv::of(v_part_7.clone());
    let mut v_required = crate::rt::Lv::of((member_lit(v_arg_0, "required")?));
    let mut v_part_9 = crate::rt::Lv::of(member_lit(v_arg_0, "pickerProps")?);
    if matches!(*v_part_9, V::Undef) {
        crate::rt::put_v(&mut *v_part_9, obj(vec![]));
    }
    let mut v_pickerProps = crate::rt::Lv::of(v_part_9.clone());
    let mut v_styles = crate::rt::Lv::of(v_customStyles.clone());
    let mut v_format = crate::rt::Lv::of((method_call(&*v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?));
    let mut v_called_11 = crate::rt::Lv::of(method_call(&*v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("alpha")])], false, false, "schema.getIn")?);
    let mut v_prop_12 = crate::rt::Lv::of(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase_lambda_10, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_format.clone()], ""), 2322239162, t_ColorStaticBase_ColorStaticBase_lambda_10 as usize));
    return Ok((adapters::port("framework.element", &[v_ColorPicker.clone(), merge_list(&[obj_lit(vec![("color", (if (type_is(&*v_value, "string")) { v_value.clone() } else { crate::lit!("") })), ("disableAlpha", { let t = { let t = V::Bool(!strict_eq(&*v_called_11, &V::Bool(true))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_format, &crate::lit!("hex"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_format, &crate::lit!("rgb"))) } }), ("onChange", v_prop_12.clone()), ("styles", v_styles.clone())]), v_pickerProps.clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// restrictColors (packages/material-color/src/Base/restrictColors/restrictColors.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/restrictColors/restrictColors.ts:4#restrictColors
pub fn p_restrictColors_restrictColors(bound: &[V], args: &[V]) -> R {
    let v_pickerProps = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_nestedArray = args.get(2).unwrap_or(&V::Undef);
    let mut v_key_2 = crate::rt::Lv::undef();
    let mut v_port_4 = crate::rt::Lv::undef();
    let mut v_key_5 = crate::rt::Lv::undef();
    let mut v_key_7 = crate::rt::Lv::undef();
    let mut v_port_9 = crate::rt::Lv::undef();
    let mut v_key_10 = crate::rt::Lv::undef();
    if (truthy(&(adapters::im_get_slot(&(*v_schema), crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?))) {
        crate::rt::put_v(&mut *v_key_2, crate::lit!("colors"));
        crate::rt::put_v(&mut *v_port_4, adapters::lib_method("immutable.toArray", &[(adapters::im_get_slot(&(*v_schema), crate::slot!("enum"), &crate::lit!("enum"), "schema.get")?)], "")?);
        let _ = put(v_pickerProps, &*v_key_2, v_port_4.clone()).map(|_| V::Null)?;
        if (truthy(v_nestedArray)) {
            crate::rt::put_v(&mut *v_key_5, crate::lit!("colors"));
            let _ = put(v_pickerProps, &*v_key_5, arr(vec![member_lit(v_pickerProps, "colors")?])).map(|_| V::Null)?;
        }
    } else {
        if (truthy(&(adapters::lib_method("immutable.getIn", &[(*v_schema).clone(), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "schema.getIn")?))) {
            crate::rt::put_v(&mut *v_key_7, crate::lit!("colors"));
            crate::rt::put_v(&mut *v_port_9, adapters::lib_method("immutable.toArray", &[(adapters::lib_method("immutable.getIn", &[(*v_schema).clone(), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "schema.getIn")?)], "")?);
            let _ = put(v_pickerProps, &*v_key_7, v_port_9.clone()).map(|_| V::Null)?;
            if (truthy(v_nestedArray)) {
                crate::rt::put_v(&mut *v_key_10, crate::lit!("colors"));
                let _ = put(v_pickerProps, &*v_key_10, arr(vec![member_lit(v_pickerProps, "colors")?])).map(|_| V::Null)?;
            }
        }
    }
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// converters (made once)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:13#converters (made once)
pub fn p_transformers_converters_value(bound: &[V], args: &[V]) -> R {
    thread_local! { static ONCE: std::cell::RefCell<Option<V>> = const { std::cell::RefCell::new(None) }; }
    if let Some(v) = ONCE.with(|c| c.borrow().clone()) { return Ok(v); }
    let r = p_transformers_converters_value_made(bound, args)?;
    ONCE.with(|c| *c.borrow_mut() = Some(r.clone()));
    Ok(r)
}
fn p_transformers_converters_value_made(bound: &[V], args: &[V]) -> R {
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("transformers_converters_value"))?) {
        return Ok(property(&v_app, &crate::lit!("transformers_converters_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("transformers_converters_value"), obj_lit(vec![("rgba", crate::rt::with_typed(proc_value(p_transformers_converters_value_lambda_11, vec![], "rgba"), 2209869151, t_transformers_converters_value_lambda_11 as usize)), ("rgb", crate::rt::with_typed(proc_value(p_transformers_converters_value_lambda_12, vec![], "rgb"), 2209869151, t_transformers_converters_value_lambda_12 as usize)), ("hex", crate::rt::with_typed(proc_value(p_transformers_converters_value_lambda_13, vec![], "hex"), 2209869151, t_transformers_converters_value_lambda_13 as usize)), ("rgba_rgb", crate::rt::with_typed(proc_value(p_transformers_converters_value_lambda_14, vec![], "rgba_rgb"), 2209869151, t_transformers_converters_value_lambda_14 as usize)), ("rgba_hex", crate::rt::with_typed(proc_value(p_transformers_converters_value_lambda_15, vec![], "rgba_hex"), 2209869151, t_transformers_converters_value_lambda_15 as usize))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("transformers_converters_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of transformers_convertColor (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_transformers_convertColor(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_transformers_convertColor(bound, a_0, a_1)); }
    let v_color: &V = a_0;
    let v_format: &V = a_1;
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    if (strict_eq(v_format, &crate::lit!("hex"))) {
        crate::rt::put_v(&mut *v_t_14, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("hex"), &[(*v_color).clone()], false, false, "converters.hex")?));
    } else {
        if (strict_eq(v_format, &crate::lit!("rgb"))) {
            crate::rt::put_v(&mut *v_t_13, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgb"), &[(*v_color).clone()], false, false, "converters.rgb")?));
        } else {
            if (strict_eq(v_format, &crate::lit!("rgb+a"))) {
                crate::rt::put_v(&mut *v_t_12, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba_rgb"), &[(*v_color).clone()], false, false, "converters.rgba_rgb")?));
            } else {
                if (strict_eq(v_format, &crate::lit!("rgba"))) {
                    crate::rt::put_v(&mut *v_t_11, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?));
                } else {
                    crate::rt::put_v(&mut *v_t_11, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba_hex"), &[(*v_color).clone()], false, false, "converters.rgba_hex")?));
                }
                crate::rt::put_v(&mut *v_t_12, v_t_11.clone());
            }
            crate::rt::put_v(&mut *v_t_13, v_t_12.clone());
        }
        crate::rt::put_v(&mut *v_t_14, v_t_13.clone());
    }
    return Ok(v_t_14.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// convertColor (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:22#convertColor
pub fn p_transformers_convertColor(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_transformers_convertColor(bound, args.get(0).unwrap_or(&V::Undef), args.get(1).unwrap_or(&V::Undef));
        }
    }
    let v_color = args.get(0).unwrap_or(&V::Undef);
    let v_format = args.get(1).unwrap_or(&V::Undef);
    let mut v_t_14 = crate::rt::Lv::undef();
    let mut v_t_13 = crate::rt::Lv::undef();
    let mut v_t_12 = crate::rt::Lv::undef();
    let mut v_t_11 = crate::rt::Lv::undef();
    if (strict_eq(v_format, &crate::lit!("hex"))) {
        crate::rt::put_v(&mut *v_t_14, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("hex"), &[(*v_color).clone()], false, false, "converters.hex")?));
    } else {
        if (strict_eq(v_format, &crate::lit!("rgb"))) {
            crate::rt::put_v(&mut *v_t_13, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgb"), &[(*v_color).clone()], false, false, "converters.rgb")?));
        } else {
            if (strict_eq(v_format, &crate::lit!("rgb+a"))) {
                crate::rt::put_v(&mut *v_t_12, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba_rgb"), &[(*v_color).clone()], false, false, "converters.rgba_rgb")?));
            } else {
                if (strict_eq(v_format, &crate::lit!("rgba"))) {
                    crate::rt::put_v(&mut *v_t_11, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?));
                } else {
                    crate::rt::put_v(&mut *v_t_11, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba_hex"), &[(*v_color).clone()], false, false, "converters.rgba_hex")?));
                }
                crate::rt::put_v(&mut *v_t_12, v_t_11.clone());
            }
            crate::rt::put_v(&mut *v_t_13, v_t_12.clone());
        }
        crate::rt::put_v(&mut *v_t_14, v_t_13.clone());
    }
    return Ok(v_t_14.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Block_ColorBlock (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Block_ColorBlock(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Block_ColorBlock(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut t_field_8: Option<std::rc::Rc<R_BlockColorBlock_BackgroundMarginTopBoxShadow>> = None;
    let mut g_field_8 = crate::rt::Lv::undef();
    let mut t_field_9: Option<std::rc::Rc<R_BlockColorBlock_BodyCardInput>> = None;
    let mut g_field_9 = crate::rt::Lv::undef();
    let mut t_styles: Option<std::rc::Rc<R_BlockColorBlock_Default>> = None;
    let mut g_styles = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("hideInput"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "hideInput")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, V::Bool(true));
    }
    let mut v_hideInput = crate::rt::Lv::of(v_part_2.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("hideInput")])], "")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_port_4, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_4, "palette")?));
    let mut v_shape = crate::rt::Lv::of((member_lit(&*v_port_4, "shape")?));
    t_field_8 = Some({ let s0 = member_lit(&member_lit(&*v_palette, "background")?, "paper")?; let s1 = n(6.0_f64); let s2 = crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px"); let s3 = member_lit(&*v_shape, "borderRadius")?; let mut r: R_BlockColorBlock_BackgroundMarginTopBoxShadow = R_BlockColorBlock_BackgroundMarginTopBoxShadow { f_background: Some(s0), f_marginTop: Some(s1), f_boxShadow: Some(s2), f_borderRadius: Some(s3), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_field_9 = Some({ let s0 = (if (truthy(&*v_hideInput)) { obj_lit(vec![("padding", crate::lit!("10px 10px 0 10px"))]) } else { obj(vec![]) }); let s1 = (match &t_field_8 { Some(r) => r.to_v(), None => g_field_8.clone() }); let s2 = obj_lit(vec![("display", (if (truthy(&*v_hideInput)) { crate::lit!("none") } else { crate::lit!("block") }))]); let mut r: R_BlockColorBlock_BodyCardInput = R_BlockColorBlock_BodyCardInput { f_body: Some(s0), f_card: Some(s1), f_input: Some(s2), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2]), ..Default::default() }; std::rc::Rc::new(r) });
    t_styles = Some({ let s0 = (match &t_field_9 { Some(r) => r.to_v(), None => g_field_9.clone() }); let mut r: R_BlockColorBlock_Default = R_BlockColorBlock_Default { f_default: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_t_10 = crate::rt::Lv::of(member_lit(&*v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_10)) { v_t_10.clone() } else { obj(vec![]) }));
    let mut v_r_11 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(&*v_props, "schema")?, V::Undef])?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::color_port("react-color.value.BlockPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("styles", (match &t_styles { Some(r) => r.to_v(), None => g_styles.clone() })), ("ColorPicker", v_port_12.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorBlock (packages/material-color/src/Block/Block.tsx)
/// @origin @ui-schema/material-color@0.0.0/Block/Block.tsx:7#ColorBlock
pub fn p_Block_ColorBlock(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Block_ColorBlock(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("hideInput"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "hideInput")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, V::Bool(true));
    }
    let mut v_hideInput = crate::rt::Lv::of(v_part_2.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("hideInput")])], "")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_5 = crate::rt::Lv::of(destructure(&*v_port_4, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_4, "palette")?));
    let mut v_shape = crate::rt::Lv::of((member_lit(&*v_port_4, "shape")?));
    let mut v_field_8 = crate::rt::Lv::of(obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("marginTop", n(6.0_f64)), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("borderRadius", member_lit(&*v_shape, "borderRadius")?)]));
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", (obj_lit(vec![("body", (if (truthy(&*v_hideInput)) { obj_lit(vec![("padding", crate::lit!("10px 10px 0 10px"))]) } else { obj(vec![]) })), ("card", v_field_8.clone()), ("input", obj_lit(vec![("display", (if (truthy(&*v_hideInput)) { crate::lit!("none") } else { crate::lit!("block") }))]))])))]));
    let mut v_t_10 = crate::rt::Lv::of(member_lit(&*v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_10)) { v_t_10.clone() } else { obj(vec![]) }));
    let mut v_r_11 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(&*v_props, "schema")?, V::Undef])?);
    let mut v_port_12 = crate::rt::Lv::of(adapters::color_port("react-color.value.BlockPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("styles", v_styles.clone()), ("ColorPicker", v_port_12.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Circle_ColorCircle (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Circle_ColorCircle(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Circle_ColorCircle(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut t_pickerProps: Option<std::rc::Rc<R_CircleColorCircle_CircleSpacingCircleSize>> = None;
    let mut g_pickerProps = crate::rt::Lv::undef();
    let mut t_r_10: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_10 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("circleSpacing"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "circleSpacing")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, n(12.0_f64));
    }
    let mut v_circleSpacing = crate::rt::Lv::of(v_part_2.clone());
    let mut v_part_3 = crate::rt::Lv::of(member_lit(&v_arg_0, "circleSize")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, n(28.0_f64));
    }
    let mut v_circleSize = crate::rt::Lv::of(v_part_3.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("circleSpacing"), crate::lit!("circleSize")])], "")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_port_5, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_5, "palette")?));
    t_pickerProps = Some({ let s0 = v_circleSpacing.clone(); let s1 = v_circleSize.clone(); let mut r: R_CircleColorCircle_CircleSpacingCircleSize = R_CircleColorCircle_CircleSpacingCircleSize { f_circleSpacing: Some(s0), f_circleSize: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_r_8 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[(match &t_pickerProps { Some(r) => r.to_v(), None => g_pickerProps.clone() }), member_lit(&*v_props, "schema")?, V::Undef])?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::color_port("react-color.value.CirclePicker", &[], "")?);
    { let x = t_Circle_styles(&[], &{ let s0 = v_palette.clone(); let s1 = v_circleSpacing.clone(); let mut r: R_CircleColorCircle_PaletteCircleSpacing = R_CircleColorCircle_PaletteCircleSpacing { f_palette: Some(s0), f_circleSpacing: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) })?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_10 = Some(r); } None => { t_r_10 = None; *g_r_10 = x; } } }
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("ColorPicker", v_port_9.clone()), ("styles", (match &t_r_10 { Some(r) => r.to_v(), None => g_r_10.clone() })), ("pickerProps", (match &t_pickerProps { Some(r) => r.to_v(), None => g_pickerProps.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorCircle (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:29#ColorCircle
pub fn p_Circle_ColorCircle(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Circle_ColorCircle(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("circleSpacing"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "circleSpacing")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, n(12.0_f64));
    }
    let mut v_circleSpacing = crate::rt::Lv::of(v_part_2.clone());
    let mut v_part_3 = crate::rt::Lv::of(member_lit(v_arg_0, "circleSize")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, n(28.0_f64));
    }
    let mut v_circleSize = crate::rt::Lv::of(v_part_3.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("circleSpacing"), crate::lit!("circleSize")])], "")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_port_5, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_5, "palette")?));
    let mut v_pickerProps = crate::rt::Lv::of(obj_lit(vec![("circleSpacing", v_circleSpacing.clone()), ("circleSize", v_circleSize.clone())]));
    let mut v_r_8 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(&*v_props, "schema")?, V::Undef])?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::color_port("react-color.value.CirclePicker", &[], "")?);
    let mut v_r_10 = crate::rt::Lv::of(p_Circle_styles(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("circleSpacing", v_circleSpacing.clone())])])?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Circle_ColorCircleStatic (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Circle_ColorCircleStatic(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Circle_ColorCircleStatic(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut t_pickerProps: Option<std::rc::Rc<R_CircleColorCircleStatic_CircleSpacing>> = None;
    let mut g_pickerProps = crate::rt::Lv::undef();
    let mut t_r_10: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_10 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&v_arg_0, &crate::lit!("circleSpacing"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(&v_arg_0, "circleSpacing")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, n(12.0_f64));
    }
    let mut v_circleSpacing = crate::rt::Lv::of(v_part_2.clone());
    let mut v_part_3 = crate::rt::Lv::of(member_lit(&v_arg_0, "circleSize")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, n(28.0_f64));
    }
    let mut v_circleSize = crate::rt::Lv::of(v_part_3.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[v_arg_0.clone(), arr(vec![crate::lit!("circleSpacing"), crate::lit!("circleSize")])], "")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_port_5, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_5, "palette")?));
    t_pickerProps = Some({ let s0 = v_circleSpacing.clone(); let mut r: R_CircleColorCircleStatic_CircleSpacing = R_CircleColorCircleStatic_CircleSpacing { f_circleSpacing: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_r_8 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[(match &t_pickerProps { Some(r) => r.to_v(), None => g_pickerProps.clone() }), member_lit(&*v_props, "schema")?, V::Undef])?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::color_port("react-color.value.CirclePicker", &[], "")?);
    { let x = t_Circle_stylesStatic(&[], &{ let s0 = v_palette.clone(); let s1 = v_circleSpacing.clone(); let mut r: R_CircleColorCircleStatic_PaletteCircleSpacing = R_CircleColorCircleStatic_PaletteCircleSpacing { f_palette: Some(s0), f_circleSpacing: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) })?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_10 = Some(r); } None => { t_r_10 = None; *g_r_10 = x; } } }
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[v_props.clone()], vec![("ColorPicker", v_port_9.clone()), ("styles", (match &t_r_10 { Some(r) => r.to_v(), None => g_r_10.clone() })), ("pickerProps", obj_lit(vec![("width", crate::lit!("100%")), ("circleSize", v_circleSize.clone())]))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorCircleStatic (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:56#ColorCircleStatic
pub fn p_Circle_ColorCircleStatic(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_Circle_ColorCircleStatic(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("circleSpacing"), &V::Null)?);
    let mut v_part_2 = crate::rt::Lv::of(member_lit(v_arg_0, "circleSpacing")?);
    if matches!(*v_part_2, V::Undef) {
        crate::rt::put_v(&mut *v_part_2, n(12.0_f64));
    }
    let mut v_circleSpacing = crate::rt::Lv::of(v_part_2.clone());
    let mut v_part_3 = crate::rt::Lv::of(member_lit(v_arg_0, "circleSize")?);
    if matches!(*v_part_3, V::Undef) {
        crate::rt::put_v(&mut *v_part_3, n(28.0_f64));
    }
    let mut v_circleSize = crate::rt::Lv::of(v_part_3.clone());
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("circleSpacing"), crate::lit!("circleSize")])], "")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_6 = crate::rt::Lv::of(destructure(&*v_port_5, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_5, "palette")?));
    let mut v_r_8 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[(obj_lit(vec![("circleSpacing", v_circleSpacing.clone())])), member_lit(&*v_props, "schema")?, V::Undef])?);
    let mut v_port_9 = crate::rt::Lv::of(adapters::color_port("react-color.value.CirclePicker", &[], "")?);
    let mut v_r_10 = crate::rt::Lv::of(p_Circle_stylesStatic(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("circleSpacing", v_circleSpacing.clone())])])?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[v_props.clone()], vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", obj_lit(vec![("width", crate::lit!("100%")), ("circleSize", v_circleSize.clone())]))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Color_Color (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Color_Color(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Color_Color(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_r_5: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_5 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    { let x = p_Color_chromeStyles(&[], &[v_palette.clone()])?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_5 = Some(r); } None => { t_r_5 = None; *g_r_5 = x; } } }
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", v_port_4.clone()), ("styles", (match &t_r_5 { Some(r) => r.to_v(), None => g_r_5.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// Color (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:9#Color
pub fn p_Color_Color(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Color_Color(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    let mut v_r_5 = crate::rt::Lv::of(p_Color_chromeStyles(&[], &[v_palette.clone()])?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Color_ColorDialog (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Color_ColorDialog(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Color_ColorDialog(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_r_5: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_5 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    { let x = p_Color_stylesDialog(&[], &[v_palette.clone()])?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_5 = Some(r); } None => { t_r_5 = None; *g_r_5 = x; } } }
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), 2209869151, t_ColorDialogBase_ColorDialogBase as usize), p_ColorDialogBase_ColorDialogBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", v_port_4.clone()), ("styles", (match &t_r_5 { Some(r) => r.to_v(), None => g_r_5.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorDialog (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:33#ColorDialog
pub fn p_Color_ColorDialog(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Color_ColorDialog(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    let mut v_r_5 = crate::rt::Lv::of(p_Color_stylesDialog(&[], &[v_palette.clone()])?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), 2209869151, t_ColorDialogBase_ColorDialogBase as usize), p_ColorDialogBase_ColorDialogBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Color_ColorStatic (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Color_ColorStatic(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Color_ColorStatic(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_r_5: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_5 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    { let x = p_Color_stylesStatic(&[], &[v_palette.clone()])?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_5 = Some(r); } None => { t_r_5 = None; *g_r_5 = x; } } }
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", v_port_4.clone()), ("styles", (match &t_r_5 { Some(r) => r.to_v(), None => g_r_5.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorStatic (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:47#ColorStatic
pub fn p_Color_ColorStatic(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Color_ColorStatic(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    let mut v_r_5 = crate::rt::Lv::of(p_Color_stylesStatic(&[], &[v_palette.clone()])?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Compact_ColorCompact (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Compact_ColorCompact(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Compact_ColorCompact(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut v_key_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut t_styles: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_styles = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    t_styles = Some({ let s0 = obj_lit(vec![("compact", obj_lit(vec![("background", member_lit(&member_lit(&((member_lit(&*v_port_1, "palette")?)), "background")?, "paper")?)]))]); let mut r: R_Circlestyles_Default = R_Circlestyles_Default { f_default: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_t_4 = crate::rt::Lv::of((match &t_props { Some(r) => r.f_pickerProps.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "pickerProps")? }));
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { obj(vec![]) }));
    if (truthy(&(adapters::lib_method("immutable.getIn", &[(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?))) {
        crate::rt::put_v(&mut *v_key_6, crate::lit!("colors"));
        crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.toArray", &[(adapters::lib_method("immutable.getIn", &[(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?)], "")?);
        let _ = put(&*v_pickerProps, &*v_key_6, v_port_8.clone()).map(|_| V::Null)?;
    }
    let mut v_port_9 = crate::rt::Lv::of(adapters::color_port("react-color.value.CompactPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("styles", (match &t_styles { Some(r) => r.to_v(), None => g_styles.clone() })), ("ColorPicker", v_port_9.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorCompact (packages/material-color/src/Compact/Compact.tsx)
/// @origin @ui-schema/material-color@0.0.0/Compact/Compact.tsx:7#ColorCompact
pub fn p_Compact_ColorCompact(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Compact_ColorCompact(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_key_6 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("compact", obj_lit(vec![("background", member_lit(&member_lit(&((member_lit(&*v_port_1, "palette")?)), "background")?, "paper")?)]))]))]));
    let mut v_t_4 = crate::rt::Lv::of(member_lit(v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { obj(vec![]) }));
    if (truthy(&(adapters::lib_method("immutable.getIn", &[member_lit(v_props, "schema")?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?))) {
        crate::rt::put_v(&mut *v_key_6, crate::lit!("colors"));
        crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.toArray", &[(adapters::lib_method("immutable.getIn", &[member_lit(v_props, "schema")?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?)], "")?);
        let _ = put(&*v_pickerProps, &*v_key_6, v_port_8.clone()).map(|_| V::Null)?;
    }
    let mut v_port_9 = crate::rt::Lv::of(adapters::color_port("react-color.value.CompactPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_styles.clone()), ("ColorPicker", v_port_9.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Hue_ColorHue (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Hue_ColorHue(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Hue_ColorHue(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_styles: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_styles = crate::rt::Lv::undef();
    t_styles = Some({ let s0 = obj_lit(vec![("picker", obj_lit(vec![("width", crate::lit!("100%"))]))]); let mut r: R_Circlestyles_Default = R_Circlestyles_Default { f_default: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", declared_value(crate::rt::with_typed(proc_value(p_Hue_WrappedHuePicker, vec![], "WrappedHuePicker"), 2322239162, t_Hue_WrappedHuePicker as usize), p_Hue_WrappedHuePicker as ProcFn)), ("styles", (match &t_styles { Some(r) => r.to_v(), None => g_styles.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorHue (packages/material-color/src/Hue/Hue.tsx)
/// @origin @ui-schema/material-color@0.0.0/Hue/Hue.tsx:12#ColorHue
pub fn p_Hue_ColorHue(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Hue_ColorHue(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("picker", obj_lit(vec![("width", crate::lit!("100%"))]))]))]));
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", declared_value(crate::rt::with_typed(proc_value(p_Hue_WrappedHuePicker, vec![], "WrappedHuePicker"), 2322239162, t_Hue_WrappedHuePicker as usize), p_Hue_WrappedHuePicker as ProcFn)), ("styles", v_styles.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Material_ColorMaterial (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Material_ColorMaterial(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Material_ColorMaterial(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_styles: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_styles = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    t_styles = Some({ let s0 = obj_lit(vec![("material", obj_lit(vec![("background", member_lit(&member_lit(&((member_lit(&*v_port_1, "palette")?)), "background")?, "paper")?), ("width", n(160.0_f64)), ("height", n(130.0_f64))]))]); let mut r: R_Circlestyles_Default = R_Circlestyles_Default { f_default: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.MaterialPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", v_port_4.clone()), ("styles", (match &t_styles { Some(r) => r.to_v(), None => g_styles.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorMaterial (packages/material-color/src/Material/Material.tsx)
/// @origin @ui-schema/material-color@0.0.0/Material/Material.tsx:6#ColorMaterial
pub fn p_Material_ColorMaterial(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Material_ColorMaterial(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("material", obj_lit(vec![("background", member_lit(&member_lit(&((member_lit(&*v_port_1, "palette")?)), "background")?, "paper")?), ("width", n(160.0_f64)), ("height", n(130.0_f64))]))]))]));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.MaterialPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_4.clone()), ("styles", v_styles.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of mergeStyles_mergeStyles (&std::rc::Rc<R_Circlestyles_Default>, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_mergeStyles_mergeStyles(bound: &[V], a_0: &std::rc::Rc<R_Circlestyles_Default>, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_mergeStyles_mergeStyles(bound, a_0, a_1)); }
    let ao_typed_args = [a_0.to_v(), a_1.clone()];
    let args: &[V] = &ao_typed_args;
    let v_style = args.get(0).unwrap_or(&V::Undef);
    let mut v_styles = arr(args.get(1..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_styleB = crate::rt::Lv::undef();
    let mut v_keys_2 = crate::rt::Lv::undef();
    let mut v_i_3 = crate::rt::Lv::undef();
    let mut v_variant = crate::rt::Lv::undef();
    let mut v_keys_4 = crate::rt::Lv::undef();
    let mut v_i_5 = crate::rt::Lv::undef();
    let mut v_component = crate::rt::Lv::undef();
    let mut v_componentStyleB = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_componentStyleA = crate::rt::Lv::undef();
    let mut v_obj_7 = crate::rt::Lv::undef();
    let mut v_base = crate::rt::Lv::of(merge_list(&[(*v_style).clone()])?);
    let mut v_i_1 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_1, &count(&v_styles)?)?) {
        crate::rt::put_v(&mut *v_styleB, at(&v_styles, &*v_i_1)?);
        if !(truthy(&*v_styleB)) {
        } else {
            crate::rt::put_v(&mut *v_keys_2, keys_in(&*v_styleB)?);
            crate::rt::put_v(&mut *v_i_3, n(1.0_f64));
            while truthy(&compare("le", &*v_i_3, &count(&*v_keys_2)?)?) {
                crate::rt::put_v(&mut *v_variant, at(&*v_keys_2, &*v_i_3)?);
                if !(truthy(&member(&*v_base, &*v_variant)?)) {
                    let _ = put(&*v_base, &*v_variant, obj(vec![])).map(|_| V::Null)?;
                }
                crate::rt::put_v(&mut *v_keys_4, keys_in(&member(&*v_styleB, &*v_variant)?)?);
                crate::rt::put_v(&mut *v_i_5, n(1.0_f64));
                while truthy(&compare("le", &*v_i_5, &count(&*v_keys_4)?)?) {
                    crate::rt::put_v(&mut *v_component, at(&*v_keys_4, &*v_i_5)?);
                    crate::rt::put_v(&mut *v_componentStyleB, member(&member(&*v_styleB, &*v_variant)?, &*v_component)?);
                    crate::rt::put_v(&mut *v_t_6, member(&member(&*v_base, &*v_variant)?, &*v_component)?);
                    crate::rt::put_v(&mut *v_componentStyleA, (if ((strict_eq(&*v_t_6, &V::Null)) || matches!(*v_t_6, V::Undef)) { obj(vec![]) } else { v_t_6.clone() }));
                    crate::rt::put_v(&mut *v_obj_7, member(&*v_base, &*v_variant)?);
                    let _ = put(&*v_obj_7, &*v_component, merge_list(&[v_componentStyleA.clone(), v_componentStyleB.clone()])?).map(|_| V::Null)?;
                    *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
                }
                *v_i_3 = add(&*v_i_3, &n(1.0_f64))?;
            }
        }
        *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
    }
    return Ok(v_base.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// mergeStyles (packages/material-color/src/mergeStyles/mergeStyles.ts)
/// @origin @ui-schema/material-color@0.0.0/mergeStyles/mergeStyles.ts:3#mergeStyles
pub fn p_mergeStyles_mergeStyles(bound: &[V], args: &[V]) -> R {
    let v_style = args.get(0).unwrap_or(&V::Undef);
    let mut v_styles = arr(args.get(1..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_styleB = crate::rt::Lv::undef();
    let mut v_keys_2 = crate::rt::Lv::undef();
    let mut v_i_3 = crate::rt::Lv::undef();
    let mut v_variant = crate::rt::Lv::undef();
    let mut v_keys_4 = crate::rt::Lv::undef();
    let mut v_i_5 = crate::rt::Lv::undef();
    let mut v_component = crate::rt::Lv::undef();
    let mut v_componentStyleB = crate::rt::Lv::undef();
    let mut v_t_6 = crate::rt::Lv::undef();
    let mut v_componentStyleA = crate::rt::Lv::undef();
    let mut v_obj_7 = crate::rt::Lv::undef();
    let mut v_base = crate::rt::Lv::of(merge_list(&[(*v_style).clone()])?);
    let mut v_i_1 = crate::rt::Lv::of(n(1.0_f64));
    while truthy(&compare("le", &*v_i_1, &count(&v_styles)?)?) {
        crate::rt::put_v(&mut *v_styleB, at(&v_styles, &*v_i_1)?);
        if !(truthy(&*v_styleB)) {
        } else {
            crate::rt::put_v(&mut *v_keys_2, keys_in(&*v_styleB)?);
            crate::rt::put_v(&mut *v_i_3, n(1.0_f64));
            while truthy(&compare("le", &*v_i_3, &count(&*v_keys_2)?)?) {
                crate::rt::put_v(&mut *v_variant, at(&*v_keys_2, &*v_i_3)?);
                if !(truthy(&member(&*v_base, &*v_variant)?)) {
                    let _ = put(&*v_base, &*v_variant, obj(vec![])).map(|_| V::Null)?;
                }
                crate::rt::put_v(&mut *v_keys_4, keys_in(&member(&*v_styleB, &*v_variant)?)?);
                crate::rt::put_v(&mut *v_i_5, n(1.0_f64));
                while truthy(&compare("le", &*v_i_5, &count(&*v_keys_4)?)?) {
                    crate::rt::put_v(&mut *v_component, at(&*v_keys_4, &*v_i_5)?);
                    crate::rt::put_v(&mut *v_componentStyleB, member(&member(&*v_styleB, &*v_variant)?, &*v_component)?);
                    crate::rt::put_v(&mut *v_t_6, member(&member(&*v_base, &*v_variant)?, &*v_component)?);
                    crate::rt::put_v(&mut *v_componentStyleA, (if ((strict_eq(&*v_t_6, &V::Null)) || matches!(*v_t_6, V::Undef)) { obj(vec![]) } else { v_t_6.clone() }));
                    crate::rt::put_v(&mut *v_obj_7, member(&*v_base, &*v_variant)?);
                    let _ = put(&*v_obj_7, &*v_component, merge_list(&[v_componentStyleA.clone(), v_componentStyleB.clone()])?).map(|_| V::Null)?;
                    *v_i_5 = add(&*v_i_5, &n(1.0_f64))?;
                }
                *v_i_3 = add(&*v_i_3, &n(1.0_f64))?;
            }
        }
        *v_i_1 = add(&*v_i_1, &n(1.0_f64))?;
    }
    return Ok(v_base.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Sketch_ColorSketch (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Sketch_ColorSketch(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Sketch_ColorSketch(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut v_key_4 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut t_r_7: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_7 = crate::rt::Lv::undef();
    let mut v_theme = crate::rt::Lv::of((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?));
    let mut v_t_2 = crate::rt::Lv::of((match &t_props { Some(r) => r.f_pickerProps.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "pickerProps")? }));
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) }));
    if (truthy(&(adapters::lib_method("immutable.getIn", &[(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?))) {
        crate::rt::put_v(&mut *v_key_4, crate::lit!("presetColors"));
        crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.toArray", &[(adapters::lib_method("immutable.getIn", &[(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?)], "")?);
        let _ = put(&*v_pickerProps, &*v_key_4, v_port_6.clone()).map(|_| V::Null)?;
    }
    { let x = p_Sketch_styles(&[], &[v_theme.clone()])?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_7 = Some(r); } None => { t_r_7 = None; *g_r_7 = x; } } }
    let mut v_port_8 = crate::rt::Lv::of(adapters::color_port("react-color.value.SketchPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("styles", (match &t_r_7 { Some(r) => r.to_v(), None => g_r_7.clone() })), ("ColorPicker", v_port_8.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorSketch (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:21#ColorSketch
pub fn p_Sketch_ColorSketch(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Sketch_ColorSketch(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_key_4 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_theme = crate::rt::Lv::of((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?));
    let mut v_t_2 = crate::rt::Lv::of(member_lit(v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) }));
    if (truthy(&(adapters::lib_method("immutable.getIn", &[member_lit(v_props, "schema")?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?))) {
        crate::rt::put_v(&mut *v_key_4, crate::lit!("presetColors"));
        crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.toArray", &[(adapters::lib_method("immutable.getIn", &[member_lit(v_props, "schema")?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?)], "")?);
        let _ = put(&*v_pickerProps, &*v_key_4, v_port_6.clone()).map(|_| V::Null)?;
    }
    let mut v_r_7 = crate::rt::Lv::of(p_Sketch_styles(&[], &[v_theme.clone()])?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::color_port("react-color.value.SketchPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_r_7.clone()), ("ColorPicker", v_port_8.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Sketch_ColorSketchDialog (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Sketch_ColorSketchDialog(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Sketch_ColorSketchDialog(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut v_key_4 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut t_r_8: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_8 = crate::rt::Lv::undef();
    let mut v_theme = crate::rt::Lv::of((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?));
    let mut v_t_2 = crate::rt::Lv::of((match &t_props { Some(r) => r.f_pickerProps.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "pickerProps")? }));
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) }));
    if (truthy(&(adapters::lib_method("immutable.getIn", &[(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?))) {
        crate::rt::put_v(&mut *v_key_4, crate::lit!("presetColors"));
        crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.toArray", &[(adapters::lib_method("immutable.getIn", &[(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?)], "")?);
        let _ = put(&*v_pickerProps, &*v_key_4, v_port_6.clone()).map(|_| V::Null)?;
    }
    let mut v_port_7 = crate::rt::Lv::of(adapters::color_port("react-color.value.SketchPicker", &[], "")?);
    { let x = p_Sketch_stylesDialog(&[], &[v_theme.clone()])?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_8 = Some(r); } None => { t_r_8 = None; *g_r_8 = x; } } }
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), 2209869151, t_ColorDialogBase_ColorDialogBase as usize), p_ColorDialogBase_ColorDialogBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", v_port_7.clone()), ("styles", (match &t_r_8 { Some(r) => r.to_v(), None => g_r_8.clone() })), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorSketchDialog (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:44#ColorSketchDialog
pub fn p_Sketch_ColorSketchDialog(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Sketch_ColorSketchDialog(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_key_4 = crate::rt::Lv::undef();
    let mut v_port_6 = crate::rt::Lv::undef();
    let mut v_theme = crate::rt::Lv::of((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?));
    let mut v_t_2 = crate::rt::Lv::of(member_lit(v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) }));
    if (truthy(&(adapters::lib_method("immutable.getIn", &[member_lit(v_props, "schema")?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?))) {
        crate::rt::put_v(&mut *v_key_4, crate::lit!("presetColors"));
        crate::rt::put_v(&mut *v_port_6, adapters::lib_method("immutable.toArray", &[(adapters::lib_method("immutable.getIn", &[member_lit(v_props, "schema")?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?)], "")?);
        let _ = put(&*v_pickerProps, &*v_key_4, v_port_6.clone()).map(|_| V::Null)?;
    }
    let mut v_port_7 = crate::rt::Lv::of(adapters::color_port("react-color.value.SketchPicker", &[], "")?);
    let mut v_r_8 = crate::rt::Lv::of(p_Sketch_stylesDialog(&[], &[v_theme.clone()])?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), 2209869151, t_ColorDialogBase_ColorDialogBase as usize), p_ColorDialogBase_ColorDialogBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_7.clone()), ("styles", v_r_8.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Sketch_ColorSketchStatic (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Sketch_ColorSketchStatic(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Sketch_ColorSketchStatic(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_key_5 = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut t_r_10: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_10 = crate::rt::Lv::undef();
    let mut v_theme = crate::rt::Lv::of((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?));
    let mut v_t_2 = crate::rt::Lv::of((match &t_props { Some(r) => r.f_pickerProps.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "pickerProps")? }));
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) }));
    if ((strict_eq(&(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), &V::Null)) || matches!((match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), V::Undef)) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (adapters::lib_method("immutable.getIn", &[(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema?.getIn")?));
    }
    if (truthy(&*v_opt_4)) {
        crate::rt::put_v(&mut *v_key_5, crate::lit!("presetColors"));
        if ((strict_eq(&(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), &V::Null)) || matches!((match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (adapters::lib_method("immutable.getIn", &[(match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema?.getIn")?));
        }
        crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.toArray", &[v_opt_7.clone()], "")?);
        let _ = put(&*v_pickerProps, &*v_key_5, v_port_8.clone()).map(|_| V::Null)?;
    }
    let mut v_port_9 = crate::rt::Lv::of(adapters::color_port("react-color.value.SketchPicker", &[], "")?);
    { let x = p_Sketch_stylesStatic(&[], &[v_theme.clone()])?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_10 = Some(r); } None => { t_r_10 = None; *g_r_10 = x; } } }
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", v_port_9.clone()), ("styles", (match &t_r_10 { Some(r) => r.to_v(), None => g_r_10.clone() })), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorSketchStatic (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:70#ColorSketchStatic
pub fn p_Sketch_ColorSketchStatic(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Sketch_ColorSketchStatic(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_opt_4 = crate::rt::Lv::undef();
    let mut v_key_5 = crate::rt::Lv::undef();
    let mut v_opt_7 = crate::rt::Lv::undef();
    let mut v_port_8 = crate::rt::Lv::undef();
    let mut v_theme = crate::rt::Lv::of((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?));
    let mut v_t_2 = crate::rt::Lv::of(member_lit(v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_2)) { v_t_2.clone() } else { obj(vec![]) }));
    if ((strict_eq(&member_lit(v_props, "schema")?, &V::Null)) || matches!(member_lit(v_props, "schema")?, V::Undef)) {
        crate::rt::put_v(&mut *v_opt_4, V::Undef);
    } else {
        crate::rt::put_v(&mut *v_opt_4, (adapters::lib_method("immutable.getIn", &[member_lit(v_props, "schema")?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema?.getIn")?));
    }
    if (truthy(&*v_opt_4)) {
        crate::rt::put_v(&mut *v_key_5, crate::lit!("presetColors"));
        if ((strict_eq(&member_lit(v_props, "schema")?, &V::Null)) || matches!(member_lit(v_props, "schema")?, V::Undef)) {
            crate::rt::put_v(&mut *v_opt_7, V::Undef);
        } else {
            crate::rt::put_v(&mut *v_opt_7, (adapters::lib_method("immutable.getIn", &[member_lit(v_props, "schema")?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema?.getIn")?));
        }
        crate::rt::put_v(&mut *v_port_8, adapters::lib_method("immutable.toArray", &[v_opt_7.clone()], "")?);
        let _ = put(&*v_pickerProps, &*v_key_5, v_port_8.clone()).map(|_| V::Null)?;
    }
    let mut v_port_9 = crate::rt::Lv::of(adapters::color_port("react-color.value.SketchPicker", &[], "")?);
    let mut v_r_10 = crate::rt::Lv::of(p_Sketch_stylesStatic(&[], &[v_theme.clone()])?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Slider_ColorSlider (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Slider_ColorSlider(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Slider_ColorSlider(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_field_6: Option<std::rc::Rc<R_SliderColorSlider_BackgroundBoxShadowWidth>> = None;
    let mut g_field_6 = crate::rt::Lv::undef();
    let mut t_styles: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_styles = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_called_5 = crate::rt::Lv::of(call_text(&((member_lit(&*v_port_1, "spacing")?)), &[n(2.0_f64)], "spacing")?);
    t_field_6 = Some({ let s0 = member_lit(&member_lit(&*v_palette, "background")?, "paper")?; let s1 = crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px"); let s2 = n(300.0_f64); let s3 = v_called_5.clone(); let mut r: R_SliderColorSlider_BackgroundBoxShadowWidth = R_SliderColorSlider_BackgroundBoxShadowWidth { f_background: Some(s0), f_boxShadow: Some(s1), f_width: Some(s2), f_padding: Some(s3), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3]), ..Default::default() }; std::rc::Rc::new(r) });
    t_styles = Some({ let s0 = obj_lit(vec![("wrap", (match &t_field_6 { Some(r) => r.to_v(), None => g_field_6.clone() }))]); let mut r: R_Circlestyles_Default = R_Circlestyles_Default { f_default: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_port_7 = crate::rt::Lv::of(adapters::color_port("react-color.value.SliderPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", v_port_7.clone()), ("styles", (match &t_styles { Some(r) => r.to_v(), None => g_styles.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorSlider (packages/material-color/src/Slider/Slider.tsx)
/// @origin @ui-schema/material-color@0.0.0/Slider/Slider.tsx:7#ColorSlider
pub fn p_Slider_ColorSlider(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Slider_ColorSlider(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_called_5 = crate::rt::Lv::of(call_text(&((member_lit(&*v_port_1, "spacing")?)), &[n(2.0_f64)], "spacing")?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("wrap", (obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_5.clone())])))]))]));
    let mut v_port_7 = crate::rt::Lv::of(adapters::color_port("react-color.value.SliderPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_7.clone()), ("styles", v_styles.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Slider_ColorSliderStatic (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Slider_ColorSliderStatic(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Slider_ColorSliderStatic(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_styles: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_styles = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_called_5 = crate::rt::Lv::of(call_text(&((member_lit(&*v_port_1, "spacing")?)), &[n(1.0_f64)], "spacing")?);
    t_styles = Some({ let s0 = obj_lit(vec![("wrap", obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", n(0.0_f64)), ("width", crate::lit!("100%")), ("padding", add(&*v_called_5, &crate::lit!(" 0 0 0"))?)]))]); let mut r: R_Circlestyles_Default = R_Circlestyles_Default { f_default: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.SliderPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("ColorPicker", v_port_6.clone()), ("styles", (match &t_styles { Some(r) => r.to_v(), None => g_styles.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorSliderStatic (packages/material-color/src/Slider/Slider.tsx)
/// @origin @ui-schema/material-color@0.0.0/Slider/Slider.tsx:22#ColorSliderStatic
pub fn p_Slider_ColorSliderStatic(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Slider_ColorSliderStatic(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_called_5 = crate::rt::Lv::of(call_text(&((member_lit(&*v_port_1, "spacing")?)), &[n(1.0_f64)], "spacing")?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("wrap", obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", n(0.0_f64)), ("width", crate::lit!("100%")), ("padding", add(&*v_called_5, &crate::lit!(" 0 0 0"))?)]))]))]));
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.SliderPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_6.clone()), ("styles", v_styles.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Swatches_ColorSwatches (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Swatches_ColorSwatches(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Swatches_ColorSwatches(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_styles: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_styles = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    t_styles = Some({ let s0 = obj_lit(vec![("overflow", obj_lit(vec![("background", member_lit(&member_lit(&((member_lit(&*v_port_1, "palette")?)), "background")?, "paper")?)]))]); let mut r: R_Circlestyles_Default = R_Circlestyles_Default { f_default: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_t_4 = crate::rt::Lv::of((match &t_props { Some(r) => r.f_pickerProps.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "pickerProps")? }));
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { obj(vec![]) }));
    let mut v_r_5 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), (match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), V::Bool(true)])?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.SwatchesPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("styles", (match &t_styles { Some(r) => r.to_v(), None => g_styles.clone() })), ("ColorPicker", v_port_6.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorSwatches (packages/material-color/src/Swatches/Swatches.tsx)
/// @origin @ui-schema/material-color@0.0.0/Swatches/Swatches.tsx:7#ColorSwatches
pub fn p_Swatches_ColorSwatches(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Swatches_ColorSwatches(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("overflow", obj_lit(vec![("background", member_lit(&member_lit(&((member_lit(&*v_port_1, "palette")?)), "background")?, "paper")?)]))]))]));
    let mut v_t_4 = crate::rt::Lv::of(member_lit(v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { obj(vec![]) }));
    let mut v_r_5 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(v_props, "schema")?, V::Bool(true)])?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.SwatchesPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_styles.clone()), ("ColorPicker", v_port_6.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Twitter_ColorTwitter (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Twitter_ColorTwitter(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Twitter_ColorTwitter(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_r_6: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_6 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_t_4 = crate::rt::Lv::of((match &t_props { Some(r) => r.f_pickerProps.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "pickerProps")? }));
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { obj(vec![]) }));
    let mut v_r_5 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), (match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), V::Undef])?);
    { let x = t_Twitter_styles(&[], &{ let s0 = v_palette.clone(); let s1 = (match &t_props { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "value")? }); let mut r: R_TwitterColorTwitter_PaletteValue = R_TwitterColorTwitter_PaletteValue { f_palette: Some(s0), f_value: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) })?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_6 = Some(r); } None => { t_r_6 = None; *g_r_6 = x; } } }
    let mut v_port_7 = crate::rt::Lv::of(adapters::color_port("react-color.value.TwitterPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("styles", (match &t_r_6 { Some(r) => r.to_v(), None => g_r_6.clone() })), ("ColorPicker", v_port_7.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorTwitter (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:38#ColorTwitter
pub fn p_Twitter_ColorTwitter(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Twitter_ColorTwitter(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_t_4 = crate::rt::Lv::of(member_lit(v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { obj(vec![]) }));
    let mut v_r_5 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(v_props, "schema")?, V::Undef])?);
    let mut v_r_6 = crate::rt::Lv::of(p_Twitter_styles(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("value", member_lit(v_props, "value")?)])])?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::color_port("react-color.value.TwitterPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), 2209869151, t_ColorBase_ColorBase as usize), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_r_6.clone()), ("ColorPicker", v_port_7.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Twitter_ColorTwitterStatic (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Twitter_ColorTwitterStatic(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Twitter_ColorTwitterStatic(bound, a_0)); }
    let mut t_props: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_props = crate::rt::Lv::undef();
    let mut t_pickerProps: Option<std::rc::Rc<R_CompactColorCompact_Triangle>> = None;
    let mut g_pickerProps = crate::rt::Lv::undef();
    let mut t_r_5: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_5 = crate::rt::Lv::undef();
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    t_pickerProps = Some({ let s0 = crate::lit!("hide"); let mut r: R_CompactColorCompact_Triangle = R_CompactColorCompact_Triangle { f_triangle: Some(s0), order: crate::rt::order_add(&crate::rt::order_empty(), &[0]), ..Default::default() }; std::rc::Rc::new(r) });
    let mut v_r_4 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[(match &t_pickerProps { Some(r) => r.to_v(), None => g_pickerProps.clone() }), (match &t_props { Some(r) => r.get_dyn("schema"), None => member_lit(&*g_props, "schema")? }), V::Undef])?);
    { let x = t_Twitter_stylesStatic(&[], &{ let s0 = v_palette.clone(); let s1 = (match &t_props { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_props, "value")? }); let mut r: R_TwitterColorTwitterStatic_PaletteValue = R_TwitterColorTwitterStatic_PaletteValue { f_palette: Some(s0), f_value: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) })?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_5 = Some(r); } None => { t_r_5 = None; *g_r_5 = x; } } }
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.TwitterPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(match &t_props { Some(r) => r.to_v(), None => g_props.clone() })], vec![("styles", (match &t_r_5 { Some(r) => r.to_v(), None => g_r_5.clone() })), ("ColorPicker", v_port_6.clone()), ("pickerProps", (match &t_pickerProps { Some(r) => r.to_v(), None => g_pickerProps.clone() }))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorTwitterStatic (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:66#ColorTwitterStatic
pub fn p_Twitter_ColorTwitterStatic(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Twitter_ColorTwitterStatic(bound, &a_0);
        }
    }
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_pickerProps = crate::rt::Lv::of(obj_lit(vec![("triangle", crate::lit!("hide"))]));
    let mut v_r_4 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(v_props, "schema")?, V::Undef])?);
    let mut v_r_5 = crate::rt::Lv::of(p_Twitter_stylesStatic(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("value", member_lit(v_props, "value")?)])])?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.TwitterPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(crate::rt::with_typed(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), 2209869151, t_ColorStaticBase_ColorStaticBase as usize), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_r_5.clone()), ("ColorPicker", v_port_6.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of styleWrapper_styleWrapper (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_styleWrapper_styleWrapper(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_styleWrapper_styleWrapper(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_called_4 = crate::rt::Lv::of(call_text(&((member_lit(v_arg_0, "spacing")?)), &[n(2.0_f64)], "spacing")?);
    return Ok(obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// styleWrapper (packages/material-color/src/styleWrapper/styleWrapper.tsx)
/// @origin @ui-schema/material-color@0.0.0/styleWrapper/styleWrapper.tsx:4#styleWrapper
pub fn p_styleWrapper_styleWrapper(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_styleWrapper_styleWrapper(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_called_4 = crate::rt::Lv::of(call_text(&((member_lit(v_arg_0, "spacing")?)), &[n(2.0_f64)], "spacing")?);
    return Ok(obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Alpha_WrappedAlphaPicker (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Alpha_WrappedAlphaPicker(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Alpha_WrappedAlphaPicker(bound, a_0)); }
    let mut t_p: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_p = crate::rt::Lv::undef();
    let mut t_r_2: Option<std::rc::Rc<R_styleWrapperstyleWrapper_BoxShadowWidthBackground>> = None;
    let mut g_r_2 = crate::rt::Lv::undef();
    { let x = p_styleWrapper_styleWrapper(&[], &[((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?))])?; match R_styleWrapperstyleWrapper_BoxShadowWidthBackground::from_v(&x) { Some(r) => { t_r_2 = Some(r); } None => { t_r_2 = None; *g_r_2 = x; } } }
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::color_port("react-color.value.AlphaPicker", &[], "")?), merge_then(&[(match &t_p { Some(r) => r.to_v(), None => g_p.clone() })], vec![("width", crate::lit!("100%"))])?], "")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("background", crate::lit!("#ffffff")), ("borderRadius", n(3.0_f64))]))], &[v_port_4.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("style", (match &t_r_2 { Some(r) => r.to_v(), None => g_r_2.clone() }))], &[v_port_5.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WrappedAlphaPicker (packages/material-color/src/Alpha/Alpha.tsx)
/// @origin @ui-schema/material-color@0.0.0/Alpha/Alpha.tsx:7#WrappedAlphaPicker
pub fn p_Alpha_WrappedAlphaPicker(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Alpha_WrappedAlphaPicker(bound, &a_0);
        }
    }
    let v_p = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::of(p_styleWrapper_styleWrapper(&[], &[((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?))])?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::color_port("react-color.value.AlphaPicker", &[], "")?), merge_then(&[(*v_p).clone()], vec![("width", crate::lit!("100%"))])?], "")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("background", crate::lit!("#ffffff")), ("borderRadius", n(3.0_f64))]))], &[v_port_4.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("style", v_r_2.clone())], &[v_port_5.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorBase_PickerPosition (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorBase_PickerPosition(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorBase_PickerPosition(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_port_3 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("position", crate::lit!("absolute")), ("zIndex", n(2.0_f64))]))], &[v_children.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("position", crate::lit!("relative"))]))], &[v_port_3.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// PickerPosition (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:46#PickerPosition
pub fn p_ColorBase_PickerPosition(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ColorBase_PickerPosition(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_port_3 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("position", crate::lit!("absolute")), ("zIndex", n(2.0_f64))]))], &[v_children.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("position", crate::lit!("relative"))]))], &[v_port_3.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorBase_ColorCloser (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorBase_ColorCloser(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorBase_ColorCloser(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("setHasFocus"), &V::Null)?);
    let mut v_setHasFocus = crate::rt::Lv::of((member_lit(v_arg_0, "setHasFocus")?));
    return Ok((adapters::element(crate::lit!("button"), &[("style", obj_lit(vec![("position", crate::lit!("fixed")), ("width", crate::lit!("100%")), ("inset", n(0.0_f64)), ("border", n(0.0_f64)), ("zIndex", n(1.0_f64)), ("background", n(0.0_f64))])), ("aria-label", crate::lit!("Close Color Picker")), ("title", crate::lit!("Close Color Picker")), ("onClick", proc_value(p_ColorBase_ColorCloser_lambda_51, vec![v_setHasFocus.clone()], "")), ("onBlur", proc_value(p_ColorBase_ColorCloser_lambda_52, vec![v_setHasFocus.clone()], ""))], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorCloser (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:36#ColorCloser
pub fn p_ColorBase_ColorCloser(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ColorBase_ColorCloser(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("setHasFocus"), &V::Null)?);
    let mut v_setHasFocus = crate::rt::Lv::of((member_lit(v_arg_0, "setHasFocus")?));
    return Ok((adapters::element(crate::lit!("button"), &[("style", obj_lit(vec![("position", crate::lit!("fixed")), ("width", crate::lit!("100%")), ("inset", n(0.0_f64)), ("border", n(0.0_f64)), ("zIndex", n(1.0_f64)), ("background", n(0.0_f64))])), ("aria-label", crate::lit!("Close Color Picker")), ("title", crate::lit!("Close Color Picker")), ("onClick", proc_value(p_ColorBase_ColorCloser_lambda_51, vec![v_setHasFocus.clone()], "")), ("onBlur", proc_value(p_ColorBase_ColorCloser_lambda_52, vec![v_setHasFocus.clone()], ""))], &[], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorBase_ColorBase_lambda_7 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorBase_ColorBase_lambda_7(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorBase_ColorBase_lambda_7(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setHasFocus = V::Undef;
    let v_setHasFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setHasFocus) };
    return Ok((call_text(&v_setHasFocus, &[V::Bool(true)], "setHasFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorBase_ColorBase_lambda_7 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:90#ColorBase_ColorBase_lambda_7
pub fn p_ColorBase_ColorBase_lambda_7(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setHasFocus = V::Undef;
    let v_setHasFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setHasFocus) };
    return Ok((call_text(&v_setHasFocus, &[V::Bool(true)], "setHasFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorBase_ColorBase_lambda_8 (&V, &V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorBase_ColorBase_lambda_8(bound: &[V], a_0: &V, a_1: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorBase_ColorBase_lambda_8(bound, a_0, a_1)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [a_0.clone(), a_1.clone(), V::Undef, V::Undef, V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let v_color: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_e: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_setInputType = V::Undef;
    let v_setInputType: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setInputType) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut ao_h_format = V::Undef;
    let v_format: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_format) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setInputType, &[(if (truthy(&v_e)) { member_lit(&v_e, "type")? } else { v_e.clone() })], "setInputType")?);
    let mut v_r_3 = crate::rt::Lv::of(p_transformers_convertColor(&[], &[v_color.clone(), v_format.clone()])?);
    let mut v_called_2 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_r_3.clone())]))])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorBase_ColorBase_lambda_8 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:107#ColorBase_ColorBase_lambda_8
pub fn p_ColorBase_ColorBase_lambda_8(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_color: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let v_e: &V = (if bound.is_empty() { args.get(1) } else { args.get(1) }).unwrap_or(&ao_undef);
    let mut ao_h_setInputType = V::Undef;
    let v_setInputType: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setInputType) };
    let mut ao_h_onChange = V::Undef;
    let v_onChange: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_onChange) };
    let mut ao_h_storeKeys = V::Undef;
    let v_storeKeys: &V = if bound.is_empty() { args.get(4).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_storeKeys) };
    let mut ao_h_schema = V::Undef;
    let v_schema: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_schema) };
    let mut ao_h_required = V::Undef;
    let v_required: &V = if bound.is_empty() { args.get(6).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_required) };
    let mut ao_h_format = V::Undef;
    let v_format: &V = if bound.is_empty() { args.get(7).unwrap_or(&ao_undef) } else { bound_lent(bound, 5, &mut ao_h_format) };
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setInputType, &[(if (truthy(&v_e)) { member_lit(&v_e, "type")? } else { v_e.clone() })], "setInputType")?);
    let mut v_r_3 = crate::rt::Lv::of(p_transformers_convertColor(&[], &[v_color.clone(), v_format.clone()])?);
    let mut v_called_2 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_r_3.clone())]))])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorBase_ColorBase_lambda_9 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorBase_ColorBase_lambda_9(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorBase_ColorBase_lambda_9(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef, V::Undef, V::Undef, V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_inputType = V::Undef;
    let v_inputType: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_inputType) };
    let mut ao_h_setInputType = V::Undef;
    let v_setInputType: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_setInputType) };
    let mut ao_h_refocus = V::Undef;
    let v_refocus: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_refocus) };
    let mut ao_h_inputRef = V::Undef;
    let v_inputRef: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_inputRef) };
    let mut v_called_2 = crate::rt::Lv::undef();
    let mut v_type = crate::rt::Lv::of(v_inputType.clone());
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setInputType, &[crate::lit!("")], "setInputType")?);
    if truthy(&{ let t = { let t = { let t = not(&V::Bool(truthy(&v_refocus))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_type, &crate::lit!("change"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_type, &crate::lit!("keydown"))) } }; if truthy(&t) { t } else { not(&V::Bool(truthy(&*v_type))) } }) {
        return Ok(V::Undef);
    } else {
        if ((truthy(&v_inputRef)) && (truthy(&member_lit(&v_inputRef, "current")?))) {
            crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_inputRef, "current")?, &crate::lit!("focus"), &[], false, false, "inputRef.current.focus")?);
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorBase_ColorBase_lambda_9 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:118#ColorBase_ColorBase_lambda_9
pub fn p_ColorBase_ColorBase_lambda_9(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_inputType = V::Undef;
    let v_inputType: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_inputType) };
    let mut ao_h_setInputType = V::Undef;
    let v_setInputType: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 1, &mut ao_h_setInputType) };
    let mut ao_h_refocus = V::Undef;
    let v_refocus: &V = if bound.is_empty() { args.get(2).unwrap_or(&ao_undef) } else { bound_lent(bound, 2, &mut ao_h_refocus) };
    let mut ao_h_inputRef = V::Undef;
    let v_inputRef: &V = if bound.is_empty() { args.get(3).unwrap_or(&ao_undef) } else { bound_lent(bound, 3, &mut ao_h_inputRef) };
    let mut v_called_2 = crate::rt::Lv::undef();
    let mut v_type = crate::rt::Lv::of(v_inputType.clone());
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_setInputType, &[crate::lit!("")], "setInputType")?);
    if truthy(&{ let t = { let t = { let t = not(&V::Bool(truthy(&v_refocus))); if truthy(&t) { t } else { V::Bool(strict_eq(&*v_type, &crate::lit!("change"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&*v_type, &crate::lit!("keydown"))) } }; if truthy(&t) { t } else { not(&V::Bool(truthy(&*v_type))) } }) {
        return Ok(V::Undef);
    } else {
        if ((truthy(&v_inputRef)) && (truthy(&member_lit(&v_inputRef, "current")?))) {
            crate::rt::put_v(&mut *v_called_2, method_call(&member_lit(&v_inputRef, "current")?, &crate::lit!("focus"), &[], false, false, "inputRef.current.focus")?);
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorDialogBase_ColorDialogDialog (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorDialogBase_ColorDialogDialog(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorDialogBase_ColorDialogDialog(bound, a_0)); }
    let v_arg_0: &V = a_0;
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("hasFocus"), &V::Null)?);
    let mut v_hasFocus = crate::rt::Lv::of((member_lit(v_arg_0, "hasFocus")?));
    let mut v_setFocus = crate::rt::Lv::of((member_lit(v_arg_0, "setFocus")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("@mui/material/Button.value.Button", &[], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.ok"))], &[], "")?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::element(v_port_6.clone(), &[("onClick", proc_value(p_ColorDialogBase_ColorDialogDialog_lambda_56, vec![v_setFocus.clone()], ""))], &[v_port_7.clone()], "")?);
    return Ok((adapters::element(v_port_5.clone(), &[("open", v_hasFocus.clone()), ("onClose", proc_value(p_ColorDialogBase_ColorDialogDialog_lambda_55, vec![v_setFocus.clone()], ""))], &[v_children.clone(), v_port_8.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorDialogDialog (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:17#ColorDialogDialog
pub fn p_ColorDialogBase_ColorDialogDialog(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_ColorDialogBase_ColorDialogDialog(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("hasFocus"), &V::Null)?);
    let mut v_hasFocus = crate::rt::Lv::of((member_lit(v_arg_0, "hasFocus")?));
    let mut v_setFocus = crate::rt::Lv::of((member_lit(v_arg_0, "setFocus")?));
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_port_5 = crate::rt::Lv::of(adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::port("@mui/material/Button.value.Button", &[], "")?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::element(declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), &[("text", crate::lit!("labels.ok"))], &[], "")?);
    let mut v_port_8 = crate::rt::Lv::of(adapters::element(v_port_6.clone(), &[("onClick", proc_value(p_ColorDialogBase_ColorDialogDialog_lambda_56, vec![v_setFocus.clone()], ""))], &[v_port_7.clone()], "")?);
    return Ok((adapters::element(v_port_5.clone(), &[("open", v_hasFocus.clone()), ("onClose", proc_value(p_ColorDialogBase_ColorDialogDialog_lambda_55, vec![v_setFocus.clone()], ""))], &[v_children.clone(), v_port_8.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorStaticBase_ColorStaticBase_lambda_10 (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorStaticBase_ColorStaticBase_lambda_10(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorStaticBase_ColorStaticBase_lambda_10(bound, a_0)); }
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
    let mut ao_h_format = V::Undef;
    let v_format: &V = bound_lent(bound, 4, &mut ao_h_format);
    let mut v_r_2 = crate::rt::Lv::of(p_transformers_convertColor(&[], &[(match &t_color { Some(r) => r.to_v(), None => g_color.clone() }), v_format.clone()])?);
    let mut v_called_1 = crate::rt::Lv::of((match crate::rt::typed_entry(&v_onChange, 2333217993) { Some((e, b)) => { let t: fn(&[V], &std::rc::Rc<R_ColorStaticBaseColorStaticBase_ScopesTypeData>) -> R = unsafe { std::mem::transmute::<usize, fn(&[V], &std::rc::Rc<R_ColorStaticBaseColorStaticBase_ScopesTypeData>) -> R>(e) }; t(b, &{ let s0 = v_storeKeys.clone(); let s1 = arr(vec![crate::lit!("value")]); let s2 = crate::lit!("set"); let s3 = v_schema.clone(); let s4 = v_required.clone(); let s5 = obj_lit(vec![("value", v_r_2.clone())]); let mut r: R_ColorStaticBaseColorStaticBase_ScopesTypeData = R_ColorStaticBaseColorStaticBase_ScopesTypeData { f_scopes: Some(s1), f_type: Some(s2), f_data: Some(s5), f_storeKeys: Some(s0), f_schema: Some(s3), f_required: Some(s4), order: crate::rt::order_add(&crate::rt::order_empty(), &[3, 0, 1, 4, 5, 2]), ..Default::default() }; std::rc::Rc::new(r) }) } None => (match crate::rt::typed_entry(&v_onChange, 2876370679) { Some((e, b)) => { let t: fn(&[V]) -> R = unsafe { std::mem::transmute::<usize, fn(&[V]) -> R>(e) }; t(b) } None => call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_r_2.clone())]))])], "onChange") }) })?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorStaticBase_ColorStaticBase_lambda_10 (packages/material-color/src/Base/ColorStaticBase/ColorStaticBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorStaticBase/ColorStaticBase.tsx:30#ColorStaticBase_ColorStaticBase_lambda_10
pub fn p_ColorStaticBase_ColorStaticBase_lambda_10(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) && !bound.is_empty() {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_ColorStaticBase_ColorStaticBase_lambda_10(bound, &a_0);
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
    let mut ao_h_format = V::Undef;
    let v_format: &V = if bound.is_empty() { args.get(5).unwrap_or(&ao_undef) } else { bound_lent(bound, 4, &mut ao_h_format) };
    let mut v_r_2 = crate::rt::Lv::of(p_transformers_convertColor(&[], &[v_color.clone(), v_format.clone()])?);
    let mut v_called_1 = crate::rt::Lv::of(call_text(&v_onChange, &[obj_lit(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj_lit(vec![("value", v_r_2.clone())]))])], "onChange")?);
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of transformers_converters_value_lambda_11 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_transformers_converters_value_lambda_11(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_transformers_converters_value_lambda_11(bound, a_0)); }
    let v_color: &V = a_0;
    return Ok(add(&add(&add(&add(&add(&add(&add(&add(&crate::lit!("rgba("), &string_of(&member_lit(&member_lit(v_color, "rgb")?, "r")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "g")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "b")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "a")?)?)?, &crate::lit!(")"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// transformers_converters_value_lambda_11 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:14#transformers_converters_value_lambda_11
pub fn p_transformers_converters_value_lambda_11(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_transformers_converters_value_lambda_11(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&add(&add(&add(&add(&add(&add(&crate::lit!("rgba("), &string_of(&member_lit(&member_lit(v_color, "rgb")?, "r")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "g")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "b")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "a")?)?)?, &crate::lit!(")"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of transformers_converters_value_lambda_12 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_transformers_converters_value_lambda_12(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_transformers_converters_value_lambda_12(bound, a_0)); }
    let v_color: &V = a_0;
    return Ok(add(&add(&add(&add(&add(&add(&crate::lit!("rgb("), &string_of(&member_lit(&member_lit(v_color, "rgb")?, "r")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "g")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "b")?)?)?, &crate::lit!(")"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// transformers_converters_value_lambda_12 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:15#transformers_converters_value_lambda_12
pub fn p_transformers_converters_value_lambda_12(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_transformers_converters_value_lambda_12(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&add(&add(&add(&add(&crate::lit!("rgb("), &string_of(&member_lit(&member_lit(v_color, "rgb")?, "r")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "g")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "b")?)?)?, &crate::lit!(")"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of transformers_converters_value_lambda_13 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_transformers_converters_value_lambda_13(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_transformers_converters_value_lambda_13(bound, a_0)); }
    let v_color: &V = a_0;
    return Ok(upper(&member_lit(v_color, "hex")?)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// transformers_converters_value_lambda_13 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:16#transformers_converters_value_lambda_13
pub fn p_transformers_converters_value_lambda_13(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_transformers_converters_value_lambda_13(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(upper(&member_lit(v_color, "hex")?)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of transformers_converters_value_lambda_14 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_transformers_converters_value_lambda_14(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_transformers_converters_value_lambda_14(bound, a_0)); }
    let v_color: &V = a_0;
    let mut v_t_5 = crate::rt::Lv::undef();
    if (strict_eq(&member_lit(&member_lit(v_color, "rgb")?, "a")?, &n(1.0_f64))) {
        crate::rt::put_v(&mut *v_t_5, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgb"), &[(*v_color).clone()], false, false, "converters.rgb")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// transformers_converters_value_lambda_14 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:18#transformers_converters_value_lambda_14
pub fn p_transformers_converters_value_lambda_14(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_transformers_converters_value_lambda_14(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_color = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    if (strict_eq(&member_lit(&member_lit(v_color, "rgb")?, "a")?, &n(1.0_f64))) {
        crate::rt::put_v(&mut *v_t_5, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgb"), &[(*v_color).clone()], false, false, "converters.rgb")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of transformers_converters_value_lambda_15 (&V) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_transformers_converters_value_lambda_15(bound: &[V], a_0: &V) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_transformers_converters_value_lambda_15(bound, a_0)); }
    let v_color: &V = a_0;
    let mut v_t_5 = crate::rt::Lv::undef();
    if (strict_eq(&member_lit(&member_lit(v_color, "rgb")?, "a")?, &n(1.0_f64))) {
        crate::rt::put_v(&mut *v_t_5, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("hex"), &[(*v_color).clone()], false, false, "converters.hex")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// transformers_converters_value_lambda_15 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:19#transformers_converters_value_lambda_15
pub fn p_transformers_converters_value_lambda_15(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            
            return t_transformers_converters_value_lambda_15(bound, args.get(0).unwrap_or(&V::Undef));
        }
    }
    let v_color = args.get(0).unwrap_or(&V::Undef);
    let mut v_t_5 = crate::rt::Lv::undef();
    if (strict_eq(&member_lit(&member_lit(v_color, "rgb")?, "a")?, &n(1.0_f64))) {
        crate::rt::put_v(&mut *v_t_5, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("hex"), &[(*v_color).clone()], false, false, "converters.hex")?));
    } else {
        crate::rt::put_v(&mut *v_t_5, (method_call(&(p_transformers_converters_value(&[], &[])?), &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?));
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Circle_styles (&std::rc::Rc<R_CircleColorCircle_PaletteCircleSpacing>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Circle_styles(bound: &[V], a_0: &std::rc::Rc<R_CircleColorCircle_PaletteCircleSpacing>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Circle_styles(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_CircleColorCircle_PaletteCircleSpacing>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut t_field_4: Option<std::rc::Rc<R_Circlestyles_BackgroundBoxShadowPaddingTop>> = None;
    let mut g_field_4 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_palette.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "palette")? })));
    let mut v_circleSpacing = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_circleSpacing.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "circleSpacing")? })));
    t_field_4 = Some({ let s0 = member_lit(&member_lit(&*v_palette, "background")?, "paper")?; let s1 = crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px"); let s2 = v_circleSpacing.clone(); let s3 = v_circleSpacing.clone(); let s4 = n(0.0_f64); let s5 = n(0.0_f64); let s6 = crate::lit!("content-box"); let s7 = crate::lit!("center"); let mut r: R_Circlestyles_BackgroundBoxShadowPaddingTop = R_Circlestyles_BackgroundBoxShadowPaddingTop { f_background: Some(s0), f_boxShadow: Some(s1), f_paddingTop: Some(s2), f_paddingLeft: Some(s3), f_marginLeft: Some(s4), f_marginRight: Some(s5), f_boxSizing: Some(s6), f_justifyContent: Some(s7), f_marginTop: None, f_width: None, f_padding: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1, 2, 3, 4, 5, 6, 7]), ..Default::default() }; std::rc::Rc::new(r) });
    return Ok(obj_lit(vec![("default", obj_lit(vec![("card", (match &t_field_4 { Some(r) => r.to_v(), None => g_field_4.clone() }))]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// styles (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:9#styles
pub fn p_Circle_styles(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_CircleColorCircle_PaletteCircleSpacing::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Circle_styles(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_circleSpacing = crate::rt::Lv::of((member_lit(v_arg_0, "circleSpacing")?));
    return Ok(obj_lit(vec![("default", obj_lit(vec![("card", (obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("paddingTop", v_circleSpacing.clone()), ("paddingLeft", v_circleSpacing.clone()), ("marginLeft", n(0.0_f64)), ("marginRight", n(0.0_f64)), ("boxSizing", crate::lit!("content-box")), ("justifyContent", crate::lit!("center"))])))]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Circle_stylesStatic (&std::rc::Rc<R_CircleColorCircleStatic_PaletteCircleSpacing>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Circle_stylesStatic(bound: &[V], a_0: &std::rc::Rc<R_CircleColorCircleStatic_PaletteCircleSpacing>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Circle_stylesStatic(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_CircleColorCircleStatic_PaletteCircleSpacing>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut t_r_4: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_4 = crate::rt::Lv::undef();
    let mut t_r_5: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_5 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_palette.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "palette")? })));
    let mut v_circleSpacing = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_circleSpacing.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "circleSpacing")? })));
    { let x = t_Circle_styles(&[], &{ let s0 = v_palette.clone(); let s1 = v_circleSpacing.clone(); let mut r: R_CircleColorCircle_PaletteCircleSpacing = R_CircleColorCircle_PaletteCircleSpacing { f_palette: Some(s0), f_circleSpacing: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) })?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_4 = Some(r); } None => { t_r_4 = None; *g_r_4 = x; } } }
    { let x = p_mergeStyles_mergeStyles(&[], &[(match &t_r_4 { Some(r) => r.to_v(), None => g_r_4.clone() })].into_iter().chain(spread(&arr(vec![obj_lit(vec![("default", obj_lit(vec![("card", obj_lit(vec![("boxShadow", n(0.0_f64)), ("boxSizing", crate::lit!("border-box"))]))]))])]))).collect::<Vec<V>>())?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_5 = Some(r); } None => { t_r_5 = None; *g_r_5 = x; } } }
    return Ok((match &t_r_5 { Some(r) => r.to_v(), None => g_r_5.clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// stylesStatic (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:42#stylesStatic
pub fn p_Circle_stylesStatic(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_CircleColorCircleStatic_PaletteCircleSpacing::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Circle_stylesStatic(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_circleSpacing = crate::rt::Lv::of((member_lit(v_arg_0, "circleSpacing")?));
    return Ok((p_mergeStyles_mergeStyles(&[], &[(p_Circle_styles(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("circleSpacing", v_circleSpacing.clone())])])?)].into_iter().chain(spread(&arr(vec![obj_lit(vec![("default", obj_lit(vec![("card", obj_lit(vec![("boxShadow", n(0.0_f64)), ("boxSizing", crate::lit!("border-box"))]))]))])]))).collect::<Vec<V>>())?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// chromeStyles (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:14#chromeStyles
pub fn p_Color_chromeStyles(bound: &[V], args: &[V]) -> R {
    let v_palette = args.get(0).unwrap_or(&V::Undef);
    return Ok(obj_lit(vec![("default", obj_lit(vec![("picker", obj_lit(vec![("background", member_lit(&member_lit(v_palette, "background")?, "paper")?)])), ("alpha", obj_lit(vec![("background", crate::lit!("#ffffff"))]))]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesDialog (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:25#stylesDialog
pub fn p_Color_stylesDialog(bound: &[V], args: &[V]) -> R {
    let v_palette = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_1 = crate::rt::Lv::of(p_Color_chromeStyles(&[], &[(*v_palette).clone()])?);
    return Ok((p_mergeStyles_mergeStyles(&[], &[obj_lit(vec![("default", obj_lit(vec![("picker", obj_lit(vec![("boxShadow", crate::lit!("0"))]))]))])].into_iter().chain(spread(&arr(vec![v_r_1.clone()]))).collect::<Vec<V>>())?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesStatic (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:38#stylesStatic
pub fn p_Color_stylesStatic(bound: &[V], args: &[V]) -> R {
    let v_palette = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_1 = crate::rt::Lv::of(p_Color_chromeStyles(&[], &[(*v_palette).clone()])?);
    return Ok((p_mergeStyles_mergeStyles(&[], &[obj_lit(vec![("default", obj_lit(vec![("picker", obj_lit(vec![("boxShadow", crate::lit!("0")), ("width", crate::lit!("100%"))]))]))])].into_iter().chain(spread(&arr(vec![v_r_1.clone()]))).collect::<Vec<V>>())?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Hue_WrappedHuePicker (&std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Hue_WrappedHuePicker(bound: &[V], a_0: &std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Hue_WrappedHuePicker(bound, a_0)); }
    let mut t_p: Option<std::rc::Rc<R_AlphaColorAlpha_ColorPickerErrorContext>> = Some(a_0.clone());
    let mut g_p = crate::rt::Lv::undef();
    let mut t_r_2: Option<std::rc::Rc<R_styleWrapperstyleWrapper_BoxShadowWidthBackground>> = None;
    let mut g_r_2 = crate::rt::Lv::undef();
    { let x = p_styleWrapper_styleWrapper(&[], &[((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?))])?; match R_styleWrapperstyleWrapper_BoxShadowWidthBackground::from_v(&x) { Some(r) => { t_r_2 = Some(r); } None => { t_r_2 = None; *g_r_2 = x; } } }
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::color_port("react-color.value.HuePicker", &[], "")?), merge_list(&[(match &t_p { Some(r) => r.to_v(), None => g_p.clone() })])?], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("style", (match &t_r_2 { Some(r) => r.to_v(), None => g_r_2.clone() }))], &[v_port_4.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// WrappedHuePicker (packages/material-color/src/Hue/Hue.tsx)
/// @origin @ui-schema/material-color@0.0.0/Hue/Hue.tsx:7#WrappedHuePicker
pub fn p_Hue_WrappedHuePicker(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_AlphaColorAlpha_ColorPickerErrorContext::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Hue_WrappedHuePicker(bound, &a_0);
        }
    }
    let v_p = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::of(p_styleWrapper_styleWrapper(&[], &[((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?))])?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::color_port("react-color.value.HuePicker", &[], "")?), merge_list(&[(*v_p).clone()])?], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("style", v_r_2.clone())], &[v_port_4.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// styles (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:10#styles
pub fn p_Sketch_styles(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_called_4 = crate::rt::Lv::of(call_text(&((member_lit(v_arg_0, "spacing")?)), &[n(2.0_f64)], "spacing")?);
    return Ok(obj_lit(vec![("default", obj_lit(vec![("picker", (obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_4.clone())])))]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesDialog (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:36#stylesDialog
pub fn p_Sketch_stylesDialog(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_spacing = crate::rt::Lv::of((member_lit(v_arg_0, "spacing")?));
    return Ok((p_mergeStyles_mergeStyles(&[], &[(p_Sketch_styles(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("spacing", v_spacing.clone())])])?)].into_iter().chain(spread(&arr(vec![obj_lit(vec![("default", obj_lit(vec![("picker", obj_lit(vec![("boxShadow", n(0.0_f64))]))]))])]))).collect::<Vec<V>>())?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesStatic (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:58#stylesStatic
pub fn p_Sketch_stylesStatic(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_spacing = crate::rt::Lv::of((member_lit(v_arg_0, "spacing")?));
    return Ok((p_mergeStyles_mergeStyles(&[], &[(p_Sketch_styles(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("spacing", v_spacing.clone())])])?)].into_iter().chain(spread(&arr(vec![obj_lit(vec![("default", obj_lit(vec![("picker", obj_lit(vec![("boxShadow", n(0.0_f64)), ("boxSizing", crate::lit!("border-box")), ("width", crate::lit!("100%"))]))]))])]))).collect::<Vec<V>>())?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Twitter_styles (&std::rc::Rc<R_TwitterColorTwitter_PaletteValue>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Twitter_styles(bound: &[V], a_0: &std::rc::Rc<R_TwitterColorTwitter_PaletteValue>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Twitter_styles(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_TwitterColorTwitter_PaletteValue>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut t_field_4: Option<std::rc::Rc<R_Circlestyles_CardPickerTriangle>> = None;
    let mut g_field_4 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_palette.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "palette")? })));
    let mut v_value = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "value")? })));
    t_field_4 = Some({ let s0 = obj_lit(vec![("marginTop", n(6.0_f64)), ("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?)]); let s1 = obj_lit(vec![("borderColor", add(&add(&crate::lit!("transparent transparent "), &string_of(&(if (truthy(&*v_value)) { v_value.clone() } else { member_lit(&*v_palette, "divider")? }))?)?, &crate::lit!(" transparent"))?)]); let s2 = obj_lit(vec![("background", crate::lit!("transparent")), ("border", crate::lit!("1px solid transparent")), ("borderRight", n(0.0_f64)), ("marginTop", n(2.0_f64)), ("borderBottomColor", member(&member_lit(&*v_palette, "grey")?, &n(500.0_f64))?)]); let s3 = obj_lit(vec![("background", crate::lit!("transparent")), ("border", crate::lit!("1px solid transparent")), ("borderLeft", n(0.0_f64)), ("borderBottomColor", member(&member_lit(&*v_palette, "grey")?, &n(500.0_f64))?), ("boxShadow", n(0.0_f64))]); let mut r: R_Circlestyles_CardPickerTriangle = R_Circlestyles_CardPickerTriangle { f_card: Some(s0), f_picker: None, f_triangle: Some(s1), f_hash: Some(s2), f_input: Some(s3), f_alpha: None, f_body: None, f_material: None, f_wrap: None, f_compact: None, f_overflow: None, order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 2, 3, 4]), ..Default::default() }; std::rc::Rc::new(r) });
    return Ok(obj_lit(vec![("default", (match &t_field_4 { Some(r) => r.to_v(), None => g_field_4.clone() }))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// styles (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:9#styles
pub fn p_Twitter_styles(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_TwitterColorTwitter_PaletteValue::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Twitter_styles(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    return Ok(obj_lit(vec![("default", (obj_lit(vec![("card", obj_lit(vec![("marginTop", n(6.0_f64)), ("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?)])), ("triangle", obj_lit(vec![("borderColor", add(&add(&crate::lit!("transparent transparent "), &string_of(&(if (truthy(&*v_value)) { v_value.clone() } else { member_lit(&*v_palette, "divider")? }))?)?, &crate::lit!(" transparent"))?)])), ("hash", obj_lit(vec![("background", crate::lit!("transparent")), ("border", crate::lit!("1px solid transparent")), ("borderRight", n(0.0_f64)), ("marginTop", n(2.0_f64)), ("borderBottomColor", member(&member_lit(&*v_palette, "grey")?, &n(500.0_f64))?)])), ("input", obj_lit(vec![("background", crate::lit!("transparent")), ("border", crate::lit!("1px solid transparent")), ("borderLeft", n(0.0_f64)), ("borderBottomColor", member(&member_lit(&*v_palette, "grey")?, &n(500.0_f64))?), ("boxShadow", n(0.0_f64))]))])))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of Twitter_stylesStatic (&std::rc::Rc<R_TwitterColorTwitterStatic_PaletteValue>) -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_Twitter_stylesStatic(bound: &[V], a_0: &std::rc::Rc<R_TwitterColorTwitterStatic_PaletteValue>) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_Twitter_stylesStatic(bound, a_0)); }
    let mut t_arg_0: Option<std::rc::Rc<R_TwitterColorTwitterStatic_PaletteValue>> = Some(a_0.clone());
    let mut g_arg_0 = crate::rt::Lv::undef();
    let mut t_r_4: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_4 = crate::rt::Lv::undef();
    let mut t_r_5: Option<std::rc::Rc<R_Circlestyles_Default>> = None;
    let mut g_r_5 = crate::rt::Lv::undef();
    let mut v_check_1 = crate::rt::Lv::of(destructure(&(match &t_arg_0 { Some(r) => r.to_v(), None => g_arg_0.clone() }), &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_palette.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "palette")? })));
    let mut v_value = crate::rt::Lv::of(((match &t_arg_0 { Some(r) => r.f_value.as_ref().map_or(V::Undef, |x| (*x).clone()), None => member_lit(&*g_arg_0, "value")? })));
    { let x = t_Twitter_styles(&[], &{ let s0 = v_palette.clone(); let s1 = v_value.clone(); let mut r: R_TwitterColorTwitter_PaletteValue = R_TwitterColorTwitter_PaletteValue { f_palette: Some(s0), f_value: Some(s1), order: crate::rt::order_add(&crate::rt::order_empty(), &[0, 1]), ..Default::default() }; std::rc::Rc::new(r) })?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_4 = Some(r); } None => { t_r_4 = None; *g_r_4 = x; } } }
    { let x = p_mergeStyles_mergeStyles(&[], &[(match &t_r_4 { Some(r) => r.to_v(), None => g_r_4.clone() })].into_iter().chain(spread(&arr(vec![obj_lit(vec![("default", obj_lit(vec![("card", obj_lit(vec![("width", crate::lit!("100%")), ("marginTop", n(6.0_f64)), ("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", n(0.0_f64)), ("padding", n(0.0_f64))])), ("body", obj_lit(vec![("padding", n(0.0_f64))]))]))])]))).collect::<Vec<V>>())?; match R_Circlestyles_Default::from_v(&x) { Some(r) => { t_r_5 = Some(r); } None => { t_r_5 = None; *g_r_5 = x; } } }
    return Ok((match &t_r_5 { Some(r) => r.to_v(), None => g_r_5.clone() }));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// stylesStatic (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:51#stylesStatic
pub fn p_Twitter_stylesStatic(bound: &[V], args: &[V]) -> R {
    'typed: {
        if !crate::rt::TRACE.with(|t| t.get()) {
            let Some(a_0) = R_TwitterColorTwitterStatic_PaletteValue::from_v(args.get(0).unwrap_or(&V::Undef)) else { break 'typed; };
            return t_Twitter_stylesStatic(bound, &a_0);
        }
    }
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    return Ok((p_mergeStyles_mergeStyles(&[], &[(p_Twitter_styles(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("value", v_value.clone())])])?)].into_iter().chain(spread(&arr(vec![obj_lit(vec![("default", obj_lit(vec![("card", obj_lit(vec![("width", crate::lit!("100%")), ("marginTop", n(6.0_f64)), ("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", n(0.0_f64)), ("padding", n(0.0_f64))])), ("body", obj_lit(vec![("padding", n(0.0_f64))]))]))])]))).collect::<Vec<V>>())?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorBase_ColorCloser_lambda_51 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorBase_ColorCloser_lambda_51(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorBase_ColorCloser_lambda_51(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setHasFocus = V::Undef;
    let v_setHasFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setHasFocus) };
    return Ok((call_text(&v_setHasFocus, &[V::Bool(false)], "setHasFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorBase_ColorCloser_lambda_51 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:41#ColorBase_ColorCloser_lambda_51
pub fn p_ColorBase_ColorCloser_lambda_51(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setHasFocus = V::Undef;
    let v_setHasFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setHasFocus) };
    return Ok((call_text(&v_setHasFocus, &[V::Bool(false)], "setHasFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorBase_ColorCloser_lambda_52 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorBase_ColorCloser_lambda_52(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorBase_ColorCloser_lambda_52(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setHasFocus = V::Undef;
    let v_setHasFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setHasFocus) };
    return Ok((call_text(&v_setHasFocus, &[V::Bool(false)], "setHasFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorBase_ColorCloser_lambda_52 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:43#ColorBase_ColorCloser_lambda_52
pub fn p_ColorBase_ColorCloser_lambda_52(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setHasFocus = V::Undef;
    let v_setHasFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setHasFocus) };
    return Ok((call_text(&v_setHasFocus, &[V::Bool(false)], "setHasFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorDialogBase_ColorDialogDialog_lambda_55 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorDialogBase_ColorDialogDialog_lambda_55(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorDialogBase_ColorDialogDialog_lambda_55(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setFocus = V::Undef;
    let v_setFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setFocus) };
    return Ok((call_text(&v_setFocus, &[V::Bool(false)], "setFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorDialogBase_ColorDialogDialog_lambda_55 (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:18#ColorDialogBase_ColorDialogDialog_lambda_55
pub fn p_ColorDialogBase_ColorDialogDialog_lambda_55(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setFocus = V::Undef;
    let v_setFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setFocus) };
    return Ok((call_text(&v_setFocus, &[V::Bool(false)], "setFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// typed entry of ColorDialogBase_ColorDialogDialog_lambda_56 () -> R (typed regions)
#[allow(unused_variables, unused_mut)]
pub fn t_ColorDialogBase_ColorDialogDialog_lambda_56(bound: &[V]) -> R {
    if !crate::rt::typed_stack_check() { return crate::rt::typed_on_more_stack(|| t_ColorDialogBase_ColorDialogDialog_lambda_56(bound)); }
    let ao_undef = V::Undef;
    let ao_typed_args = [V::Undef];
    let args: &[V] = &ao_typed_args;
    let mut ao_h_setFocus = V::Undef;
    let v_setFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setFocus) };
    return Ok((call_text(&v_setFocus, &[V::Bool(false)], "setFocus")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}
/// ColorDialogBase_ColorDialogDialog_lambda_56 (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:21#ColorDialogBase_ColorDialogDialog_lambda_56
pub fn p_ColorDialogBase_ColorDialogDialog_lambda_56(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let mut ao_h_setFocus = V::Undef;
    let v_setFocus: &V = if bound.is_empty() { args.get(0).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setFocus) };
    return Ok((call_text(&v_setFocus, &[V::Bool(false)], "setFocus")?));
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
        "Alpha_ColorAlpha" => Some((p_Alpha_ColorAlpha as ProcFn, &["props"])),
        "ColorBase_ColorBase" => Some((p_ColorBase_ColorBase as ProcFn, &["arg_0"])),
        "ColorDialogBase_ColorDialogBase" => Some((p_ColorDialogBase_ColorDialogBase as ProcFn, &["arg_0"])),
        "ColorStaticBase_ColorStaticBase" => Some((p_ColorStaticBase_ColorStaticBase as ProcFn, &["arg_0"])),
        "restrictColors_restrictColors" => Some((p_restrictColors_restrictColors as ProcFn, &["pickerProps", "schema", "nestedArray"])),
        "transformers_converters_value" => Some((p_transformers_converters_value as ProcFn, &[])),
        "transformers_convertColor" => Some((p_transformers_convertColor as ProcFn, &["color", "format"])),
        "Block_ColorBlock" => Some((p_Block_ColorBlock as ProcFn, &["arg_0"])),
        "Circle_ColorCircle" => Some((p_Circle_ColorCircle as ProcFn, &["arg_0"])),
        "Circle_ColorCircleStatic" => Some((p_Circle_ColorCircleStatic as ProcFn, &["arg_0"])),
        "Color_Color" => Some((p_Color_Color as ProcFn, &["props"])),
        "Color_ColorDialog" => Some((p_Color_ColorDialog as ProcFn, &["props"])),
        "Color_ColorStatic" => Some((p_Color_ColorStatic as ProcFn, &["props"])),
        "Compact_ColorCompact" => Some((p_Compact_ColorCompact as ProcFn, &["props"])),
        "Hue_ColorHue" => Some((p_Hue_ColorHue as ProcFn, &["props"])),
        "Material_ColorMaterial" => Some((p_Material_ColorMaterial as ProcFn, &["props"])),
        "mergeStyles_mergeStyles" => Some((p_mergeStyles_mergeStyles as ProcFn, &["style", "styles"])),
        "Sketch_ColorSketch" => Some((p_Sketch_ColorSketch as ProcFn, &["props"])),
        "Sketch_ColorSketchDialog" => Some((p_Sketch_ColorSketchDialog as ProcFn, &["props"])),
        "Sketch_ColorSketchStatic" => Some((p_Sketch_ColorSketchStatic as ProcFn, &["props"])),
        "Slider_ColorSlider" => Some((p_Slider_ColorSlider as ProcFn, &["props"])),
        "Slider_ColorSliderStatic" => Some((p_Slider_ColorSliderStatic as ProcFn, &["props"])),
        "Swatches_ColorSwatches" => Some((p_Swatches_ColorSwatches as ProcFn, &["props"])),
        "Twitter_ColorTwitter" => Some((p_Twitter_ColorTwitter as ProcFn, &["props"])),
        "Twitter_ColorTwitterStatic" => Some((p_Twitter_ColorTwitterStatic as ProcFn, &["props"])),
        "styleWrapper_styleWrapper" => Some((p_styleWrapper_styleWrapper as ProcFn, &["arg_0"])),
        "Alpha_WrappedAlphaPicker" => Some((p_Alpha_WrappedAlphaPicker as ProcFn, &["p"])),
        "ColorBase_PickerPosition" => Some((p_ColorBase_PickerPosition as ProcFn, &["arg_0"])),
        "ColorBase_ColorCloser" => Some((p_ColorBase_ColorCloser as ProcFn, &["arg_0"])),
        "ColorBase_ColorBase_lambda_7" => Some((p_ColorBase_ColorBase_lambda_7 as ProcFn, &["setHasFocus"])),
        "ColorBase_ColorBase_lambda_8" => Some((p_ColorBase_ColorBase_lambda_8 as ProcFn, &["color", "e", "setInputType", "onChange", "storeKeys", "schema", "required", "format"])),
        "ColorBase_ColorBase_lambda_9" => Some((p_ColorBase_ColorBase_lambda_9 as ProcFn, &["inputType", "setInputType", "refocus", "inputRef"])),
        "ColorDialogBase_ColorDialogDialog" => Some((p_ColorDialogBase_ColorDialogDialog as ProcFn, &["arg_0"])),
        "ColorStaticBase_ColorStaticBase_lambda_10" => Some((p_ColorStaticBase_ColorStaticBase_lambda_10 as ProcFn, &["color", "onChange", "storeKeys", "schema", "required", "format"])),
        "transformers_converters_value_lambda_11" => Some((p_transformers_converters_value_lambda_11 as ProcFn, &["color"])),
        "transformers_converters_value_lambda_12" => Some((p_transformers_converters_value_lambda_12 as ProcFn, &["color"])),
        "transformers_converters_value_lambda_13" => Some((p_transformers_converters_value_lambda_13 as ProcFn, &["color"])),
        "transformers_converters_value_lambda_14" => Some((p_transformers_converters_value_lambda_14 as ProcFn, &["color"])),
        "transformers_converters_value_lambda_15" => Some((p_transformers_converters_value_lambda_15 as ProcFn, &["color"])),
        "Circle_styles" => Some((p_Circle_styles as ProcFn, &["arg_0"])),
        "Circle_stylesStatic" => Some((p_Circle_stylesStatic as ProcFn, &["arg_0"])),
        "Color_chromeStyles" => Some((p_Color_chromeStyles as ProcFn, &["palette"])),
        "Color_stylesDialog" => Some((p_Color_stylesDialog as ProcFn, &["palette"])),
        "Color_stylesStatic" => Some((p_Color_stylesStatic as ProcFn, &["palette"])),
        "Hue_WrappedHuePicker" => Some((p_Hue_WrappedHuePicker as ProcFn, &["p"])),
        "Sketch_styles" => Some((p_Sketch_styles as ProcFn, &["arg_0"])),
        "Sketch_stylesDialog" => Some((p_Sketch_stylesDialog as ProcFn, &["arg_0"])),
        "Sketch_stylesStatic" => Some((p_Sketch_stylesStatic as ProcFn, &["arg_0"])),
        "Twitter_styles" => Some((p_Twitter_styles as ProcFn, &["arg_0"])),
        "Twitter_stylesStatic" => Some((p_Twitter_stylesStatic as ProcFn, &["arg_0"])),
        "ColorBase_ColorCloser_lambda_51" => Some((p_ColorBase_ColorCloser_lambda_51 as ProcFn, &["setHasFocus"])),
        "ColorBase_ColorCloser_lambda_52" => Some((p_ColorBase_ColorCloser_lambda_52 as ProcFn, &["setHasFocus"])),
        "ColorDialogBase_ColorDialogDialog_lambda_55" => Some((p_ColorDialogBase_ColorDialogDialog_lambda_55 as ProcFn, &["setFocus"])),
        "ColorDialogBase_ColorDialogDialog_lambda_56" => Some((p_ColorDialogBase_ColorDialogDialog_lambda_56 as ProcFn, &["setFocus"])),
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
