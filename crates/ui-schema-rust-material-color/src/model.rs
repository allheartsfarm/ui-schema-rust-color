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

/// ColorAlpha (packages/material-color/src/Alpha/Alpha.tsx)
/// @origin @ui-schema/material-color@0.0.0/Alpha/Alpha.tsx:16#ColorAlpha
pub fn p_Alpha_ColorAlpha(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", declared_value(proc_value(p_Alpha_WrappedAlphaPicker, vec![], "WrappedAlphaPicker"), p_Alpha_WrappedAlphaPicker as ProcFn))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorBase (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:52#ColorBase
pub fn p_ColorBase_ColorBase(bound: &[V], args: &[V]) -> R {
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
    let mut v_PickerWrapper = crate::rt::Lv::of((if (truthy(&*v_PickerContainer)) { v_PickerContainer.clone() } else { declared_value(proc_value(p_ColorBase_PickerPosition, vec![], "PickerPosition"), p_ColorBase_PickerPosition as ProcFn) }));
    let mut v_port_40 = crate::rt::Lv::of(adapters::group(&[]) /* node.group */?);
    if (truthy(&*v_hasFocus)) {
        crate::rt::put_v(&mut *v_t_42, (adapters::element(declared_value(proc_value(p_ColorBase_ColorCloser, vec![], "ColorCloser"), p_ColorBase_ColorCloser as ProcFn), &[("setHasFocus", v_setHasFocus.clone())], &[], "")?));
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
        crate::rt::put_v(&mut *v_t_51, (adapters::element(declared_value(proc_value(p_ColorBase_ColorCloser, vec![], "ColorCloser"), p_ColorBase_ColorCloser as ProcFn), &[("setHasFocus", v_setHasFocus.clone())], &[], "")?));
    } else {
        crate::rt::put_v(&mut *v_t_51, V::Null);
    }
    return Ok((adapters::port("framework.element", &[v_port_40.clone(), V::Null, v_t_42.clone(), v_port_43.clone(), v_t_49.clone(), v_t_51.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorDialogBase (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:25#ColorDialogBase
pub fn p_ColorDialogBase_ColorDialogBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("ColorPicker"), &V::Null)?);
    let mut v_ColorPicker = crate::rt::Lv::of((member_lit(v_arg_0, "ColorPicker")?));
    let mut v_PickerContainer = crate::rt::Lv::of((member_lit(v_arg_0, "PickerContainer")?));
    let mut v_CustomDialog = crate::rt::Lv::of((member_lit(v_arg_0, "CustomDialog")?));
    let mut v_props = crate::rt::Lv::of((adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("ColorPicker"), crate::lit!("PickerContainer"), crate::lit!("CustomDialog")])], "")?));
    let mut v_t_6 = crate::rt::Lv::of((if (truthy(&*v_PickerContainer)) { v_PickerContainer.clone() } else { v_CustomDialog.clone() }));
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("PickerContainer", (if (truthy(&*v_t_6)) { v_t_6.clone() } else { declared_value(proc_value(p_ColorDialogBase_ColorDialogDialog, vec![], "ColorDialogDialog"), p_ColorDialogBase_ColorDialogDialog as ProcFn) })), ("ColorPicker", v_ColorPicker.clone()), ("refocus", V::Bool(false))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorStaticBase (packages/material-color/src/Base/ColorStaticBase/ColorStaticBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorStaticBase/ColorStaticBase.tsx:12#ColorStaticBase
pub fn p_ColorStaticBase_ColorStaticBase(bound: &[V], args: &[V]) -> R {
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
    let mut v_prop_12 = crate::rt::Lv::of(proc_value(p_ColorStaticBase_ColorStaticBase_lambda_10, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_format.clone()], ""));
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
        let _ = put(&v_app, &crate::lit!("transformers_converters_value"), obj_lit(vec![("rgba", proc_value(p_transformers_converters_value_lambda_11, vec![], "rgba")), ("rgb", proc_value(p_transformers_converters_value_lambda_12, vec![], "rgb")), ("hex", proc_value(p_transformers_converters_value_lambda_13, vec![], "hex")), ("rgba_rgb", proc_value(p_transformers_converters_value_lambda_14, vec![], "rgba_rgb")), ("rgba_hex", proc_value(p_transformers_converters_value_lambda_15, vec![], "rgba_hex"))])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("transformers_converters_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// convertColor (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:22#convertColor
pub fn p_transformers_convertColor(bound: &[V], args: &[V]) -> R {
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

/// ColorBlock (packages/material-color/src/Block/Block.tsx)
/// @origin @ui-schema/material-color@0.0.0/Block/Block.tsx:7#ColorBlock
pub fn p_Block_ColorBlock(bound: &[V], args: &[V]) -> R {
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
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("styles", v_styles.clone()), ("ColorPicker", v_port_12.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorCircle (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:29#ColorCircle
pub fn p_Circle_ColorCircle(bound: &[V], args: &[V]) -> R {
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
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[v_props.clone()], vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorCircleStatic (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:56#ColorCircleStatic
pub fn p_Circle_ColorCircleStatic(bound: &[V], args: &[V]) -> R {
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
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[v_props.clone()], vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", obj_lit(vec![("width", crate::lit!("100%")), ("circleSize", v_circleSize.clone())]))])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Color (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:9#Color
pub fn p_Color_Color(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    let mut v_r_5 = crate::rt::Lv::of(p_Color_chromeStyles(&[], &[v_palette.clone()])?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorDialog (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:33#ColorDialog
pub fn p_Color_ColorDialog(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    let mut v_r_5 = crate::rt::Lv::of(p_Color_stylesDialog(&[], &[v_palette.clone()])?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), p_ColorDialogBase_ColorDialogBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorStatic (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:47#ColorStatic
pub fn p_Color_ColorStatic(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.ChromePicker", &[], "")?);
    let mut v_r_5 = crate::rt::Lv::of(p_Color_stylesStatic(&[], &[v_palette.clone()])?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorCompact (packages/material-color/src/Compact/Compact.tsx)
/// @origin @ui-schema/material-color@0.0.0/Compact/Compact.tsx:7#ColorCompact
pub fn p_Compact_ColorCompact(bound: &[V], args: &[V]) -> R {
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
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_styles.clone()), ("ColorPicker", v_port_9.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorHue (packages/material-color/src/Hue/Hue.tsx)
/// @origin @ui-schema/material-color@0.0.0/Hue/Hue.tsx:12#ColorHue
pub fn p_Hue_ColorHue(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("picker", obj_lit(vec![("width", crate::lit!("100%"))]))]))]));
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", declared_value(proc_value(p_Hue_WrappedHuePicker, vec![], "WrappedHuePicker"), p_Hue_WrappedHuePicker as ProcFn)), ("styles", v_styles.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorMaterial (packages/material-color/src/Material/Material.tsx)
/// @origin @ui-schema/material-color@0.0.0/Material/Material.tsx:6#ColorMaterial
pub fn p_Material_ColorMaterial(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("material", obj_lit(vec![("background", member_lit(&member_lit(&((member_lit(&*v_port_1, "palette")?)), "background")?, "paper")?), ("width", n(160.0_f64)), ("height", n(130.0_f64))]))]))]));
    let mut v_port_4 = crate::rt::Lv::of(adapters::color_port("react-color.value.MaterialPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_4.clone()), ("styles", v_styles.clone())])?], "")?));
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

/// ColorSketch (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:21#ColorSketch
pub fn p_Sketch_ColorSketch(bound: &[V], args: &[V]) -> R {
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
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_r_7.clone()), ("ColorPicker", v_port_8.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSketchDialog (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:44#ColorSketchDialog
pub fn p_Sketch_ColorSketchDialog(bound: &[V], args: &[V]) -> R {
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
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), p_ColorDialogBase_ColorDialogBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_7.clone()), ("styles", v_r_8.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSketchStatic (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:70#ColorSketchStatic
pub fn p_Sketch_ColorSketchStatic(bound: &[V], args: &[V]) -> R {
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
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSlider (packages/material-color/src/Slider/Slider.tsx)
/// @origin @ui-schema/material-color@0.0.0/Slider/Slider.tsx:7#ColorSlider
pub fn p_Slider_ColorSlider(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_called_5 = crate::rt::Lv::of(call_text(&((member_lit(&*v_port_1, "spacing")?)), &[n(2.0_f64)], "spacing")?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("wrap", (obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_5.clone())])))]))]));
    let mut v_port_7 = crate::rt::Lv::of(adapters::color_port("react-color.value.SliderPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_7.clone()), ("styles", v_styles.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSliderStatic (packages/material-color/src/Slider/Slider.tsx)
/// @origin @ui-schema/material-color@0.0.0/Slider/Slider.tsx:22#ColorSliderStatic
pub fn p_Slider_ColorSliderStatic(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_called_5 = crate::rt::Lv::of(call_text(&((member_lit(&*v_port_1, "spacing")?)), &[n(1.0_f64)], "spacing")?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("wrap", obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", n(0.0_f64)), ("width", crate::lit!("100%")), ("padding", add(&*v_called_5, &crate::lit!(" 0 0 0"))?)]))]))]));
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.SliderPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("ColorPicker", v_port_6.clone()), ("styles", v_styles.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSwatches (packages/material-color/src/Swatches/Swatches.tsx)
/// @origin @ui-schema/material-color@0.0.0/Swatches/Swatches.tsx:7#ColorSwatches
pub fn p_Swatches_ColorSwatches(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_styles = crate::rt::Lv::of(obj_lit(vec![("default", obj_lit(vec![("overflow", obj_lit(vec![("background", member_lit(&member_lit(&((member_lit(&*v_port_1, "palette")?)), "background")?, "paper")?)]))]))]));
    let mut v_t_4 = crate::rt::Lv::of(member_lit(v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { obj(vec![]) }));
    let mut v_r_5 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(v_props, "schema")?, V::Bool(true)])?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.SwatchesPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_styles.clone()), ("ColorPicker", v_port_6.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorTwitter (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:38#ColorTwitter
pub fn p_Twitter_ColorTwitter(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_t_4 = crate::rt::Lv::of(member_lit(v_props, "pickerProps")?);
    let mut v_pickerProps = crate::rt::Lv::of((if (truthy(&*v_t_4)) { v_t_4.clone() } else { obj(vec![]) }));
    let mut v_r_5 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(v_props, "schema")?, V::Undef])?);
    let mut v_r_6 = crate::rt::Lv::of(p_Twitter_styles(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("value", member_lit(v_props, "value")?)])])?);
    let mut v_port_7 = crate::rt::Lv::of(adapters::color_port("react-color.value.TwitterPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_r_6.clone()), ("ColorPicker", v_port_7.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorTwitterStatic (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:66#ColorTwitterStatic
pub fn p_Twitter_ColorTwitterStatic(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?);
    let mut v_check_2 = crate::rt::Lv::of(destructure(&*v_port_1, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(&*v_port_1, "palette")?));
    let mut v_pickerProps = crate::rt::Lv::of(obj_lit(vec![("triangle", crate::lit!("hide"))]));
    let mut v_r_4 = crate::rt::Lv::of(p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member_lit(v_props, "schema")?, V::Undef])?);
    let mut v_r_5 = crate::rt::Lv::of(p_Twitter_stylesStatic(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("value", member_lit(v_props, "value")?)])])?);
    let mut v_port_6 = crate::rt::Lv::of(adapters::color_port("react-color.value.TwitterPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_then(&[(*v_props).clone()], vec![("styles", v_r_5.clone()), ("ColorPicker", v_port_6.clone()), ("pickerProps", v_pickerProps.clone())])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// styleWrapper (packages/material-color/src/styleWrapper/styleWrapper.tsx)
/// @origin @ui-schema/material-color@0.0.0/styleWrapper/styleWrapper.tsx:4#styleWrapper
pub fn p_styleWrapper_styleWrapper(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_called_4 = crate::rt::Lv::of(call_text(&((member_lit(v_arg_0, "spacing")?)), &[n(2.0_f64)], "spacing")?);
    return Ok(obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WrappedAlphaPicker (packages/material-color/src/Alpha/Alpha.tsx)
/// @origin @ui-schema/material-color@0.0.0/Alpha/Alpha.tsx:7#WrappedAlphaPicker
pub fn p_Alpha_WrappedAlphaPicker(bound: &[V], args: &[V]) -> R {
    let v_p = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_2 = crate::rt::Lv::of(p_styleWrapper_styleWrapper(&[], &[((adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?))])?);
    let mut v_port_4 = crate::rt::Lv::of(adapters::port("framework.element", &[(adapters::color_port("react-color.value.AlphaPicker", &[], "")?), merge_then(&[(*v_p).clone()], vec![("width", crate::lit!("100%"))])?], "")?);
    let mut v_port_5 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("background", crate::lit!("#ffffff")), ("borderRadius", n(3.0_f64))]))], &[v_port_4.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("style", v_r_2.clone())], &[v_port_5.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// PickerPosition (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:46#PickerPosition
pub fn p_ColorBase_PickerPosition(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("children"), &V::Null)?);
    let mut v_children = crate::rt::Lv::of((member_lit(v_arg_0, "children")?));
    let mut v_port_3 = crate::rt::Lv::of(adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("position", crate::lit!("absolute")), ("zIndex", n(2.0_f64))]))], &[v_children.clone()], "")?);
    return Ok((adapters::element(crate::lit!("div"), &[("style", obj_lit(vec![("position", crate::lit!("relative"))]))], &[v_port_3.clone()], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorCloser (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:36#ColorCloser
pub fn p_ColorBase_ColorCloser(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("setHasFocus"), &V::Null)?);
    let mut v_setHasFocus = crate::rt::Lv::of((member_lit(v_arg_0, "setHasFocus")?));
    return Ok((adapters::element(crate::lit!("button"), &[("style", obj_lit(vec![("position", crate::lit!("fixed")), ("width", crate::lit!("100%")), ("inset", n(0.0_f64)), ("border", n(0.0_f64)), ("zIndex", n(1.0_f64)), ("background", n(0.0_f64))])), ("aria-label", crate::lit!("Close Color Picker")), ("title", crate::lit!("Close Color Picker")), ("onClick", proc_value(p_ColorBase_ColorCloser_lambda_51, vec![v_setHasFocus.clone()], "")), ("onBlur", proc_value(p_ColorBase_ColorCloser_lambda_52, vec![v_setHasFocus.clone()], ""))], &[], "")?));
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

/// ColorDialogDialog (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:17#ColorDialogDialog
pub fn p_ColorDialogBase_ColorDialogDialog(bound: &[V], args: &[V]) -> R {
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

/// ColorStaticBase_ColorStaticBase_lambda_10 (packages/material-color/src/Base/ColorStaticBase/ColorStaticBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorStaticBase/ColorStaticBase.tsx:30#ColorStaticBase_ColorStaticBase_lambda_10
pub fn p_ColorStaticBase_ColorStaticBase_lambda_10(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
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

/// transformers_converters_value_lambda_11 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:14#transformers_converters_value_lambda_11
pub fn p_transformers_converters_value_lambda_11(bound: &[V], args: &[V]) -> R {
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&add(&add(&add(&add(&add(&add(&crate::lit!("rgba("), &string_of(&member_lit(&member_lit(v_color, "rgb")?, "r")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "g")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "b")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "a")?)?)?, &crate::lit!(")"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformers_converters_value_lambda_12 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:15#transformers_converters_value_lambda_12
pub fn p_transformers_converters_value_lambda_12(bound: &[V], args: &[V]) -> R {
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&add(&add(&add(&add(&crate::lit!("rgb("), &string_of(&member_lit(&member_lit(v_color, "rgb")?, "r")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "g")?)?)?, &crate::lit!(", "))?, &string_of(&member_lit(&member_lit(v_color, "rgb")?, "b")?)?)?, &crate::lit!(")"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformers_converters_value_lambda_13 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:16#transformers_converters_value_lambda_13
pub fn p_transformers_converters_value_lambda_13(bound: &[V], args: &[V]) -> R {
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(upper(&member_lit(v_color, "hex")?)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformers_converters_value_lambda_14 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:18#transformers_converters_value_lambda_14
pub fn p_transformers_converters_value_lambda_14(bound: &[V], args: &[V]) -> R {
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

/// transformers_converters_value_lambda_15 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:19#transformers_converters_value_lambda_15
pub fn p_transformers_converters_value_lambda_15(bound: &[V], args: &[V]) -> R {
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

/// styles (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:9#styles
pub fn p_Circle_styles(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_circleSpacing = crate::rt::Lv::of((member_lit(v_arg_0, "circleSpacing")?));
    return Ok(obj_lit(vec![("default", obj_lit(vec![("card", (obj_lit(vec![("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("paddingTop", v_circleSpacing.clone()), ("paddingLeft", v_circleSpacing.clone()), ("marginLeft", n(0.0_f64)), ("marginRight", n(0.0_f64)), ("boxSizing", crate::lit!("content-box")), ("justifyContent", crate::lit!("center"))])))]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesStatic (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:42#stylesStatic
pub fn p_Circle_stylesStatic(bound: &[V], args: &[V]) -> R {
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

/// WrappedHuePicker (packages/material-color/src/Hue/Hue.tsx)
/// @origin @ui-schema/material-color@0.0.0/Hue/Hue.tsx:7#WrappedHuePicker
pub fn p_Hue_WrappedHuePicker(bound: &[V], args: &[V]) -> R {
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

/// styles (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:9#styles
pub fn p_Twitter_styles(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    return Ok(obj_lit(vec![("default", (obj_lit(vec![("card", obj_lit(vec![("marginTop", n(6.0_f64)), ("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?)])), ("triangle", obj_lit(vec![("borderColor", add(&add(&crate::lit!("transparent transparent "), &string_of(&(if (truthy(&*v_value)) { v_value.clone() } else { member_lit(&*v_palette, "divider")? }))?)?, &crate::lit!(" transparent"))?)])), ("hash", obj_lit(vec![("background", crate::lit!("transparent")), ("border", crate::lit!("1px solid transparent")), ("borderRight", n(0.0_f64)), ("marginTop", n(2.0_f64)), ("borderBottomColor", member(&member_lit(&*v_palette, "grey")?, &n(500.0_f64))?)])), ("input", obj_lit(vec![("background", crate::lit!("transparent")), ("border", crate::lit!("1px solid transparent")), ("borderLeft", n(0.0_f64)), ("borderBottomColor", member(&member_lit(&*v_palette, "grey")?, &n(500.0_f64))?), ("boxShadow", n(0.0_f64))]))])))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesStatic (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:51#stylesStatic
pub fn p_Twitter_stylesStatic(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1 = crate::rt::Lv::of(destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?);
    let mut v_palette = crate::rt::Lv::of((member_lit(v_arg_0, "palette")?));
    let mut v_value = crate::rt::Lv::of((member_lit(v_arg_0, "value")?));
    return Ok((p_mergeStyles_mergeStyles(&[], &[(p_Twitter_styles(&[], &[obj_lit(vec![("palette", v_palette.clone()), ("value", v_value.clone())])])?)].into_iter().chain(spread(&arr(vec![obj_lit(vec![("default", obj_lit(vec![("card", obj_lit(vec![("width", crate::lit!("100%")), ("marginTop", n(6.0_f64)), ("background", member_lit(&member_lit(&*v_palette, "background")?, "paper")?), ("boxShadow", n(0.0_f64)), ("padding", n(0.0_f64))])), ("body", obj_lit(vec![("padding", n(0.0_f64))]))]))])]))).collect::<Vec<V>>())?));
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
