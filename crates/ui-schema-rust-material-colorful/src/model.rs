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
    let mut v_handleOnChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_WidgetColorful_WidgetColorful_lambda_16, vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()], ""), arr(vec![v_onChange.clone(), v_storeKeys.clone(), v_schema.clone(), v_required.clone()])]) /* state.derived-function */?));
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
                crate::rt::put_v(&mut *v_opt_48, (adapters::lib_method("immutable.map", &[v_value.clone(), proc_value(p_WidgetColorful_WidgetColorful_lambda_18, vec![], "")], "")?));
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

/// WidgetColorful_WidgetColorful_lambda_16 (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:36#WidgetColorful_WidgetColorful_lambda_16
pub fn p_WidgetColorful_WidgetColorful_lambda_16(bound: &[V], args: &[V]) -> R {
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

/// WidgetColorful_WidgetColorful_lambda_18 (packages/material-colorful/src/WidgetColorful/WidgetColorful.tsx)
/// @origin @ui-schema/material-colorful@0.0.0/WidgetColorful/WidgetColorful.tsx:130#WidgetColorful_WidgetColorful_lambda_18
pub fn p_WidgetColorful_WidgetColorful_lambda_18(bound: &[V], args: &[V]) -> R {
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
