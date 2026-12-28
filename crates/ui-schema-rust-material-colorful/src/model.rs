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

/// WidgetColorful (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:29#WidgetColorful
pub fn p_WidgetColorful_WidgetColorful(bound: &[V], args: &[V]) -> R {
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
    let mut v_showValidity: V = V::Undef;
    let mut v_part_7: V = V::Undef;
    let mut v_valid: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_errors: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_required: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_ColorfulPicker: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_handleOnChange: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_check_13: V = V::Undef;
    let mut v_part_14: V = V::Undef;
    let mut v_palette: V = V::Undef;
    let mut v_opt_16: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_hideTitle: V = V::Undef;
    let mut v_opt_18: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_pickerWidth: V = V::Undef;
    let mut v_opt_20: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    let mut v_pickerHeight: V = V::Undef;
    let mut v_port_21: V = V::Undef;
    let mut v_pickerStyles: V = V::Undef;
    let mut v_opt_23: V = V::Undef;
    let mut v_port_22: V = V::Undef;
    let mut v_showValueText: V = V::Undef;
    let mut v_r_24: V = V::Undef;
    let mut v_colorString: V = V::Undef;
    let mut v_port_25: V = V::Undef;
    let mut v_t_30: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_t_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    let mut v_port_31: V = V::Undef;
    let mut v_t_36: V = V::Undef;
    let mut v_port_32: V = V::Undef;
    let mut v_opt_34: V = V::Undef;
    let mut v_port_33: V = V::Undef;
    let mut v_t_35: V = V::Undef;
    let mut v_port_37: V = V::Undef;
    let mut v_port_38: V = V::Undef;
    let mut v_port_39: V = V::Undef;
    let mut v_port_40: V = V::Undef;
    let mut v_called_41: V = V::Undef;
    let mut v_t_42: V = V::Undef;
    let mut v_prop_43: V = V::Undef;
    let mut v_port_44: V = V::Undef;
    let mut v_port_45: V = V::Undef;
    let mut v_port_46: V = V::Undef;
    let mut v_t_51: V = V::Undef;
    let mut v_opt_48: V = V::Undef;
    let mut v_port_47: V = V::Undef;
    let mut v_opt_50: V = V::Undef;
    let mut v_port_49: V = V::Undef;
    let mut v_port_52: V = V::Undef;
    let mut v_port_53: V = V::Undef;
    let mut v_t_54: V = V::Undef;
    let mut v_port_55: V = V::Undef;
    let mut v_port_56: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("storeKeys"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("storeKeys"))?;
    v_storeKeys = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("schema"))?;
    v_schema = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("value"))?;
    v_value = v_part_4.clone();
    v_part_5 = member(v_arg_0, &crate::lit!("onChange"))?;
    v_onChange = v_part_5.clone();
    v_part_6 = member(v_arg_0, &crate::lit!("showValidity"))?;
    v_showValidity = v_part_6.clone();
    v_part_7 = member(v_arg_0, &crate::lit!("valid"))?;
    v_valid = v_part_7.clone();
    v_part_8 = member(v_arg_0, &crate::lit!("errors"))?;
    v_errors = v_part_8.clone();
    v_part_9 = member(v_arg_0, &crate::lit!("required"))?;
    v_required = v_part_9.clone();
    v_part_10 = member(v_arg_0, &crate::lit!("ColorfulPicker"))?;
    v_ColorfulPicker = v_part_10.clone();
    v_port_11 = adapters::port("react.useCallback", &[proc_value(p_WidgetColorful_WidgetColorful_lambda_16, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()])], "React.useCallback")?;
    v_handleOnChange = v_port_11.clone();
    v_port_12 = adapters::port("@mui/material/styles.useTheme", &[], "useTheme")?;
    v_check_13 = destructure(&v_port_12, &crate::lit!("palette"), &V::Null)?;
    v_part_14 = member(&v_port_12, &crate::lit!("palette"))?;
    v_palette = v_part_14.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_16 = V::Undef;
    } else {
        v_port_15 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("hideTitle")])], "schema?.getIn")?;
        v_opt_16 = v_port_15.clone();
    }
    v_hideTitle = v_opt_16.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_18 = V::Undef;
    } else {
        v_port_17 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("pickerWidth")])], "schema?.getIn")?;
        v_opt_18 = v_port_17.clone();
    }
    v_pickerWidth = v_opt_18.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_20 = V::Undef;
    } else {
        v_port_19 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("pickerHeight")])], "schema?.getIn")?;
        v_opt_20 = v_port_19.clone();
    }
    v_pickerHeight = v_opt_20.clone();
    v_port_21 = adapters::port("react.useMemo", &[proc_value(p_WidgetColorful_WidgetColorful_lambda_17, vec![v_valid.clone(), v_palette.clone(), v_pickerWidth.clone(), v_pickerHeight.clone()], ""), arr(vec![v_palette.clone(), v_pickerWidth.clone(), v_pickerHeight.clone(), v_valid.clone()])], "React.useMemo")?;
    v_pickerStyles = v_port_21.clone();
    if truthy(&{ let t = V::Bool(strict_eq(&v_schema, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_schema) } }) {
        v_opt_23 = V::Undef;
    } else {
        v_port_22 = adapters::port("immutable.getIn", &[v_schema.clone(), arr(vec![crate::lit!("view"), crate::lit!("showValueText")])], "schema?.getIn")?;
        v_opt_23 = v_port_22.clone();
    }
    v_showValueText = v_opt_23.clone();
    v_r_24 = p_WidgetColorful_getColorString(&[], &[v_value.clone()])?;
    v_colorString = v_r_24.clone();
    v_port_25 = adapters::port("framework.fragment", &[], "")?;
    if truthy(&V::Bool(truthy(&v_hideTitle))) {
        v_t_30 = V::Null;
    } else {
        v_port_26 = adapters::port("@mui/material/FormLabel.value.FormLabel", &[], "")?;
        v_t_27 = not(&V::Bool(truthy(&v_valid)));
        v_port_28 = adapters::port("framework.element", &[declared_value(proc_value(p_TranslateTitle_TranslateTitle, vec![], "TranslateTitle"), p_TranslateTitle_TranslateTitle as ProcFn), obj(vec![("storeKeys", v_storeKeys.clone()), ("schema", v_schema.clone())])], "")?;
        v_port_29 = adapters::port("framework.element", &[v_port_26.clone(), obj(vec![("error", (if truthy(&v_t_27) { v_showValidity.clone() } else { v_t_27.clone() }))]), v_port_28.clone(), (if truthy(&V::Bool(truthy(&v_required))) { crate::lit!(" *") } else { V::Null })], "")?;
        v_t_30 = v_port_29.clone();
    }
    v_port_31 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
    if truthy(&V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string")))) {
        v_t_36 = v_value.clone();
    } else {
        v_port_32 = adapters::port("immutable.Map.isMap", &[v_value.clone()], "Map.isMap")?;
        if truthy(&V::Bool(truthy(&v_port_32))) {
            if truthy(&{ let t = V::Bool(strict_eq(&v_value, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_value) } }) {
                v_opt_34 = V::Undef;
            } else {
                v_port_33 = adapters::port("immutable.toJS", &[v_value.clone()], "value?.toJS")?;
                v_opt_34 = v_port_33.clone();
            }
            v_t_35 = v_opt_34.clone();
        } else {
            v_t_35 = (if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_value))) { V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("object"))) } else { v_value.clone() })))) { v_value.clone() } else { crate::lit!("") });
        }
        v_t_36 = v_t_35.clone();
    }
    v_port_37 = adapters::port("framework.element", &[v_ColorfulPicker.clone(), obj(vec![("color", v_t_36.clone()), ("onChange", v_handleOnChange.clone()), ("style", v_pickerStyles.clone())])], "")?;
    v_port_38 = adapters::port("framework.element", &[v_port_31.clone(), obj(vec![("style", obj(vec![("display", crate::lit!("flex")), ("width", crate::lit!("100%"))]))]), v_port_37.clone()], "")?;
    if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_showValueText))) { v_value.clone() } else { v_showValueText.clone() })))) {
        v_port_39 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        v_port_40 = adapters::port("@mui/material/Box.value.Box", &[], "")?;
        if truthy(&V::Bool(truthy(&v_colorString))) {
            v_called_41 = method_call(&v_palette, &crate::lit!("getContrastText"), &[v_colorString.clone()], false, false, "palette.getContrastText")?;
            v_t_42 = v_called_41.clone();
        } else {
            v_t_42 = V::Undef;
        }
        v_prop_43 = obj(vec![("display", crate::lit!("inline-flex")), ("alignItems", crate::lit!("center")), ("justifyContent", crate::lit!("center")), ("border", add(&crate::lit!("1px solid "), &member(&v_palette, &crate::lit!("divider"))?)?), ("fontSize", crate::lit!("14px")), ("lineHeight", n(0.0_f64)), ("height", crate::lit!("18px")), ("width", crate::lit!("18px")), ("borderRadius", n(1.0_f64)), ("backgroundColor", v_colorString.clone()), ("color", v_t_42.clone())]);
        v_port_44 = adapters::port("framework.element", &[crate::lit!("span"), V::Null, crate::lit!("a")], "")?;
        v_port_45 = adapters::port("framework.element", &[v_port_40.clone(), obj(vec![("sx", v_prop_43.clone())]), v_port_44.clone()], "")?;
        v_port_46 = adapters::port("@mui/material/FormHelperText.value.FormHelperText", &[], "")?;
        if truthy(&V::Bool(strict_eq(&type_of(&v_value), &crate::lit!("string")))) {
            v_t_51 = v_value.clone();
        } else {
            if truthy(&{ let t = V::Bool(strict_eq(&v_value, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_value) } }) {
                v_opt_48 = V::Undef;
            } else {
                v_port_47 = adapters::port("immutable.map", &[v_value.clone(), proc_value(p_WidgetColorful_WidgetColorful_lambda_18, vec![], "")], "")?;
                v_opt_48 = v_port_47.clone();
            }
            if truthy(&{ let t = V::Bool(strict_eq(&v_value, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_value) } }) {
                v_opt_50 = V::Undef;
            } else {
                v_port_49 = adapters::port("immutable.valueSeq", &[v_opt_48.clone()], "")?;
                v_opt_50 = v_port_49.clone();
            }
            v_t_51 = v_opt_50.clone();
        }
        v_port_52 = adapters::port("framework.element", &[v_port_46.clone(), V::Null, v_t_51.clone()], "")?;
        v_port_53 = adapters::port("framework.element", &[v_port_39.clone(), obj(vec![("ml", n(0.5_f64)), ("sx", obj(vec![("display", crate::lit!("flex")), ("alignItems", crate::lit!("center")), ("gap", n(0.75_f64))]))]), v_port_45.clone(), v_port_52.clone()], "")?;
        v_t_54 = v_port_53.clone();
    } else {
        v_t_54 = V::Null;
    }
    v_port_55 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText, vec![], "ValidityHelperText"), p_ds_material_src_Component_LocaleHelperText_LocaleHelperText_ValidityHelperText as ProcFn), obj(vec![("errors", v_errors.clone()), ("showValidity", v_showValidity.clone()), ("schema", v_schema.clone())])], "")?;
    v_port_56 = adapters::port("framework.element", &[v_port_25.clone(), V::Null, v_t_30.clone(), v_port_38.clone(), v_t_54.clone(), v_port_55.clone()], "")?;
    return Ok(v_port_56.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetColorful_WidgetColorful_lambda_16 (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:36#WidgetColorful_WidgetColorful_lambda_16
pub fn p_WidgetColorful_WidgetColorful_lambda_16(bound: &[V], args: &[V]) -> R {
    let mut v_color = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_onChange = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_storeKeys = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 1) };
    let mut v_schema = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 2) };
    let mut v_required = if bound.is_empty() { arg(args, 4) } else { bound_arg(bound, 3) };
    let mut v_t_18: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_acc_4: V = V::Undef;
    let mut v_i_3: V = V::Undef;
    let mut v_item_6: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_done_8: V = V::Undef;
    let mut v_part_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_k: V = V::Undef;
    let mut v_part_11: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_ret_14: V = V::Undef;
    let mut v_port_15: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_r_17: V = V::Undef;
    let mut v_called_1: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(&v_color), &crate::lit!("string")))) {
        v_t_18 = v_color.clone();
    } else {
        v_port_2 = adapters::port("js.Object.entries", &[v_color.clone()], "Object.entries")?;
        if truthy(&{ let t = not(&V::Bool(strict_eq(&kind_of(&v_port_2), &crate::lit!("list")))); if truthy(&t) { not(&V::Bool(strict_eq(&kind_of(&property(&v_port_2, &crate::lit!("map"))?), &crate::lit!("function")))) } else { t } }) {
            v_port_5 = adapters::port("js.new.TypeError", &[crate::lit!("Object.entries(color).map is not a function")], "")?;
            return Err(v_port_5.clone());
        } else {
            v_acc_4 = arr(vec![]);
            v_i_3 = n(1.0_f64);
            while truthy(&compare("le", &v_i_3, &count(&coalesce(&v_port_2, &arr(vec![])))?)?) {
                v_item_6 = at(&v_port_2, &v_i_3)?;
                v_port_7 = adapters::port("js.iterator", &[v_item_6.clone()], "")?;
                v_done_8 = V::Bool(false);
                v_part_9 = V::Undef;
                if truthy(&not(&v_done_8)) {
                    v_port_10 = adapters::port("js.next", &[v_port_7.clone()], "")?;
                    if truthy(&member(&v_port_10, &crate::lit!("done"))?) {
                        v_done_8 = V::Bool(true);
                    } else {
                        v_part_9 = member(&v_port_10, &crate::lit!("value"))?;
                    }
                }
                v_k = v_part_9.clone();
                v_part_11 = V::Undef;
                if truthy(&not(&v_done_8)) {
                    v_port_12 = adapters::port("js.next", &[v_port_7.clone()], "")?;
                    if truthy(&member(&v_port_12, &crate::lit!("done"))?) {
                        v_done_8 = V::Bool(true);
                    } else {
                        v_part_11 = member(&v_port_12, &crate::lit!("value"))?;
                    }
                }
                v_v = v_part_11.clone();
                if truthy(&not(&v_done_8)) {
                    v_port_13 = adapters::port("js.iteratorClose", &[v_port_7.clone()], "")?;
                }
                v_ret_14 = V::Null;
                if truthy(&V::Bool(true)) {
                    v_port_15 = adapters::port("js.Number.isNaN", &[v_v.clone()], "Number.isNaN")?;
                    if truthy(&v_port_15) {
                        if truthy(&V::Bool(strict_eq(&v_k, &crate::lit!("a")))) {
                            v_v = n(1.0_f64);
                        } else if truthy(&V::Bool(strict_eq(&v_k, &crate::lit!("l")))) {
                            v_v = n(100.0_f64);
                        } else if truthy(&{ let t = { let t = V::Bool(strict_eq(&v_k, &crate::lit!("h"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_k, &crate::lit!("s"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_k, &crate::lit!("v"))) } }) {
                            v_v = n(0.0_f64);
                        } else if truthy(&{ let t = { let t = V::Bool(strict_eq(&v_k, &crate::lit!("r"))); if truthy(&t) { t } else { V::Bool(strict_eq(&v_k, &crate::lit!("g"))) } }; if truthy(&t) { t } else { V::Bool(strict_eq(&v_k, &crate::lit!("b"))) } }) {
                            v_v = n(0.0_f64);
                        }
                    }
                    v_ret_14 = arr(vec![v_k.clone(), v_v.clone()]);
                }
                v_acc_4 = append(&v_acc_4, &[v_ret_14.clone()])?;
                v_i_3 = add(&v_i_3, &n(1.0_f64))?;
            }
            v_port_16 = adapters::port("js.Object.fromEntries", &[v_acc_4.clone()], "Object.fromEntries")?;
            v_r_17 = p_createMap_fromJSOrdered(&[], &[v_port_16.clone()])?;
            v_t_18 = v_r_17.clone();
        }
    }
    v_called_1 = call_text(&v_onChange, &[obj(vec![("storeKeys", v_storeKeys.clone()), ("scopes", arr(vec![crate::lit!("value")])), ("type", crate::lit!("set")), ("data", obj(vec![("value", v_t_18.clone())])), ("schema", v_schema.clone()), ("required", v_required.clone())])], "onChange")?;
    return Ok(V::Undef);
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetColorful_WidgetColorful_lambda_17 (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:79#WidgetColorful_WidgetColorful_lambda_17
pub fn p_WidgetColorful_WidgetColorful_lambda_17(bound: &[V], args: &[V]) -> R {
    let mut v_valid = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_palette = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 1) };
    let mut v_pickerWidth = if bound.is_empty() { arg(args, 2) } else { bound_arg(bound, 2) };
    let mut v_pickerHeight = if bound.is_empty() { arg(args, 3) } else { bound_arg(bound, 3) };
    return Ok(obj(vec![("borderColor", (if truthy(&V::Bool(truthy(&v_valid))) { member(&v_palette, &crate::lit!("divider"))? } else { member(&member(&v_palette, &crate::lit!("error"))?, &crate::lit!("main"))? })), ("width", (if truthy(&V::Bool(truthy(&v_pickerWidth))) { v_pickerWidth.clone() } else { crate::lit!("100%") })), ("height", v_pickerHeight.clone())]));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// getColorString (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:143#getColorString
pub fn p_WidgetColorful_getColorString(bound: &[V], args: &[V]) -> R {
    let v_value = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_t_6: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_7: V = V::Undef;
    let mut v_port_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_port_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_t_13: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_t_15: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_port_16: V = V::Undef;
    let mut v_port_17: V = V::Undef;
    let mut v_port_18: V = V::Undef;
    let mut v_port_19: V = V::Undef;
    if truthy(&V::Bool(strict_eq(&type_of(v_value), &crate::lit!("string")))) {
        return Ok((*v_value).clone());
    } else {
        v_port_1 = adapters::port("immutable.Map.isMap", &[(*v_value).clone()], "Map.isMap")?;
        if truthy(&V::Bool(truthy(&v_port_1))) {
            v_port_2 = adapters::port("immutable.has", &[(*v_value).clone(), crate::lit!("r")], "value.has")?;
            v_t_4 = v_port_2.clone();
            if truthy(&V::Bool(truthy(&v_t_4))) {
                v_port_3 = adapters::port("immutable.has", &[(*v_value).clone(), crate::lit!("g")], "value.has")?;
                v_t_4 = v_port_3.clone();
            }
            v_t_6 = v_t_4.clone();
            if truthy(&V::Bool(truthy(&v_t_6))) {
                v_port_5 = adapters::port("immutable.has", &[(*v_value).clone(), crate::lit!("b")], "value.has")?;
                v_t_6 = v_port_5.clone();
            }
            if truthy(&V::Bool(truthy(&v_t_6))) {
                v_port_7 = adapters::port("immutable.get", &[(*v_value).clone(), crate::lit!("r")], "value.get")?;
                v_port_8 = adapters::port("immutable.get", &[(*v_value).clone(), crate::lit!("g")], "value.get")?;
                v_port_9 = adapters::port("immutable.get", &[(*v_value).clone(), crate::lit!("b")], "value.get")?;
                v_port_10 = adapters::port("immutable.get", &[(*v_value).clone(), crate::lit!("a"), n(1.0_f64)], "value.get")?;
                return Ok(add(&add(&add(&add(&add(&add(&add(&add(&crate::lit!("rgb("), &string_of(&v_port_7)?)?, &crate::lit!(", "))?, &string_of(&v_port_8)?)?, &crate::lit!(", "))?, &string_of(&v_port_9)?)?, &crate::lit!(", "))?, &string_of(&v_port_10)?)?, &crate::lit!(")"))?);
            } else {
                v_port_11 = adapters::port("immutable.has", &[(*v_value).clone(), crate::lit!("h")], "value.has")?;
                v_t_13 = v_port_11.clone();
                if truthy(&V::Bool(truthy(&v_t_13))) {
                    v_port_12 = adapters::port("immutable.has", &[(*v_value).clone(), crate::lit!("s")], "value.has")?;
                    v_t_13 = v_port_12.clone();
                }
                v_t_15 = v_t_13.clone();
                if truthy(&V::Bool(truthy(&v_t_15))) {
                    v_port_14 = adapters::port("immutable.has", &[(*v_value).clone(), crate::lit!("l")], "value.has")?;
                    v_t_15 = v_port_14.clone();
                }
                if truthy(&V::Bool(truthy(&v_t_15))) {
                    v_port_16 = adapters::port("immutable.get", &[(*v_value).clone(), crate::lit!("h")], "value.get")?;
                    v_port_17 = adapters::port("immutable.get", &[(*v_value).clone(), crate::lit!("s")], "value.get")?;
                    v_port_18 = adapters::port("immutable.get", &[(*v_value).clone(), crate::lit!("l")], "value.get")?;
                    v_port_19 = adapters::port("immutable.get", &[(*v_value).clone(), crate::lit!("a"), n(1.0_f64)], "value.get")?;
                    return Ok(add(&add(&add(&add(&add(&add(&add(&add(&crate::lit!("hsl("), &string_of(&v_port_16)?)?, &crate::lit!(", "))?, &string_of(&v_port_17)?)?, &crate::lit!("%, "))?, &string_of(&v_port_18)?)?, &crate::lit!("%, "))?, &string_of(&v_port_19)?)?, &crate::lit!(")"))?);
                }
            }
        }
        return Ok(V::Undef);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// WidgetColorful_WidgetColorful_lambda_18 (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:130#WidgetColorful_WidgetColorful_lambda_18
pub fn p_WidgetColorful_WidgetColorful_lambda_18(bound: &[V], args: &[V]) -> R {
    let v_val = args.get(0).unwrap_or(&V::Undef);
    let v_k = args.get(1).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    v_port_1 = adapters::port("framework.element", &[crate::lit!("span"), obj(vec![("key", (*v_k).clone())]), (*v_k).clone(), crate::lit!(": "), (*v_val).clone(), crate::lit!(" ")], "")?;
    return Ok(v_port_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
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
