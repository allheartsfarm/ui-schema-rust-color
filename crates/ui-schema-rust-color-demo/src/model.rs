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

/// Screen (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:59#Screen
pub fn p_ao_screen_host_color_src_index_Screen(bound: &[V], args: &[V]) -> R {
    let v_arg_0 = args.get(0).unwrap_or(&V::Undef);
    let mut v_check_1: V = V::Undef;
    let mut v_part_2: V = V::Undef;
    let mut v_screen: V = V::Undef;
    let mut v_part_3: V = V::Undef;
    let mut v_onStore: V = V::Undef;
    let mut v_part_4: V = V::Undef;
    let mut v_onValidity: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    let mut v_port_6: V = V::Undef;
    let mut v_done_7: V = V::Undef;
    let mut v_part_8: V = V::Undef;
    let mut v_port_9: V = V::Undef;
    let mut v_store: V = V::Undef;
    let mut v_part_10: V = V::Undef;
    let mut v_port_11: V = V::Undef;
    let mut v_setStore: V = V::Undef;
    let mut v_port_12: V = V::Undef;
    let mut v_port_13: V = V::Undef;
    let mut v_schema: V = V::Undef;
    let mut v_port_14: V = V::Undef;
    let mut v_onChange: V = V::Undef;
    let mut v_called_15: V = V::Undef;
    let mut v_v: V = V::Undef;
    let mut v_called_17: V = V::Undef;
    let mut v_t_18: V = V::Undef;
    let mut v_called_16: V = V::Undef;
    let mut v_called_19: V = V::Undef;
    let mut v_called_21: V = V::Undef;
    let mut v_t_22: V = V::Undef;
    let mut v_called_20: V = V::Undef;
    let mut v_value_23: V = V::Undef;
    let mut v_value_24: V = V::Undef;
    let mut v_value_25: V = V::Undef;
    let mut v_port_26: V = V::Undef;
    let mut v_port_27: V = V::Undef;
    let mut v_port_28: V = V::Undef;
    let mut v_port_29: V = V::Undef;
    v_check_1 = destructure(v_arg_0, &crate::lit!("screen"), &V::Null)?;
    v_part_2 = member(v_arg_0, &crate::lit!("screen"))?;
    v_screen = v_part_2.clone();
    v_part_3 = member(v_arg_0, &crate::lit!("onStore"))?;
    v_onStore = v_part_3.clone();
    v_part_4 = member(v_arg_0, &crate::lit!("onValidity"))?;
    v_onValidity = v_part_4.clone();
    v_port_5 = or_not_iterable(adapters::port("react.useState", &[proc_value(p_ao_screen_host_color_src_index_Screen_lambda_1, vec![v_screen.clone()], "")], "React.useState"))?;
    v_port_6 = adapters::port("js.iterator", &[v_port_5.clone()], "")?;
    v_done_7 = V::Bool(false);
    v_part_8 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_9 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_9, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_8 = member(&v_port_9, &crate::lit!("value"))?;
        }
    }
    v_store = v_part_8.clone();
    v_part_10 = V::Undef;
    if truthy(&not(&v_done_7)) {
        v_port_11 = adapters::port("js.next", &[v_port_6.clone()], "")?;
        if truthy(&member(&v_port_11, &crate::lit!("done"))?) {
            v_done_7 = V::Bool(true);
        } else {
            v_part_10 = member(&v_port_11, &crate::lit!("value"))?;
        }
    }
    v_setStore = v_part_10.clone();
    if truthy(&not(&v_done_7)) {
        v_port_12 = adapters::port("js.iteratorClose", &[v_port_6.clone()], "")?;
    }
    v_port_13 = adapters::port("react.useMemo", &[proc_value(p_ao_screen_host_color_src_index_Screen_lambda_2, vec![v_screen.clone()], ""), arr(vec![v_screen.clone()])], "React.useMemo")?;
    v_schema = v_port_13.clone();
    v_port_14 = adapters::port("react.useCallback", &[proc_value(p_ao_screen_host_color_src_index_Screen_lambda_3, vec![v_setStore.clone()], ""), arr(vec![])], "React.useCallback")?;
    v_onChange = v_port_14.clone();
    if truthy(&V::Bool(truthy(&v_onStore))) {
        v_called_15 = method_call(&v_store, &crate::lit!("getValues"), &[], false, false, "store.getValues")?;
        v_v = v_called_15.clone();
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_v))) { member(&v_v, &crate::lit!("toJS"))? } else { v_v.clone() })))) {
            v_called_17 = method_call(&v_v, &crate::lit!("toJS"), &[], false, false, "v.toJS")?;
            v_t_18 = v_called_17.clone();
        } else {
            v_t_18 = (if truthy(&{ let t = V::Bool(strict_eq(&v_v, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_v) } }) { V::Null } else { v_v.clone() });
        }
        v_called_16 = call_text(&v_onStore, &[v_t_18.clone()], "onStore")?;
    }
    if truthy(&V::Bool(truthy(&v_onValidity))) {
        v_called_19 = method_call(&v_store, &crate::lit!("getValidity"), &[], false, false, "store.getValidity")?;
        v_v = v_called_19.clone();
        if truthy(&V::Bool(truthy(&(if truthy(&V::Bool(truthy(&v_v))) { member(&v_v, &crate::lit!("toJS"))? } else { v_v.clone() })))) {
            v_called_21 = method_call(&v_v, &crate::lit!("toJS"), &[], false, false, "v.toJS")?;
            v_t_22 = v_called_21.clone();
        } else {
            v_t_22 = (if truthy(&{ let t = V::Bool(strict_eq(&v_v, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_v) } }) { V::Null } else { v_v.clone() });
        }
        v_called_20 = call_text(&v_onValidity, &[v_t_22.clone()], "onValidity")?;
    }
    v_value_23 = p_ao_screen_host_color_src_index_binding_value(&[], &[])?;
    v_value_24 = p_ao_screen_host_color_src_index_t_value(&[], &[])?;
    v_value_25 = p_ao_screen_host_color_src_index_validate_value(&[], &[])?;
    v_port_26 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetEngine_WidgetEngine, vec![], "WidgetEngine"), p_WidgetEngine_WidgetEngine as ProcFn), obj(vec![("isRoot", V::Bool(true)), ("schema", v_schema.clone())])], "")?;
    v_port_27 = adapters::port("framework.element", &[declared_value(proc_value(p_ds_material_src_GridContainer_GridContainer_GridContainer, vec![], "GridContainer"), p_ds_material_src_GridContainer_GridContainer_GridContainer as ProcFn), V::Null, v_port_26.clone()], "")?;
    v_port_28 = adapters::port("framework.element", &[declared_value(proc_value(p_UIStoreProvider_UIStoreProvider, vec![], "UIStoreProvider"), p_UIStoreProvider_UIStoreProvider as ProcFn), obj(vec![("store", v_store.clone()), ("onChange", v_onChange.clone()), ("showValidity", not(&not(&V::Bool(truthy(&member(&v_screen, &crate::lit!("showValidity"))?)))))]), v_port_27.clone()], "")?;
    v_port_29 = adapters::port("framework.element", &[declared_value(proc_value(p_UIMeta_UIMetaProvider, vec![], "UIMetaProvider"), p_UIMeta_UIMetaProvider as ProcFn), obj(vec![("binding", v_value_23.clone()), ("t", v_value_24.clone()), ("validate", v_value_25.clone())]), v_port_28.clone()], "")?;
    return Ok(v_port_29.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_material_color (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:92#__package_material_color (made once)
pub fn p_ao_screen_host_color_src_index___package_material_color_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_item_2: V = V::Undef;
    let mut v_item_3: V = V::Undef;
    let mut v_item_4: V = V::Undef;
    let mut v_item_5: V = V::Undef;
    let mut v_item_6: V = V::Undef;
    let mut v_item_7: V = V::Undef;
    let mut v_item_8: V = V::Undef;
    let mut v_item_9: V = V::Undef;
    let mut v_item_10: V = V::Undef;
    let mut v_item_11: V = V::Undef;
    let mut v_item_12: V = V::Undef;
    let mut v_item_13: V = V::Undef;
    let mut v_item_14: V = V::Undef;
    let mut v_item_15: V = V::Undef;
    let mut v_item_16: V = V::Undef;
    let mut v_item_17: V = V::Undef;
    let mut v_item_18: V = V::Undef;
    let mut v_item_19: V = V::Undef;
    let mut v_item_20: V = V::Undef;
    let mut v_item_21: V = V::Undef;
    let mut v_item_22: V = V::Undef;
    let mut v_item_23: V = V::Undef;
    let mut v_item_24: V = V::Undef;
    let mut v_item_25: V = V::Undef;
    let mut v_item_26: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_color_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_color_value"))?);
    } else {
        v_value_1 = p_transformers_converters_value(&[], &[])?;
        v_item_2 = declared_value(proc_value(p_Alpha_ColorAlpha, vec![], "ColorAlpha"), p_Alpha_ColorAlpha as ProcFn);
        v_item_3 = declared_value(proc_value(p_ColorBase_ColorBase, vec![], "ColorBase"), p_ColorBase_ColorBase as ProcFn);
        v_item_4 = declared_value(proc_value(p_ColorDialogBase_ColorDialogBase, vec![], "ColorDialogBase"), p_ColorDialogBase_ColorDialogBase as ProcFn);
        v_item_5 = declared_value(proc_value(p_ColorStaticBase_ColorStaticBase, vec![], "ColorStaticBase"), p_ColorStaticBase_ColorStaticBase as ProcFn);
        v_item_6 = declared_value(proc_value(p_restrictColors_restrictColors, vec![], "restrictColors"), p_restrictColors_restrictColors as ProcFn);
        v_item_7 = declared_value(proc_value(p_transformers_convertColor, vec![], "convertColor"), p_transformers_convertColor as ProcFn);
        v_item_8 = declared_value(proc_value(p_Block_ColorBlock, vec![], "ColorBlock"), p_Block_ColorBlock as ProcFn);
        v_item_9 = declared_value(proc_value(p_Circle_ColorCircle, vec![], "ColorCircle"), p_Circle_ColorCircle as ProcFn);
        v_item_10 = declared_value(proc_value(p_Circle_ColorCircleStatic, vec![], "ColorCircleStatic"), p_Circle_ColorCircleStatic as ProcFn);
        v_item_11 = declared_value(proc_value(p_Color_Color, vec![], "Color"), p_Color_Color as ProcFn);
        v_item_12 = declared_value(proc_value(p_Color_ColorDialog, vec![], "ColorDialog"), p_Color_ColorDialog as ProcFn);
        v_item_13 = declared_value(proc_value(p_Color_ColorStatic, vec![], "ColorStatic"), p_Color_ColorStatic as ProcFn);
        v_item_14 = declared_value(proc_value(p_Compact_ColorCompact, vec![], "ColorCompact"), p_Compact_ColorCompact as ProcFn);
        v_item_15 = declared_value(proc_value(p_Hue_ColorHue, vec![], "ColorHue"), p_Hue_ColorHue as ProcFn);
        v_item_16 = declared_value(proc_value(p_Material_ColorMaterial, vec![], "ColorMaterial"), p_Material_ColorMaterial as ProcFn);
        v_item_17 = declared_value(proc_value(p_mergeStyles_mergeStyles, vec![], "mergeStyles"), p_mergeStyles_mergeStyles as ProcFn);
        v_item_18 = declared_value(proc_value(p_Sketch_ColorSketch, vec![], "ColorSketch"), p_Sketch_ColorSketch as ProcFn);
        v_item_19 = declared_value(proc_value(p_Sketch_ColorSketchDialog, vec![], "ColorSketchDialog"), p_Sketch_ColorSketchDialog as ProcFn);
        v_item_20 = declared_value(proc_value(p_Sketch_ColorSketchStatic, vec![], "ColorSketchStatic"), p_Sketch_ColorSketchStatic as ProcFn);
        v_item_21 = declared_value(proc_value(p_Slider_ColorSlider, vec![], "ColorSlider"), p_Slider_ColorSlider as ProcFn);
        v_item_22 = declared_value(proc_value(p_Slider_ColorSliderStatic, vec![], "ColorSliderStatic"), p_Slider_ColorSliderStatic as ProcFn);
        v_item_23 = declared_value(proc_value(p_Swatches_ColorSwatches, vec![], "ColorSwatches"), p_Swatches_ColorSwatches as ProcFn);
        v_item_24 = declared_value(proc_value(p_Twitter_ColorTwitter, vec![], "ColorTwitter"), p_Twitter_ColorTwitter as ProcFn);
        v_item_25 = declared_value(proc_value(p_Twitter_ColorTwitterStatic, vec![], "ColorTwitterStatic"), p_Twitter_ColorTwitterStatic as ProcFn);
        v_item_26 = declared_value(proc_value(p_styleWrapper_styleWrapper, vec![], "styleWrapper"), p_styleWrapper_styleWrapper as ProcFn);
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_color_value"), arr(vec![v_item_2.clone(), v_item_3.clone(), v_item_4.clone(), v_item_5.clone(), v_item_6.clone(), v_value_1.clone(), v_item_7.clone(), v_item_8.clone(), v_item_9.clone(), v_item_10.clone(), v_item_11.clone(), v_item_12.clone(), v_item_13.clone(), v_item_14.clone(), v_item_15.clone(), v_item_16.clone(), v_item_17.clone(), v_item_18.clone(), v_item_19.clone(), v_item_20.clone(), v_item_21.clone(), v_item_22.clone(), v_item_23.clone(), v_item_24.clone(), v_item_25.clone(), v_item_26.clone()])).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index___package_material_color_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// __package_material_colorful (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:94#__package_material_colorful (made once)
pub fn p_ao_screen_host_color_src_index___package_material_colorful_value(bound: &[V], args: &[V]) -> R {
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

/// ao_screen_host_color_src_index_Screen_lambda_1 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:60#ao_screen_host_color_src_index_Screen_lambda_1
pub fn p_ao_screen_host_color_src_index_Screen_lambda_1(bound: &[V], args: &[V]) -> R {
    let mut v_screen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_t_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_r_3: V = V::Undef;
    v_t_1 = member(&v_screen, &crate::lit!("data"))?;
    v_r_2 = p_createMap_createOrdered(&[], &[(if truthy(&{ let t = V::Bool(strict_eq(&v_t_1, &V::Null)); if truthy(&t) { t } else { is_undefined(&v_t_1) } }) { obj(vec![]) } else { v_t_1.clone() })])?;
    v_r_3 = p_UIStore_createStore(&[], &[v_r_2.clone()])?;
    return Ok(v_r_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_color_src_index_Screen_lambda_2 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:61#ao_screen_host_color_src_index_Screen_lambda_2
pub fn p_ao_screen_host_color_src_index_Screen_lambda_2(bound: &[V], args: &[V]) -> R {
    let mut v_screen = if bound.is_empty() { arg(args, 0) } else { bound_arg(bound, 0) };
    let mut v_r_1: V = V::Undef;
    v_r_1 = p_createMap_createOrderedMap(&[], &[member(&v_screen, &crate::lit!("schema"))?])?;
    return Ok(v_r_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_color_src_index_Screen_lambda_3 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:62#ao_screen_host_color_src_index_Screen_lambda_3
pub fn p_ao_screen_host_color_src_index_Screen_lambda_3(bound: &[V], args: &[V]) -> R {
    let mut v_actions = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_setStore = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_called_1: V = V::Undef;
    v_called_1 = call_text(&v_setStore, &[proc_value(p_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4, vec![v_actions.clone()], "")], "setStore")?;
    return Ok(v_called_1.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// binding (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:43#binding (made once)
pub fn p_ao_screen_host_color_src_index_binding_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_field_5: V = V::Undef;
    let mut v_value_6: V = V::Undef;
    let mut v_fields_7: V = V::Undef;
    let mut v_field_8: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index_binding_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_binding_value"))?);
    } else {
        v_value_1 = p_ds_material_src_Binding_Components_Components_bindingComponents_value(&[], &[])?;
        v_value_2 = p_ValidatorPlugin_validatorPlugin_value(&[], &[])?;
        v_value_3 = p_RequiredPlugin_requiredPlugin_value(&[], &[])?;
        v_r_4 = p_SchemaPluginsAdapter_schemaPluginsAdapterBuilder(&[], &[arr(vec![v_value_2.clone(), v_value_3.clone()])])?;
        v_field_5 = arr(vec![declared_value(proc_value(p_DefaultHandler_DefaultHandler, vec![], "DefaultHandler"), p_DefaultHandler_DefaultHandler as ProcFn), v_r_4.clone(), declared_value(proc_value(p_GridItemPlugin_GridItemPlugin, vec![], "GridItemPlugin"), p_GridItemPlugin_GridItemPlugin as ProcFn), declared_value(proc_value(p_ValidityReporter_ValidityReporter, vec![], "ValidityReporter"), p_ValidityReporter_ValidityReporter as ProcFn)]);
        v_value_6 = p_ds_material_src_Binding_WidgetsDefault_WidgetsDefault_widgetsDefault_value(&[], &[])?;
        v_fields_7 = obj(vec![("Color", declared_value(proc_value(p_Color_Color, vec![], "Color"), p_Color_Color as ProcFn)), ("ColorDialog", declared_value(proc_value(p_Color_ColorDialog, vec![], "ColorDialog"), p_Color_ColorDialog as ProcFn)), ("ColorStatic", declared_value(proc_value(p_Color_ColorStatic, vec![], "ColorStatic"), p_Color_ColorStatic as ProcFn)), ("ColorSwatches", declared_value(proc_value(p_Swatches_ColorSwatches, vec![], "ColorSwatches"), p_Swatches_ColorSwatches as ProcFn)), ("ColorCircle", declared_value(proc_value(p_Circle_ColorCircle, vec![], "ColorCircle"), p_Circle_ColorCircle as ProcFn)), ("ColorCompact", declared_value(proc_value(p_Compact_ColorCompact, vec![], "ColorCompact"), p_Compact_ColorCompact as ProcFn)), ("ColorMaterial", declared_value(proc_value(p_Material_ColorMaterial, vec![], "ColorMaterial"), p_Material_ColorMaterial as ProcFn)), ("ColorTwitter", declared_value(proc_value(p_Twitter_ColorTwitter, vec![], "ColorTwitter"), p_Twitter_ColorTwitter as ProcFn)), ("ColorBlock", declared_value(proc_value(p_Block_ColorBlock, vec![], "ColorBlock"), p_Block_ColorBlock as ProcFn)), ("ColorSlider", declared_value(proc_value(p_Slider_ColorSlider, vec![], "ColorSlider"), p_Slider_ColorSlider as ProcFn)), ("ColorAlpha", declared_value(proc_value(p_Alpha_ColorAlpha, vec![], "ColorAlpha"), p_Alpha_ColorAlpha as ProcFn)), ("ColorHue", declared_value(proc_value(p_Hue_ColorHue, vec![], "ColorHue"), p_Hue_ColorHue as ProcFn)), ("ColorSketch", declared_value(proc_value(p_Sketch_ColorSketch, vec![], "ColorSketch"), p_Sketch_ColorSketch as ProcFn)), ("ColorSliderStatic", declared_value(proc_value(p_Slider_ColorSliderStatic, vec![], "ColorSliderStatic"), p_Slider_ColorSliderStatic as ProcFn)), ("ColorCircleStatic", declared_value(proc_value(p_Circle_ColorCircleStatic, vec![], "ColorCircleStatic"), p_Circle_ColorCircleStatic as ProcFn))]);
        v_field_8 = merge_maps(&arr(vec![v_value_6.clone(), v_fields_7.clone(), obj(vec![("ColorTwitterStatic", declared_value(proc_value(p_Twitter_ColorTwitterStatic, vec![], "ColorTwitterStatic"), p_Twitter_ColorTwitterStatic as ProcFn)), ("ColorSketchStatic", declared_value(proc_value(p_Sketch_ColorSketchStatic, vec![], "ColorSketchStatic"), p_Sketch_ColorSketchStatic as ProcFn)), ("ColorSketchDialog", declared_value(proc_value(p_Sketch_ColorSketchDialog, vec![], "ColorSketchDialog"), p_Sketch_ColorSketchDialog as ProcFn)), ("Colorful", declared_value(proc_value(p_ao_screen_host_color_src_index_ColorfulHex, vec![], "ColorfulHex"), p_ao_screen_host_color_src_index_ColorfulHex as ProcFn)), ("ColorfulHsla", declared_value(proc_value(p_ao_screen_host_color_src_index_ColorfulHslaBase, vec![], "ColorfulHslaBase"), p_ao_screen_host_color_src_index_ColorfulHslaBase as ProcFn)), ("ColorfulRgba", declared_value(proc_value(p_ao_screen_host_color_src_index_ColorfulRgbaBase, vec![], "ColorfulRgbaBase"), p_ao_screen_host_color_src_index_ColorfulRgbaBase as ProcFn))])]))?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index_binding_value"), merge_maps(&arr(vec![v_value_1.clone(), obj(vec![("widgetPlugins", v_field_5.clone()), ("widgets", v_field_8.clone()), ("matchWidget", declared_value(proc_value(p_matchWidget_matchWidget, vec![], "matchWidget"), p_matchWidget_matchWidget as ProcFn))])]))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_binding_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// t (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:57#t (made once)
pub fn p_ao_screen_host_color_src_index_t_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index_t_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_t_value"))?);
    } else {
        v_value_1 = p_ao_screen_host_color_src_index_dicEN_value(&[], &[])?;
        v_r_2 = p_makeTranslator_makeTranslator(&[], &[v_value_1.clone(), crate::lit!("en")])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index_t_value"), v_r_2.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_t_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// validate (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:55#validate (made once)
pub fn p_ao_screen_host_color_src_index_validate_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_r_2: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index_validate_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_validate_value"))?);
    } else {
        v_value_1 = p_StandardValidators_standardValidators_value(&[], &[])?;
        v_r_2 = p_Validator_Validator(&[], &[v_value_1.clone()])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index_validate_value"), member(&v_r_2, &crate::lit!("validate"))?).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_validate_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ao_screen_host_color_src_index_Screen_lambda_3_lambda_4 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:62#ao_screen_host_color_src_index_Screen_lambda_3_lambda_4
pub fn p_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4(bound: &[V], args: &[V]) -> R {
    let mut v_prev = if bound.is_empty() { arg(args, 0) } else { arg(args, 0) };
    let mut v_actions = if bound.is_empty() { arg(args, 1) } else { bound_arg(bound, 0) };
    let mut v_fn_1: V = V::Undef;
    let mut v_called_2: V = V::Undef;
    let mut v_called_3: V = V::Undef;
    v_fn_1 = p_storeUpdater_storeUpdater_value(&[], &[])?;
    v_called_2 = call_text(&v_fn_1, &[v_actions.clone()], "fn_1")?;
    v_called_3 = call_text(&v_called_2, &[v_prev.clone()], "called_2")?;
    return Ok(v_called_3.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorfulHex (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:39#ColorfulHex
pub fn p_ao_screen_host_color_src_index_ColorfulHex(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("react-colorful.value.HexColorPicker", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_maps(&arr(vec![obj(vec![("ColorfulPicker", v_port_1.clone())]), (*v_props).clone()]))?], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorfulHslaBase (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:40#ColorfulHslaBase
pub fn p_ao_screen_host_color_src_index_ColorfulHslaBase(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    v_port_1 = adapters::port("react-colorful.value.HslaColorPicker", &[], "")?;
    v_port_2 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_maps(&arr(vec![obj(vec![("ColorfulPicker", v_port_1.clone())]), (*v_props).clone()]))?], "")?;
    return Ok(v_port_2.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorfulRgbaBase (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:41#ColorfulRgbaBase
pub fn p_ao_screen_host_color_src_index_ColorfulRgbaBase(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_called_1: V = V::Undef;
    let mut v_port_2: V = V::Undef;
    let mut v_t_4: V = V::Undef;
    let mut v_port_3: V = V::Undef;
    let mut v_port_5: V = V::Undef;
    v_called_1 = method_call(&member(v_props, &crate::lit!("schema"))?, &crate::lit!("get"), &[crate::lit!("type")], false, false, "props.schema.get")?;
    if truthy(&V::Bool(strict_eq(&v_called_1, &crate::lit!("string")))) {
        v_port_2 = adapters::port("react-colorful.value.RgbaStringColorPicker", &[], "")?;
        v_t_4 = v_port_2.clone();
    } else {
        v_port_3 = adapters::port("react-colorful.value.RgbaColorPicker", &[], "")?;
        v_t_4 = v_port_3.clone();
    }
    v_port_5 = adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_maps(&arr(vec![obj(vec![("ColorfulPicker", v_t_4.clone())]), (*v_props).clone()]))?], "")?;
    return Ok(v_port_5.clone());
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// dicEN (made once)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:56#dicEN (made once)
pub fn p_ao_screen_host_color_src_index_dicEN_value(bound: &[V], args: &[V]) -> R {
    let mut v_value_1: V = V::Undef;
    let mut v_value_2: V = V::Undef;
    let mut v_value_3: V = V::Undef;
    let mut v_r_4: V = V::Undef;
    let mut v_app = app_state();
    if truthy(&has_own(&v_app, &crate::lit!("ao_screen_host_color_src_index_dicEN_value"))?) {
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_dicEN_value"))?);
    } else {
        v_value_1 = p_en_errors_errors_value(&[], &[])?;
        v_value_2 = p_en_labels_labels_value(&[], &[])?;
        v_value_3 = p_en_formats_formats_value(&[], &[])?;
        v_r_4 = p_createMap_createMap(&[], &[obj(vec![("error", v_value_1.clone()), ("labels", merge_maps(&arr(vec![v_value_2.clone()]))?), ("formats", merge_maps(&arr(vec![v_value_3.clone()]))?)])])?;
        let _ = put(&v_app, &crate::lit!("ao_screen_host_color_src_index_dicEN_value"), v_r_4.clone()).map(|_| V::Null)?;
        return Ok(property(&v_app, &crate::lit!("ao_screen_host_color_src_index_dicEN_value"))?);
    }
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// every process by its model id, with its parameter names
pub fn process(id: &str) -> Option<(ProcFn, &'static [&'static str])> {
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
