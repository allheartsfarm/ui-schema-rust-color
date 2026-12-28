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
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", declared_value(proc_value(p_Alpha_WrappedAlphaPicker, vec![], "WrappedAlphaPicker"), p_Alpha_WrappedAlphaPicker as ProcFn))])]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorBase (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:52#ColorBase
pub fn p_ColorBase_ColorBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_PickerContainer: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_ColorPicker: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_customStyles: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_refocus: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_forceIcon: V = V::Undef;
    let mut v_part_12: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_inputRef: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_done_17: V = V::Undef;
    let mut v_part_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_hasFocus: V = V::Undef;
    let mut v_part_20: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_setHasFocus: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_port_23: V = V::Undef;
    let mut v_port_24: V = V::Undef;
    let mut v_done_25: V = V::Undef;
    let mut v_part_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_inputType: V = V::Undef;
    let mut v_part_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_setInputType: V = V::Undef;
    let mut v_port_30: V = V::Undef;
    let mut v_stringValue: V = V::Undef;
    let mut v_t_31: V = V::Undef;
    let mut v_t_33: V = V::Undef;
    let mut v_called_32: V = V::Undef;
    let mut v_port_34: V = V::Undef;
    let mut v_port_35: V = V::Undef;
    let mut v_port_36: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_t_38: V = V::Undef;
    let mut v_InputProps: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_called_39: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_PickerWrapper: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_port_41: V = V::Undef;
    let mut v_t_42: V = V::Undef;
    let mut v_port_43: V = V::Undef;
    let mut v_called_44: V = V::Undef;
    let mut v_prop_45: V = V::Undef;
    let mut v_prop_46: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_port_48: V = V::Undef;
    let mut v_t_49: V = V::Undef;
    let mut v_port_50: V = V::Undef;
    let mut v_t_51: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("PickerContainer"))?;
    v_PickerContainer = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("ColorPicker"))?;
    v_ColorPicker = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("styles"))?;
    if truthy(&is_undefined(&v_part_9)) {
        v_part_9 = obj(vec![]);
    }
    v_customStyles = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("refocus"))?;
    if truthy(&is_undefined(&v_part_10)) {
        v_part_10 = V::Bool(true);
    }
    v_refocus = v_part_10.clone();
    v_part_11 = member(v_arg_0, &crate::lit!("forceIcon"))?;
    if truthy(&is_undefined(&v_part_11)) {
        v_part_11 = V::Bool(false);
    }
    v_forceIcon = v_part_11.clone();
    v_part_12 = member(v_arg_0, &crate::lit!("pickerProps"))?;
    if truthy(&is_undefined(&v_part_12)) {
        v_part_12 = obj(vec![]);
    }
    v_pickerProps = v_part_12.clone();
    v_port_13 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("storeKeys"), crate::lit!("schema"), crate::lit!("value"), crate::lit!("onChange"), crate::lit!("required"), crate::lit!("PickerContainer"), crate::lit!("ColorPicker"), crate::lit!("styles"), crate::lit!("refocus"), crate::lit!("forceIcon"), crate::lit!("pickerProps")])], "")?;
    v_props = v_port_13.clone();
    v_port_14 = adapters::port("react.useRef", &[V::Null], "React.useRef")?;
    v_inputRef = v_port_14.clone();
    v_port_15 = or_not_iterable(adapters::port("react.useState", &[V::Bool(false)], "React.useState"))?;
    v_port_16 = adapters::port("js.iterator", &[v_port_15.clone()], "")?;
    v_done_17 = V::Bool(false);
    v_part_18 = V::Undef;
    if truthy(&not(&v_done_17)) {
        v_port_19 = adapters::port("js.next", &[v_port_16.clone()], "")?;
        if truthy(&member(&v_port_19, &crate::lit!("done"))?) {
            v_done_17 = V::Bool(true);
        } else {
            v_part_18 = member(&v_port_19, &crate::lit!("value"))?;
        }
    }
    v_hasFocus = v_part_18.clone();
    v_part_20 = V::Undef;
    if truthy(&not(&v_done_17)) {
        v_port_21 = adapters::port("js.next", &[v_port_16.clone()], "")?;
        if truthy(&member(&v_port_21, &crate::lit!("done"))?) {
            v_done_17 = V::Bool(true);
        } else {
            v_part_20 = member(&v_port_21, &crate::lit!("value"))?;
        }
    }
    v_setHasFocus = v_part_20.clone();
    if truthy(&not(&v_done_17)) {
        v_port_22 = adapters::port("js.iteratorClose", &[v_port_16.clone()], "")?;
    }
    v_port_23 = or_not_iterable(adapters::port("react.useState", &[crate::lit!("")], "React.useState"))?;
    v_port_24 = adapters::port("js.iterator", &[v_port_23.clone()], "")?;
    v_done_25 = V::Bool(false);
    v_part_26 = V::Undef;
    if truthy(&not(&v_done_25)) {
        v_port_27 = adapters::port("js.next", &[v_port_24.clone()], "")?;
        if truthy(&member(&v_port_27, &crate::lit!("done"))?) {
            v_done_25 = V::Bool(true);
        } else {
            v_part_26 = member(&v_port_27, &crate::lit!("value"))?;
        }
    }
    v_inputType = v_part_26.clone();
    v_part_28 = V::Undef;
    if truthy(&not(&v_done_25)) {
        v_port_29 = adapters::port("js.next", &[v_port_24.clone()], "")?;
        if truthy(&member(&v_port_29, &crate::lit!("done"))?) {
            v_done_25 = V::Bool(true);
        } else {
            v_part_28 = member(&v_port_29, &crate::lit!("value"))?;
        }
    }
    v_setInputType = v_part_28.clone();
    if truthy(&not(&v_done_25)) {
        v_port_30 = adapters::port("js.iteratorClose", &[v_port_24.clone()], "")?;
    }
    v_stringValue = (if truthy(&V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string")))) { v_value.clone() } else { V::Undef });
    v_t_31 = (if truthy(&V::Bool(truthy(&v_hasFocus))) { v_hasFocus.clone() } else { v_value.clone() });
    v_t_33 = (if truthy(&V::Bool(truthy(&v_t_31))) { v_t_31.clone() } else { v_forceIcon.clone() });
    if truthy(&not(&V::Bool(truthy(&v_t_33)))) {
        v_called_32 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("iconOn")])], false, false, "schema.getIn")?;
        v_t_33 = v_called_32.clone();
    }
    if truthy(&V::Bool(truthy(&v_t_33))) {
        v_port_34 = adapters::port("@mui/material/InputAdornment.value.InputAdornment", &[], "")?;
        v_port_35 = adapters::port("@mui/icons-material/Palette.value.Palette", &[], "")?;
        v_port_36 = adapters::port("framework.element", &[v_port_35.clone(), obj(vec![("style", obj(vec![("fill", v_stringValue.clone())]))])], "")?;
        v_port_37 = adapters::port("framework.element", &[v_port_34.clone(), obj(vec![("position", crate::lit!("start")), ("style", obj(vec![("cursor", crate::lit!("pointer"))]))]), v_port_36.clone()], "")?;
        v_t_38 = obj(vec![("startAdornment", v_port_37.clone())]);
    } else {
        v_t_38 = obj(vec![]);
    }
    v_InputProps = v_t_38.clone();
    v_styles = v_customStyles.clone();
    v_called_39 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?;
    v_format = v_called_39.clone();
    v_PickerWrapper = (if truthy(&V::Bool(truthy(&v_PickerContainer))) { v_PickerContainer.clone() } else { declared_value(proc_value(p_ColorBase_PickerPosition, vec![], "PickerPosition"), p_ColorBase_PickerPosition as ProcFn) });
    v_port_40 = adapters::port("react.value.Fragment", &[], "")?;
    if truthy(&V::Bool(truthy(&v_hasFocus))) {
        v_port_41 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorCloser, vec![], "ColorCloser"), p_ColorBase_ColorCloser as ProcFn), obj(vec![("setHasFocus", v_setHasFocus.clone())])], "")?;
        v_t_42 = v_port_41.clone();
    } else {
        v_t_42 = V::Null;
    }
    v_port_43 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Widgets_TextField_TextField_StringRenderer, vec![], "StringRenderer"), p_ds_material_src_Widgets_TextField_TextField_StringRenderer as ProcFn), merge_maps(&arr(vec![obj(vec![("schema", v_schema.clone()), ("value", v_stringValue.clone()), ("onChange", v_onChange.clone()), ("storeKeys", v_storeKeys.clone()), ("inputRef", v_inputRef.clone()), ("required", v_required.clone()), ("onClick", proc_value(p_ColorBase_ColorBase_lambda_7, vec![v_setHasFocus.clone()], "")), ("InputProps", v_InputProps.clone())]), v_props.clone()]))?], "")?;
    if truthy(&V::Bool(truthy(&v_hasFocus))) {
        v_called_44 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("alpha")])], false, false, "schema.getIn")?;
        v_prop_45 = proc_value(p_ColorBase_ColorBase_lambda_8, vec![v_setInputType.clone(), v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_format.clone()], "");
        v_prop_46 = proc_value(p_ColorBase_ColorBase_lambda_9, vec![v_inputType.clone(), v_setInputType.clone(), v_refocus.clone(), v_inputRef.clone()], "");
        v_port_47 = adapters::port("framework.element", &[v_ColorPicker.clone(), merge_maps(&arr(vec![obj(vec![("color", (if truthy(&V::Bool(truthy(&v_stringValue))) { v_stringValue.clone() } else { crate::lit!("") })), ("disableAlpha", { let t = { let t = V::Bool(!strict_eq(&v_called_44, &V::Bool(true))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_format, &crate::lit!("hex"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_format, &crate::lit!("rgb"))) } }), ("onChange", v_prop_45.clone()), ("onChangeComplete", v_prop_46.clone()), ("styles", v_styles.clone())]), v_pickerProps.clone()]))?], "")?;
        v_port_48 = adapters::port("framework.element", &[v_PickerWrapper.clone(), obj(vec![("setFocus", v_setHasFocus.clone()), ("hasFocus", v_hasFocus.clone())]), v_port_47.clone()], "")?;
        v_t_49 = v_port_48.clone();
    } else {
        v_t_49 = V::Null;
    }
    if truthy(&V::Bool(truthy(&v_hasFocus))) {
        v_port_50 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorCloser, vec![], "ColorCloser"), p_ColorBase_ColorCloser as ProcFn), obj(vec![("setHasFocus", v_setHasFocus.clone())])], "")?;
        v_t_51 = v_port_50.clone();
    } else {
        v_t_51 = V::Null;
    }
    v_port_52 = adapters::port("framework.element", &[v_port_40.clone(), V::Null, v_t_42.clone(), v_port_43.clone(), v_t_49.clone(), v_t_51.clone()], "")?;
    return Ok(v_port_52.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorDialogBase (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:25#ColorDialogBase
pub fn p_ColorDialogBase_ColorDialogBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_ColorPicker: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_PickerContainer: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_CustomDialog: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("ColorPicker"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("ColorPicker"))?;
    v_ColorPicker = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("PickerContainer"))?;
    v_PickerContainer = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("CustomDialog"))?;
    v_CustomDialog = v_part_4.clone();
    v_port_5 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("ColorPicker"), crate::lit!("PickerContainer"), crate::lit!("CustomDialog")])], "")?;
    v_props = v_port_5.clone();
    v_t_6 = (if truthy(&V::Bool(truthy(&v_PickerContainer))) { v_PickerContainer.clone() } else { v_CustomDialog.clone() });
    v_port_7 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("PickerContainer", (if truthy(&V::Bool(truthy(&v_t_6))) { v_t_6.clone() } else { declared_value(proc_value(p_ColorDialogBase_ColorDialogDialog, vec![], "ColorDialogDialog"), p_ColorDialogBase_ColorDialogDialog as ProcFn) })), ("ColorPicker", v_ColorPicker.clone()), ("refocus", V::Bool(false))])]))?], "")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorStaticBase (packages/material-color/src/Base/ColorStaticBase/ColorStaticBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorStaticBase/ColorStaticBase.tsx:12#ColorStaticBase
pub fn p_ColorStaticBase_ColorStaticBase(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_storeKeys: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_part_5: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_ColorPicker: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_customStyles: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    let mut v_format: V = V::Undef;
    let mut v_called_11: V = V::Undef;
    let mut v_prop_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("ColorPicker"))?;
    v_ColorPicker = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("styles"))?;
    if truthy(&is_undefined(&v_part_7)) {
        v_part_7 = obj(vec![]);
    }
    v_customStyles = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("pickerProps"))?;
    if truthy(&is_undefined(&v_part_9)) {
        v_part_9 = obj(vec![]);
    }
    v_pickerProps = v_part_9.clone();
    v_styles = v_customStyles.clone();
    v_called_10 = method_call(&v_schema, &crate::lit!("get"), &[crate::lit!("format")], false, false, "schema.get")?;
    v_format = v_called_10.clone();
    v_called_11 = method_call(&v_schema, &crate::lit!("getIn"), &[arr(vec![crate::lit!("view"), crate::lit!("alpha")])], false, false, "schema.getIn")?;
    v_prop_12 = proc_value(p_ColorStaticBase_ColorStaticBase_lambda_10, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone(), v_format.clone()], "");
    v_port_13 = adapters::port("framework.element", &[v_ColorPicker.clone(), merge_maps(&arr(vec![obj(vec![("color", (if truthy(&V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string")))) { v_value.clone() } else { crate::lit!("") })), ("disableAlpha", { let t = { let t = V::Bool(!strict_eq(&v_called_11, &V::Bool(true))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_format, &crate::lit!("hex"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_format, &crate::lit!("rgb"))) } }), ("onChange", v_prop_12.clone()), ("styles", v_styles.clone())]), v_pickerProps.clone()]))?], "")?;
    return Ok(v_port_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// restrictColors (packages/material-color/src/Base/restrictColors/restrictColors.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/restrictColors/restrictColors.ts:4#restrictColors
pub fn p_restrictColors_restrictColors(bound: &[V], args: &[V]) -> R {
    let v_pickerProps = args.get(0).unwrap_or(&V::Undef);
    let v_schema = args.get(1).unwrap_or(&V::Undef);
    let v_nestedArray = args.get(2).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_key_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_key_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_key_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_key_10: V = V::Undef;
    v_port_1 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("enum")], "schema.get")?;
    if truthy(&V::Bool(truthy(&v_port_1))) {
        v_key_2 = crate::lit!("colors");
        v_port_3 = adapters::port("immutable.get", &[(*v_schema).clone(), crate::lit!("enum")], "schema.get")?;
        v_port_4 = adapters::port("immutable.toArray", &[v_port_3.clone()], "")?;
        let _ = put(v_pickerProps, &v_key_2, v_port_4.clone()).map(|_| V::Null)?;
        if truthy(&V::Bool(truthy(v_nestedArray))) {
            v_key_5 = crate::lit!("colors");
            let _ = put(v_pickerProps, &v_key_5, arr(vec![member(v_pickerProps, &crate::lit!("colors"))?])).map(|_| V::Null)?;
        }
    } else {
        v_port_6 = adapters::port("immutable.getIn", &[(*v_schema).clone(), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "schema.getIn")?;
        if truthy(&V::Bool(truthy(&v_port_6))) {
            v_key_7 = crate::lit!("colors");
            v_port_8 = adapters::port("immutable.getIn", &[(*v_schema).clone(), arr(vec![crate::lit!("view"), crate::lit!("colors")])], "schema.getIn")?;
            v_port_9 = adapters::port("immutable.toArray", &[v_port_8.clone()], "")?;
            let _ = put(v_pickerProps, &v_key_7, v_port_9.clone()).map(|_| V::Null)?;
            if truthy(&V::Bool(truthy(v_nestedArray))) {
                v_key_10 = crate::lit!("colors");
                let _ = put(v_pickerProps, &v_key_10, arr(vec![member(v_pickerProps, &crate::lit!("colors"))?])).map(|_| V::Null)?;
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
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("transformers_converters_value"))?) {
        return Ok(property(&v_app, &crate::lit!("transformers_converters_value"))?);
    } else {
        let _ = put(&v_app, &crate::lit!("transformers_converters_value"), obj(vec![("rgba", proc_value(p_transformers_converters_value_lambda_11, vec![], "rgba")), ("rgb", proc_value(p_transformers_converters_value_lambda_12, vec![], "rgb")), ("hex", proc_value(p_transformers_converters_value_lambda_13, vec![], "hex")), ("rgba_rgb", proc_value(p_transformers_converters_value_lambda_14, vec![], "rgba_rgb")), ("rgba_hex", proc_value(p_transformers_converters_value_lambda_15, vec![], "rgba_hex"))])).map(|_| V::Null)?;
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
    let mut v_value_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_t_14: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_value_5: V = V::Undef;
    let mut v_called_6: V = V::Undef;
    let mut v_t_12: V = V::Undef;
    let mut v_value_7: V = V::Undef;
    let mut v_called_8: V = V::Undef;
    let mut v_t_11: V = V::Undef;
    let mut v_value_9: V = V::Undef;
    let mut v_called_10: V = V::Undef;
    if truthy(&V::Bool(strict_eq(v_format, &crate::lit!("hex")))) {
        v_value_1 = p_transformers_converters_value(&[], &[])?;
        v_called_2 = method_call(&v_value_1, &crate::lit!("hex"), &[(*v_color).clone()], false, false, "converters.hex")?;
        v_t_14 = v_called_2.clone();
    } else {
        if truthy(&V::Bool(strict_eq(v_format, &crate::lit!("rgb")))) {
            v_value_3 = p_transformers_converters_value(&[], &[])?;
            v_called_4 = method_call(&v_value_3, &crate::lit!("rgb"), &[(*v_color).clone()], false, false, "converters.rgb")?;
            v_t_13 = v_called_4.clone();
        } else {
            if truthy(&V::Bool(strict_eq(v_format, &crate::lit!("rgb+a")))) {
                v_value_5 = p_transformers_converters_value(&[], &[])?;
                v_called_6 = method_call(&v_value_5, &crate::lit!("rgba_rgb"), &[(*v_color).clone()], false, false, "converters.rgba_rgb")?;
                v_t_12 = v_called_6.clone();
            } else {
                if truthy(&V::Bool(strict_eq(v_format, &crate::lit!("rgba")))) {
                    v_value_7 = p_transformers_converters_value(&[], &[])?;
                    v_called_8 = method_call(&v_value_7, &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?;
                    v_t_11 = v_called_8.clone();
                } else {
                    v_value_9 = p_transformers_converters_value(&[], &[])?;
                    v_called_10 = method_call(&v_value_9, &crate::lit!("rgba_hex"), &[(*v_color).clone()], false, false, "converters.rgba_hex")?;
                    v_t_11 = v_called_10.clone();
                }
                v_t_12 = v_t_11.clone();
            }
            v_t_13 = v_t_12.clone();
        }
        v_t_14 = v_t_13.clone();
    }
    return Ok(v_t_14.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorBlock (packages/material-color/src/Block/Block.tsx)
/// @origin @ui-schema/material-color@0.0.0/Block/Block.tsx:7#ColorBlock
pub fn p_Block_ColorBlock(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_hideInput: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_check_5: V = V::Undef;
    let mut v_part_6: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_shape: V = V::Undef;
    let mut v_field_8: V = V::Undef;
    let mut v_field_9: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_t_10: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_r_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("hideInput"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("hideInput"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_part_2 = V::Bool(true);
    }
    v_hideInput = v_part_2.clone();
    v_port_3 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("hideInput")])], "")?;
    v_props = v_port_3.clone();
    v_port_4 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_5 = destructure(&v_port_4, &crate::lit!("palette"), &V::Null)?;
    v_part_6 = member(&v_port_4, &crate::lit!("palette"))?;
    v_palette = v_part_6.clone();
    v_part_7 = member(&v_port_4, &crate::lit!("shape"))?;
    v_shape = v_part_7.clone();
    v_field_8 = obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?), ("marginTop", n(6.0_f64)), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("borderRadius", member(&v_shape, &crate::lit!("borderRadius"))?)]);
    v_field_9 = obj(vec![("body", (if truthy(&V::Bool(truthy(&v_hideInput))) { obj(vec![("padding", crate::lit!("10px 10px 0 10px"))]) } else { obj(vec![]) })), ("card", v_field_8.clone()), ("input", obj(vec![("display", (if truthy(&V::Bool(truthy(&v_hideInput))) { crate::lit!("none") } else { crate::lit!("block") }))]))]);
    v_styles = obj(vec![("default", v_field_9.clone())]);
    v_t_10 = member(&v_props, &crate::lit!("pickerProps"))?;
    v_pickerProps = (if truthy(&V::Bool(truthy(&v_t_10))) { v_t_10.clone() } else { obj(vec![]) });
    v_r_11 = p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member(&v_props, &crate::lit!("schema"))?, V::Undef])?;
    v_port_12 = adapters::port("react-color.value.BlockPicker", &[], "")?;
    v_port_13 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("styles", v_styles.clone()), ("ColorPicker", v_port_12.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_13.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorCircle (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:29#ColorCircle
pub fn p_Circle_ColorCircle(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_circleSpacing: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_circleSize: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_r_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("circleSpacing"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("circleSpacing"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_part_2 = n(12.0_f64);
    }
    v_circleSpacing = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("circleSize"))?;
    if truthy(&is_undefined(&v_part_3)) {
        v_part_3 = n(28.0_f64);
    }
    v_circleSize = v_part_3.clone();
    v_port_4 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("circleSpacing"), crate::lit!("circleSize")])], "")?;
    v_props = v_port_4.clone();
    v_port_5 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_6 = destructure(&v_port_5, &crate::lit!("palette"), &V::Null)?;
    v_part_7 = member(&v_port_5, &crate::lit!("palette"))?;
    v_palette = v_part_7.clone();
    v_pickerProps = obj(vec![("circleSpacing", v_circleSpacing.clone()), ("circleSize", v_circleSize.clone())]);
    v_r_8 = p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member(&v_props, &crate::lit!("schema"))?, V::Undef])?;
    v_port_9 = adapters::port("react-color.value.CirclePicker", &[], "")?;
    v_r_10 = p_Circle_styles(&[], &[obj(vec![("palette", v_palette.clone()), ("circleSpacing", v_circleSpacing.clone())])])?;
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorCircleStatic (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:56#ColorCircleStatic
pub fn p_Circle_ColorCircleStatic(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_circleSpacing: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_circleSize: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_props: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_check_6: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_r_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("circleSpacing"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("circleSpacing"))?;
    if truthy(&is_undefined(&v_part_2)) {
        v_part_2 = n(12.0_f64);
    }
    v_circleSpacing = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("circleSize"))?;
    if truthy(&is_undefined(&v_part_3)) {
        v_part_3 = n(28.0_f64);
    }
    v_circleSize = v_part_3.clone();
    v_port_4 = adapters::port("js.objectRest", &[(*v_arg_0).clone(), arr(vec![crate::lit!("circleSpacing"), crate::lit!("circleSize")])], "")?;
    v_props = v_port_4.clone();
    v_port_5 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_6 = destructure(&v_port_5, &crate::lit!("palette"), &V::Null)?;
    v_part_7 = member(&v_port_5, &crate::lit!("palette"))?;
    v_palette = v_part_7.clone();
    v_pickerProps = obj(vec![("circleSpacing", v_circleSpacing.clone())]);
    v_r_8 = p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member(&v_props, &crate::lit!("schema"))?, V::Undef])?;
    v_port_9 = adapters::port("react-color.value.CirclePicker", &[], "")?;
    v_r_10 = p_Circle_stylesStatic(&[], &[obj(vec![("palette", v_palette.clone()), ("circleSpacing", v_circleSpacing.clone())])])?;
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_maps(&arr(vec![v_props.clone(), obj(vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", obj(vec![("width", crate::lit!("100%")), ("circleSize", v_circleSize.clone())]))])]))?], "")?;
    return Ok(v_port_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// Color (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:9#Color
pub fn p_Color_Color(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_port_4 = adapters::port("react-color.value.ChromePicker", &[], "")?;
    v_r_5 = p_Color_chromeStyles(&[], &[v_palette.clone()])?;
    v_port_6 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])]))?], "")?;
    return Ok(v_port_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorDialog (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:33#ColorDialog
pub fn p_Color_ColorDialog(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_port_4 = adapters::port("react-color.value.ChromePicker", &[], "")?;
    v_r_5 = p_Color_stylesDialog(&[], &[v_palette.clone()])?;
    v_port_6 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), p_ColorDialogBase_ColorDialogBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])]))?], "")?;
    return Ok(v_port_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorStatic (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:47#ColorStatic
pub fn p_Color_ColorStatic(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_port_4 = adapters::port("react-color.value.ChromePicker", &[], "")?;
    v_r_5 = p_Color_stylesStatic(&[], &[v_palette.clone()])?;
    v_port_6 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", v_port_4.clone()), ("styles", v_r_5.clone())])]))?], "")?;
    return Ok(v_port_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorCompact (packages/material-color/src/Compact/Compact.tsx)
/// @origin @ui-schema/material-color@0.0.0/Compact/Compact.tsx:7#ColorCompact
pub fn p_Compact_ColorCompact(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_key_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_styles = obj(vec![("default", obj(vec![("compact", obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?)]))]))]);
    v_t_4 = member(v_props, &crate::lit!("pickerProps"))?;
    v_pickerProps = (if truthy(&V::Bool(truthy(&v_t_4))) { v_t_4.clone() } else { obj(vec![]) });
    v_port_5 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_port_5))) {
        v_key_6 = crate::lit!("colors");
        v_port_7 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?;
        v_port_8 = adapters::port("immutable.toArray", &[v_port_7.clone()], "")?;
        let _ = put(&v_pickerProps, &v_key_6, v_port_8.clone()).map(|_| V::Null)?;
    }
    v_port_9 = adapters::port("react-color.value.CompactPicker", &[], "")?;
    v_port_10 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("styles", v_styles.clone()), ("ColorPicker", v_port_9.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_10.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorHue (packages/material-color/src/Hue/Hue.tsx)
/// @origin @ui-schema/material-color@0.0.0/Hue/Hue.tsx:12#ColorHue
pub fn p_Hue_ColorHue(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_styles: V = V::Undef;
    let mut v_port_1: V = V::Undef;
    v_styles = obj(vec![("default", obj(vec![("picker", obj(vec![("width", crate::lit!("100%"))]))]))]);
    v_port_1 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", declared_value(proc_value(p_Hue_WrappedHuePicker, vec![], "WrappedHuePicker"), p_Hue_WrappedHuePicker as ProcFn)), ("styles", v_styles.clone())])]))?], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorMaterial (packages/material-color/src/Material/Material.tsx)
/// @origin @ui-schema/material-color@0.0.0/Material/Material.tsx:6#ColorMaterial
pub fn p_Material_ColorMaterial(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_styles = obj(vec![("default", obj(vec![("material", obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?), ("width", n(160.0_f64)), ("height", n(130.0_f64))]))]))]);
    v_port_4 = adapters::port("react-color.value.MaterialPicker", &[], "")?;
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", v_port_4.clone()), ("styles", v_styles.clone())])]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// mergeStyles (packages/material-color/src/mergeStyles/mergeStyles.ts)
/// @origin @ui-schema/material-color@0.0.0/mergeStyles/mergeStyles.ts:3#mergeStyles
pub fn p_mergeStyles_mergeStyles(bound: &[V], args: &[V]) -> R {
    let v_style = args.get(0).unwrap_or(&V::Undef);
    let mut v_styles = arr(args.get(1..).map(|a| a.to_vec()).unwrap_or_default());
    let mut v_base: V = V::Undef;
    let mut v_i_1: V = V::Undef;
    let mut v_styleB: V = V::Undef;
    let mut v_keys_2: V = V::Undef;
    let mut v_i_3: V = V::Undef;
    let mut v_variant: V = V::Undef;
    let mut v_keys_4: V = V::Undef;
    let mut v_i_5: V = V::Undef;
    let mut v_component: V = V::Undef;
    let mut v_componentStyleB: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_componentStyleA: V = V::Undef;
    let mut v_obj_7: V = V::Undef;
    v_base = merge_maps(&arr(vec![(*v_style).clone()]))?;
    v_i_1 = n(1.0_f64);
    while truthy(&compare("le", &v_i_1, &count(&v_styles)?)?) {
        v_styleB = at(&v_styles, &v_i_1)?;
        if truthy(&not(&V::Bool(truthy(&v_styleB)))) {
        } else {
            v_keys_2 = keys_in(&v_styleB)?;
            v_i_3 = n(1.0_f64);
            while truthy(&compare("le", &v_i_3, &count(&v_keys_2)?)?) {
                v_variant = at(&v_keys_2, &v_i_3)?;
                if truthy(&not(&V::Bool(truthy(&member(&v_base, &v_variant)?)))) {
                    let _ = put(&v_base, &v_variant, obj(vec![])).map(|_| V::Null)?;
                }
                v_keys_4 = keys_in(&member(&v_styleB, &v_variant)?)?;
                v_i_5 = n(1.0_f64);
                while truthy(&compare("le", &v_i_5, &count(&v_keys_4)?)?) {
                    v_component = at(&v_keys_4, &v_i_5)?;
                    v_componentStyleB = member(&member(&v_styleB, &v_variant)?, &v_component)?;
                    v_t_6 = member(&member(&v_base, &v_variant)?, &v_component)?;
                    v_componentStyleA = (if truthy(&{ let t = V::Bool(strict_eq(&v_t_6, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_t_6) } }) { obj(vec![]) } else { v_t_6.clone() });
                    v_obj_7 = member(&v_base, &v_variant)?;
                    let _ = put(&v_obj_7, &v_component, merge_maps(&arr(vec![v_componentStyleA.clone(), v_componentStyleB.clone()]))?).map(|_| V::Null)?;
                    v_i_5 = add(&v_i_5, &n(1.0_f64))?;
                }
                v_i_3 = add(&v_i_3, &n(1.0_f64))?;
            }
        }
        v_i_1 = add(&v_i_1, &n(1.0_f64))?;
    }
    return Ok(v_base.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSketch (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:21#ColorSketch
pub fn p_Sketch_ColorSketch(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_theme: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_key_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_r_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_theme = v_port_1.clone();
    v_t_2 = member(v_props, &crate::lit!("pickerProps"))?;
    v_pickerProps = (if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { obj(vec![]) });
    v_port_3 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_port_3))) {
        v_key_4 = crate::lit!("presetColors");
        v_port_5 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?;
        v_port_6 = adapters::port("immutable.toArray", &[v_port_5.clone()], "")?;
        let _ = put(&v_pickerProps, &v_key_4, v_port_6.clone()).map(|_| V::Null)?;
    }
    v_r_7 = p_Sketch_styles(&[], &[v_theme.clone()])?;
    v_port_8 = adapters::port("react-color.value.SketchPicker", &[], "")?;
    v_port_9 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("styles", v_r_7.clone()), ("ColorPicker", v_port_8.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSketchDialog (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:44#ColorSketchDialog
pub fn p_Sketch_ColorSketchDialog(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_theme: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_key_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_r_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_theme = v_port_1.clone();
    v_t_2 = member(v_props, &crate::lit!("pickerProps"))?;
    v_pickerProps = (if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { obj(vec![]) });
    v_port_3 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?;
    if truthy(&V::Bool(truthy(&v_port_3))) {
        v_key_4 = crate::lit!("presetColors");
        v_port_5 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema.getIn")?;
        v_port_6 = adapters::port("immutable.toArray", &[v_port_5.clone()], "")?;
        let _ = put(&v_pickerProps, &v_key_4, v_port_6.clone()).map(|_| V::Null)?;
    }
    v_port_7 = adapters::port("react-color.value.SketchPicker", &[], "")?;
    v_r_8 = p_Sketch_stylesDialog(&[], &[v_theme.clone()])?;
    v_port_9 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), p_ColorDialogBase_ColorDialogBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", v_port_7.clone()), ("styles", v_r_8.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSketchStatic (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:70#ColorSketchStatic
pub fn p_Sketch_ColorSketchStatic(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_theme: V = V::Undef;
    let mut v_t_2: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_opt_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_key_5: V = V::Undef;
    let mut v_opt_7: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_r_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_theme = v_port_1.clone();
    v_t_2 = member(v_props, &crate::lit!("pickerProps"))?;
    v_pickerProps = (if truthy(&V::Bool(truthy(&v_t_2))) { v_t_2.clone() } else { obj(vec![]) });
    if truthy(&{ let t = V::Bool(strict_eq(&member(v_props, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_props, &crate::lit!("schema"))?) } }) {
        v_opt_4 = V::Undef;
    } else {
        v_port_3 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema?.getIn")?;
        v_opt_4 = v_port_3.clone();
    }
    if truthy(&V::Bool(truthy(&v_opt_4))) {
        v_key_5 = crate::lit!("presetColors");
        if truthy(&{ let t = V::Bool(strict_eq(&member(v_props, &crate::lit!("schema"))?, &V::Null)); if truthy(&t) { t } else { is_undefined(&member(v_props, &crate::lit!("schema"))?) } }) {
            v_opt_7 = V::Undef;
        } else {
            v_port_6 = adapters::port("immutable.getIn", &[member(v_props, &crate::lit!("schema"))?, arr(vec![crate::lit!("view"), crate::lit!("colors")])], "props.schema?.getIn")?;
            v_opt_7 = v_port_6.clone();
        }
        v_port_8 = adapters::port("immutable.toArray", &[v_opt_7.clone()], "")?;
        let _ = put(&v_pickerProps, &v_key_5, v_port_8.clone()).map(|_| V::Null)?;
    }
    v_port_9 = adapters::port("react-color.value.SketchPicker", &[], "")?;
    v_r_10 = p_Sketch_stylesStatic(&[], &[v_theme.clone()])?;
    v_port_11 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", v_port_9.clone()), ("styles", v_r_10.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_11.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSlider (packages/material-color/src/Slider/Slider.tsx)
/// @origin @ui-schema/material-color@0.0.0/Slider/Slider.tsx:7#ColorSlider
pub fn p_Slider_ColorSlider(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_field_6: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_part_4 = member(&v_port_1, &crate::lit!("spacing"))?;
    v_spacing = v_part_4.clone();
    v_called_5 = call_text(&v_spacing, &[n(2.0_f64)], "spacing")?;
    v_field_6 = obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_5.clone())]);
    v_styles = obj(vec![("default", obj(vec![("wrap", v_field_6.clone())]))]);
    v_port_7 = adapters::port("react-color.value.SliderPicker", &[], "")?;
    v_port_8 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", v_port_7.clone()), ("styles", v_styles.clone())])]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSliderStatic (packages/material-color/src/Slider/Slider.tsx)
/// @origin @ui-schema/material-color@0.0.0/Slider/Slider.tsx:22#ColorSliderStatic
pub fn p_Slider_ColorSliderStatic(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_called_5: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_part_4 = member(&v_port_1, &crate::lit!("spacing"))?;
    v_spacing = v_part_4.clone();
    v_called_5 = call_text(&v_spacing, &[n(1.0_f64)], "spacing")?;
    v_styles = obj(vec![("default", obj(vec![("wrap", obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?), ("boxShadow", n(0.0_f64)), ("width", crate::lit!("100%")), ("padding", add(&v_called_5, &crate::lit!(" 0 0 0"))?)]))]))]);
    v_port_6 = adapters::port("react-color.value.SliderPicker", &[], "")?;
    v_port_7 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("ColorPicker", v_port_6.clone()), ("styles", v_styles.clone())])]))?], "")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorSwatches (packages/material-color/src/Swatches/Swatches.tsx)
/// @origin @ui-schema/material-color@0.0.0/Swatches/Swatches.tsx:7#ColorSwatches
pub fn p_Swatches_ColorSwatches(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_styles: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_styles = obj(vec![("default", obj(vec![("overflow", obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?)]))]))]);
    v_t_4 = member(v_props, &crate::lit!("pickerProps"))?;
    v_pickerProps = (if truthy(&V::Bool(truthy(&v_t_4))) { v_t_4.clone() } else { obj(vec![]) });
    v_r_5 = p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member(v_props, &crate::lit!("schema"))?, V::Bool(true)])?;
    v_port_6 = adapters::port("react-color.value.SwatchesPicker", &[], "")?;
    v_port_7 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("styles", v_styles.clone()), ("ColorPicker", v_port_6.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorTwitter (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:38#ColorTwitter
pub fn p_Twitter_ColorTwitter(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_r_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_t_4 = member(v_props, &crate::lit!("pickerProps"))?;
    v_pickerProps = (if truthy(&V::Bool(truthy(&v_t_4))) { v_t_4.clone() } else { obj(vec![]) });
    v_r_5 = p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member(v_props, &crate::lit!("schema"))?, V::Undef])?;
    v_r_6 = p_Twitter_styles(&[], &[obj(vec![("palette", v_palette.clone()), ("value", member(v_props, &crate::lit!("value"))?)])])?;
    v_port_7 = adapters::port("react-color.value.TwitterPicker", &[], "")?;
    v_port_8 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("styles", v_r_6.clone()), ("ColorPicker", v_port_7.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_8.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorTwitterStatic (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:66#ColorTwitterStatic
pub fn p_Twitter_ColorTwitterStatic(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_check_2: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_pickerProps: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_2 = destructure(&v_port_1, &crate::lit!("palette"), &V::Null)?;
    v_part_3 = member(&v_port_1, &crate::lit!("palette"))?;
    v_palette = v_part_3.clone();
    v_pickerProps = obj(vec![("triangle", crate::lit!("hide"))]);
    v_r_4 = p_restrictColors_restrictColors(&[], &[v_pickerProps.clone(), member(v_props, &crate::lit!("schema"))?, V::Undef])?;
    v_r_5 = p_Twitter_stylesStatic(&[], &[obj(vec![("palette", v_palette.clone()), ("value", member(v_props, &crate::lit!("value"))?)])])?;
    v_port_6 = adapters::port("react-color.value.TwitterPicker", &[], "")?;
    v_port_7 = adapters::port("framework.element", &[declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn), merge_maps(&arr(vec![(*v_props).clone(), obj(vec![("styles", v_r_5.clone()), ("ColorPicker", v_port_6.clone()), ("pickerProps", v_pickerProps.clone())])]))?], "")?;
    return Ok(v_port_7.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// styleWrapper (packages/material-color/src/styleWrapper/styleWrapper.tsx)
/// @origin @ui-schema/material-color@0.0.0/styleWrapper/styleWrapper.tsx:4#styleWrapper
pub fn p_styleWrapper_styleWrapper(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("palette"))?;
    v_palette = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("spacing"))?;
    v_spacing = v_part_3.clone();
    v_called_4 = call_text(&v_spacing, &[n(2.0_f64)], "spacing")?;
    return Ok(obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WrappedAlphaPicker (packages/material-color/src/Alpha/Alpha.tsx)
/// @origin @ui-schema/material-color@0.0.0/Alpha/Alpha.tsx:7#WrappedAlphaPicker
pub fn p_Alpha_WrappedAlphaPicker(bound: &[V], args: &[V]) -> R {
    let v_p = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_theme: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_theme = v_port_1.clone();
    v_r_2 = p_styleWrapper_styleWrapper(&[], &[v_theme.clone()])?;
    v_port_3 = adapters::port("react-color.value.AlphaPicker", &[], "")?;
    v_port_4 = adapters::port("framework.element", &[v_port_3.clone(), merge_maps(&arr(vec![(*v_p).clone(), obj(vec![("width", crate::lit!("100%"))])]))?], "")?;
    v_port_5 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("style", obj(vec![("background", crate::lit!("#ffffff")), ("borderRadius", n(3.0_f64))]))]), v_port_4.clone()], "")?;
    v_port_6 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("style", v_r_2.clone())]), v_port_5.clone()], "")?;
    return Ok(v_port_6.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// PickerPosition (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:46#PickerPosition
pub fn p_ColorBase_PickerPosition(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("children"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_2.clone();
    v_port_3 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("style", obj(vec![("position", crate::lit!("absolute")), ("zIndex", n(2.0_f64))]))]), v_children.clone()], "")?;
    v_port_4 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("style", obj(vec![("position", crate::lit!("relative"))]))]), v_port_3.clone()], "")?;
    return Ok(v_port_4.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorCloser (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:36#ColorCloser
pub fn p_ColorBase_ColorCloser(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_setHasFocus: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("setHasFocus"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("setHasFocus"))?;
    v_setHasFocus = v_part_2.clone();
    v_port_3 = adapters::port("framework.element", &[crate::lit!("button"), obj(vec![("style", obj(vec![("position", crate::lit!("fixed")), ("width", crate::lit!("100%")), ("inset", n(0.0_f64)), ("border", n(0.0_f64)), ("zIndex", n(1.0_f64)), ("background", n(0.0_f64))])), ("aria-label", crate::lit!("Close Color Picker")), ("title", crate::lit!("Close Color Picker")), ("onClick", proc_value(p_ColorBase_ColorCloser_lambda_51, vec![v_setHasFocus.clone()], "")), ("onBlur", proc_value(p_ColorBase_ColorCloser_lambda_52, vec![v_setHasFocus.clone()], ""))])], "")?;
    return Ok(v_port_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorBase_ColorBase_lambda_7 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:90#ColorBase_ColorBase_lambda_7
pub fn p_ColorBase_ColorBase_lambda_7(bound: &[V], args: &[V]) -> R {
    let mut v_setHasFocus = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setHasFocus, &[V::Bool(true)], "setHasFocus")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorBase_ColorBase_lambda_8 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:107#ColorBase_ColorBase_lambda_8
pub fn p_ColorBase_ColorBase_lambda_8(bound: &[V], args: &[V]) -> R {
    let mut v_color = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_e = if bound.is_empty() { arg(args, 1) } else { arg(args, 1) };
    let mut v_setInputType = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 1) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 2) };
    let mut v_schema = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 3) };
    let mut v_required = if bound.is_empty() { arg(args, 6) } else { bound_arg(bound, 4) };
    let mut v_format = if bound.is_empty() { arg(args, 7) } else { bound_arg(bound, 5) };
    let mut v_called_1: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_called_1 = call_text(&v_setInputType, &[(if truthy(&V::Bool(truthy(&v_e))) { member(&v_e, &crate::lit!("type"))? } else { v_e.clone() })], "setInputType")?;
    v_r_3 = p_transformers_convertColor(&[], &[v_color.clone(), v_format.clone()])?;
    v_called_2 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj(vec![("value", v_r_3.clone())]))])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorBase_ColorBase_lambda_9 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:118#ColorBase_ColorBase_lambda_9
pub fn p_ColorBase_ColorBase_lambda_9(bound: &[V], args: &[V]) -> R {
    let mut v_inputType = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_setInputType = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_refocus = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_inputRef = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    let mut v_type: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    v_type = v_inputType.clone();
    v_called_1 = call_text(&v_setInputType, &[crate::lit!("")], "setInputType")?;
    if truthy(&{ let t = { let t = { let t = not(&V::Bool(truthy(&v_refocus))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_type, &crate::lit!("change"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_type, &crate::lit!("keydown"))) } }; if truthy(&t) { t } else { not(&V::Bool(truthy(&v_type))) } }) {
        return Ok(V::Undef);
    } else {
        if truthy(&{ let t = V::Bool(truthy(&v_inputRef)); if truthy(&t) { V::Bool(truthy(&member(&v_inputRef, &crate::lit!("current"))?)) } else { t } }) {
            v_called_2 = method_call(&member(&v_inputRef, &crate::lit!("current"))?, &crate::lit!("focus"), &[], false, false, "inputRef.current.focus")?;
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
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_hasFocus: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_setFocus: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_children: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("hasFocus"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("hasFocus"))?;
    v_hasFocus = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("setFocus"))?;
    v_setFocus = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("children"))?;
    v_children = v_part_4.clone();
    v_port_5 = adapters::port("@mui/material/Dialog.value.Dialog", &[], "")?;
    v_port_6 = adapters::port("@mui/material/Button.value.Button", &[], "")?;
    v_port_7 = adapters::port("framework.element", &[declared_value(proc_value(p_Translate_Translate, vec![], "Translate"), p_Translate_Translate as ProcFn), obj(vec![("text", crate::lit!("labels.ok"))])], "")?;
    v_port_8 = adapters::port("framework.element", &[v_port_6.clone(), obj(vec![("onClick", proc_value(p_ColorDialogBase_ColorDialogDialog_lambda_56, vec![v_setFocus.clone()], ""))]), v_port_7.clone()], "")?;
    v_port_9 = adapters::port("framework.element", &[v_port_5.clone(), obj(vec![("open", v_hasFocus.clone()), ("onClose", proc_value(p_ColorDialogBase_ColorDialogDialog_lambda_55, vec![v_setFocus.clone()], ""))]), v_children.clone(), v_port_8.clone()], "")?;
    return Ok(v_port_9.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorStaticBase_ColorStaticBase_lambda_10 (packages/material-color/src/Base/ColorStaticBase/ColorStaticBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorStaticBase/ColorStaticBase.tsx:30#ColorStaticBase_ColorStaticBase_lambda_10
pub fn p_ColorStaticBase_ColorStaticBase_lambda_10(bound: &[V], args: &[V]) -> R {
    let mut v_color = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_format = if bound.is_empty() { arg(args, 5) } else { bound_arg(bound, 4) };
    let mut v_r_2: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    v_r_2 = p_transformers_convertColor(&[], &[v_color.clone(), v_format.clone()])?;
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("schema", v_schema.clone()), ("required", v_required.clone()), ("data", obj(vec![("value", v_r_2.clone())]))])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformers_converters_value_lambda_11 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:14#transformers_converters_value_lambda_11
pub fn p_transformers_converters_value_lambda_11(bound: &[V], args: &[V]) -> R {
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&add(&add(&add(&add(&add(&add(&crate::lit!("rgba("), &string_of(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("r"))?)?)?, &crate::lit!(", "))?, &string_of(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("g"))?)?)?, &crate::lit!(", "))?, &string_of(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("b"))?)?)?, &crate::lit!(", "))?, &string_of(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("a"))?)?)?, &crate::lit!(")"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformers_converters_value_lambda_12 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:15#transformers_converters_value_lambda_12
pub fn p_transformers_converters_value_lambda_12(bound: &[V], args: &[V]) -> R {
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(add(&add(&add(&add(&add(&add(&crate::lit!("rgb("), &string_of(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("r"))?)?)?, &crate::lit!(", "))?, &string_of(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("g"))?)?)?, &crate::lit!(", "))?, &string_of(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("b"))?)?)?, &crate::lit!(")"))?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformers_converters_value_lambda_13 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:16#transformers_converters_value_lambda_13
pub fn p_transformers_converters_value_lambda_13(bound: &[V], args: &[V]) -> R {
    let v_color = args.get(0).unwrap_or(&V::Undef);
    return Ok(upper(&member(v_color, &crate::lit!("hex"))?)?);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformers_converters_value_lambda_14 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:18#transformers_converters_value_lambda_14
pub fn p_transformers_converters_value_lambda_14(bound: &[V], args: &[V]) -> R {
    let v_color = args.get(0).unwrap_or(&V::Undef);
    let mut v_value_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("a"))?, &n(1.0_f64)))) {
        v_value_1 = p_transformers_converters_value(&[], &[])?;
        v_called_2 = method_call(&v_value_1, &crate::lit!("rgb"), &[(*v_color).clone()], false, false, "converters.rgb")?;
        v_t_5 = v_called_2.clone();
    } else {
        v_value_3 = p_transformers_converters_value(&[], &[])?;
        v_called_4 = method_call(&v_value_3, &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?;
        v_t_5 = v_called_4.clone();
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// transformers_converters_value_lambda_15 (packages/material-color/src/Base/transformers/transformers.ts)
/// @origin @ui-schema/material-color@0.0.0/Base/transformers/transformers.ts:19#transformers_converters_value_lambda_15
pub fn p_transformers_converters_value_lambda_15(bound: &[V], args: &[V]) -> R {
    let v_color = args.get(0).unwrap_or(&V::Undef);
    let mut v_value_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_t_5: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&member(&member(v_color, &crate::lit!("rgb"))?, &crate::lit!("a"))?, &n(1.0_f64)))) {
        v_value_1 = p_transformers_converters_value(&[], &[])?;
        v_called_2 = method_call(&v_value_1, &crate::lit!("hex"), &[(*v_color).clone()], false, false, "converters.hex")?;
        v_t_5 = v_called_2.clone();
    } else {
        v_value_3 = p_transformers_converters_value(&[], &[])?;
        v_called_4 = method_call(&v_value_3, &crate::lit!("rgba"), &[(*v_color).clone()], false, false, "converters.rgba")?;
        v_t_5 = v_called_4.clone();
    }
    return Ok(v_t_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// styles (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:9#styles
pub fn p_Circle_styles(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_circleSpacing: V = V::Undef;
    let mut v_field_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("palette"))?;
    v_palette = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("circleSpacing"))?;
    v_circleSpacing = v_part_3.clone();
    v_field_4 = obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("paddingTop", v_circleSpacing.clone()), ("paddingLeft", v_circleSpacing.clone()), ("marginLeft", n(0.0_f64)), ("marginRight", n(0.0_f64)), ("boxSizing", crate::lit!("content-box")), ("justifyContent", crate::lit!("center"))]);
    return Ok(obj(vec![("default", obj(vec![("card", v_field_4.clone())]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesStatic (packages/material-color/src/Circle/Circle.tsx)
/// @origin @ui-schema/material-color@0.0.0/Circle/Circle.tsx:42#stylesStatic
pub fn p_Circle_stylesStatic(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_circleSpacing: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("palette"))?;
    v_palette = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("circleSpacing"))?;
    v_circleSpacing = v_part_3.clone();
    v_r_4 = p_Circle_styles(&[], &[obj(vec![("palette", v_palette.clone()), ("circleSpacing", v_circleSpacing.clone())])])?;
    v_r_5 = p_mergeStyles_mergeStyles(&[], &[v_r_4.clone()].into_iter().chain(spread(&arr(vec![obj(vec![("default", obj(vec![("card", obj(vec![("boxShadow", n(0.0_f64)), ("boxSizing", crate::lit!("border-box"))]))]))])]))).collect::<Vec<V>>())?;
    return Ok(v_r_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// chromeStyles (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:14#chromeStyles
pub fn p_Color_chromeStyles(bound: &[V], args: &[V]) -> R {
    let v_palette = args.get(0).unwrap_or(&V::Undef);
    return Ok(obj(vec![("default", obj(vec![("picker", obj(vec![("background", member(&member(v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?)])), ("alpha", obj(vec![("background", crate::lit!("#ffffff"))]))]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesDialog (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:25#stylesDialog
pub fn p_Color_stylesDialog(bound: &[V], args: &[V]) -> R {
    let v_palette = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_r_1 = p_Color_chromeStyles(&[], &[(*v_palette).clone()])?;
    v_r_2 = p_mergeStyles_mergeStyles(&[], &[obj(vec![("default", obj(vec![("picker", obj(vec![("boxShadow", crate::lit!("0"))]))]))])].into_iter().chain(spread(&arr(vec![v_r_1.clone()]))).collect::<Vec<V>>())?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesStatic (packages/material-color/src/Color/Color.tsx)
/// @origin @ui-schema/material-color@0.0.0/Color/Color.tsx:38#stylesStatic
pub fn p_Color_stylesStatic(bound: &[V], args: &[V]) -> R {
    let v_palette = args.get(0).unwrap_or(&V::Undef);
    let mut v_r_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    v_r_1 = p_Color_chromeStyles(&[], &[(*v_palette).clone()])?;
    v_r_2 = p_mergeStyles_mergeStyles(&[], &[obj(vec![("default", obj(vec![("picker", obj(vec![("boxShadow", crate::lit!("0")), ("width", crate::lit!("100%"))]))]))])].into_iter().chain(spread(&arr(vec![v_r_1.clone()]))).collect::<Vec<V>>())?;
    return Ok(v_r_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WrappedHuePicker (packages/material-color/src/Hue/Hue.tsx)
/// @origin @ui-schema/material-color@0.0.0/Hue/Hue.tsx:7#WrappedHuePicker
pub fn p_Hue_WrappedHuePicker(bound: &[V], args: &[V]) -> R {
    let v_p = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_theme: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_4: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_port_1 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_theme = v_port_1.clone();
    v_r_2 = p_styleWrapper_styleWrapper(&[], &[v_theme.clone()])?;
    v_port_3 = adapters::port("react-color.value.HuePicker", &[], "")?;
    v_port_4 = adapters::port("framework.element", &[v_port_3.clone(), merge_maps(&arr(vec![(*v_p).clone()]))?], "")?;
    v_port_5 = adapters::port("framework.element", &[crate::lit!("div"), obj(vec![("style", v_r_2.clone())]), v_port_4.clone()], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// styles (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:10#styles
pub fn p_Sketch_styles(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_called_4: V = V::Undef;
    let mut v_field_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("palette"))?;
    v_palette = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("spacing"))?;
    v_spacing = v_part_3.clone();
    v_called_4 = call_text(&v_spacing, &[n(2.0_f64)], "spacing")?;
    v_field_5 = obj(vec![("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?), ("boxShadow", crate::lit!("rgba(0, 0, 0, 0.12) 0px 2px 10px, rgba(0, 0, 0, 0.16) 0px 2px 5px")), ("width", n(300.0_f64)), ("padding", v_called_4.clone())]);
    return Ok(obj(vec![("default", obj(vec![("picker", v_field_5.clone())]))]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesDialog (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:36#stylesDialog
pub fn p_Sketch_stylesDialog(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("palette"))?;
    v_palette = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("spacing"))?;
    v_spacing = v_part_3.clone();
    v_r_4 = p_Sketch_styles(&[], &[obj(vec![("palette", v_palette.clone()), ("spacing", v_spacing.clone())])])?;
    v_r_5 = p_mergeStyles_mergeStyles(&[], &[v_r_4.clone()].into_iter().chain(spread(&arr(vec![obj(vec![("default", obj(vec![("picker", obj(vec![("boxShadow", n(0.0_f64))]))]))])]))).collect::<Vec<V>>())?;
    return Ok(v_r_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesStatic (packages/material-color/src/Sketch/Sketch.tsx)
/// @origin @ui-schema/material-color@0.0.0/Sketch/Sketch.tsx:58#stylesStatic
pub fn p_Sketch_stylesStatic(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_spacing: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("palette"))?;
    v_palette = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("spacing"))?;
    v_spacing = v_part_3.clone();
    v_r_4 = p_Sketch_styles(&[], &[obj(vec![("palette", v_palette.clone()), ("spacing", v_spacing.clone())])])?;
    v_r_5 = p_mergeStyles_mergeStyles(&[], &[v_r_4.clone()].into_iter().chain(spread(&arr(vec![obj(vec![("default", obj(vec![("picker", obj(vec![("boxShadow", n(0.0_f64)), ("boxSizing", crate::lit!("border-box")), ("width", crate::lit!("100%"))]))]))])]))).collect::<Vec<V>>())?;
    return Ok(v_r_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// styles (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:9#styles
pub fn p_Twitter_styles(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_field_4: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("palette"))?;
    v_palette = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_field_4 = obj(vec![("card", obj(vec![("marginTop", n(6.0_f64)), ("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?)])), ("triangle", obj(vec![("borderColor", add(&add(&crate::lit!("transparent transparent "), &string_of(&(if truthy(&V::Bool(truthy(&v_value))) { v_value.clone() } else { member(&v_palette, &crate::lit!("divider"))? }))?)?, &crate::lit!(" transparent"))?)])), ("hash", obj(vec![("background", crate::lit!("transparent")), ("border", crate::lit!("1px solid transparent")), ("borderRight", n(0.0_f64)), ("marginTop", n(2.0_f64)), ("borderBottomColor", member(&member(&v_palette, &crate::lit!("grey"))?, &n(500.0_f64))?)])), ("input", obj(vec![("background", crate::lit!("transparent")), ("border", crate::lit!("1px solid transparent")), ("borderLeft", n(0.0_f64)), ("borderBottomColor", member(&member(&v_palette, &crate::lit!("grey"))?, &n(500.0_f64))?), ("boxShadow", n(0.0_f64))]))]);
    return Ok(obj(vec![("default", v_field_4.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// stylesStatic (packages/material-color/src/Twitter/Twitter.tsx)
/// @origin @ui-schema/material-color@0.0.0/Twitter/Twitter.tsx:51#stylesStatic
pub fn p_Twitter_stylesStatic(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_value: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_r_5: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("palette"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("palette"))?;
    v_palette = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_3.clone();
    v_r_4 = p_Twitter_styles(&[], &[obj(vec![("palette", v_palette.clone()), ("value", v_value.clone())])])?;
    v_r_5 = p_mergeStyles_mergeStyles(&[], &[v_r_4.clone()].into_iter().chain(spread(&arr(vec![obj(vec![("default", obj(vec![("card", obj(vec![("width", crate::lit!("100%")), ("marginTop", n(6.0_f64)), ("background", member(&member(&v_palette, &crate::lit!("background"))?, &crate::lit!("paper"))?), ("boxShadow", n(0.0_f64)), ("padding", n(0.0_f64))])), ("body", obj(vec![("padding", n(0.0_f64))]))]))])]))).collect::<Vec<V>>())?;
    return Ok(v_r_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorBase_ColorCloser_lambda_51 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:41#ColorBase_ColorCloser_lambda_51
pub fn p_ColorBase_ColorCloser_lambda_51(bound: &[V], args: &[V]) -> R {
    let mut v_setHasFocus = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setHasFocus, &[V::Bool(false)], "setHasFocus")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorBase_ColorCloser_lambda_52 (packages/material-color/src/Base/ColorBase/ColorBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorBase/ColorBase.tsx:43#ColorBase_ColorCloser_lambda_52
pub fn p_ColorBase_ColorCloser_lambda_52(bound: &[V], args: &[V]) -> R {
    let mut v_setHasFocus = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setHasFocus, &[V::Bool(false)], "setHasFocus")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorDialogBase_ColorDialogDialog_lambda_55 (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:18#ColorDialogBase_ColorDialogDialog_lambda_55
pub fn p_ColorDialogBase_ColorDialogDialog_lambda_55(bound: &[V], args: &[V]) -> R {
    let mut v_setFocus = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setFocus, &[V::Bool(false)], "setFocus")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorDialogBase_ColorDialogDialog_lambda_56 (packages/material-color/src/Base/ColorDialogBase/ColorDialogBase.tsx)
/// @origin @ui-schema/material-color@0.0.0/Base/ColorDialogBase/ColorDialogBase.tsx:21#ColorDialogBase_ColorDialogDialog_lambda_56
pub fn p_ColorDialogBase_ColorDialogDialog_lambda_56(bound: &[V], args: &[V]) -> R {
    let mut v_setFocus = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setFocus, &[V::Bool(false)], "setFocus")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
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
