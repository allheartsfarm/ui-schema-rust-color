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
    let mut v_onChange = crate::rt::Lv::of((adapters::derived_fn(&[proc_value(p_ao_screen_host_color_src_index_Screen_lambda_3, vec![v_setStore.clone()], ""), arr(vec![])]) /* state.derived-function */?));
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

/// ao_screen_host_color_src_index_Screen_lambda_3 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:62#ao_screen_host_color_src_index_Screen_lambda_3
pub fn p_ao_screen_host_color_src_index_Screen_lambda_3(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_actions: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_setStore = V::Undef;
    let v_setStore: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_setStore) };
    return Ok((call_text(&v_setStore, &[proc_value(p_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4, vec![v_actions.clone()], "")], "setStore")?));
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
        crate::rt::put_v(&mut *v_field_8, merge_then(&[v_value_6.clone(), v_fields_7.clone()], vec![("ColorTwitterStatic", declared_value(proc_value(p_Twitter_ColorTwitterStatic, vec![], "ColorTwitterStatic"), p_Twitter_ColorTwitterStatic as ProcFn)), ("ColorSketchStatic", declared_value(proc_value(p_Sketch_ColorSketchStatic, vec![], "ColorSketchStatic"), p_Sketch_ColorSketchStatic as ProcFn)), ("ColorSketchDialog", declared_value(proc_value(p_Sketch_ColorSketchDialog, vec![], "ColorSketchDialog"), p_Sketch_ColorSketchDialog as ProcFn)), ("Colorful", declared_value(proc_value(p_ao_screen_host_color_src_index_ColorfulHex, vec![], "ColorfulHex"), p_ao_screen_host_color_src_index_ColorfulHex as ProcFn)), ("ColorfulHsla", declared_value(proc_value(p_ao_screen_host_color_src_index_ColorfulHslaBase, vec![], "ColorfulHslaBase"), p_ao_screen_host_color_src_index_ColorfulHslaBase as ProcFn)), ("ColorfulRgba", declared_value(proc_value(p_ao_screen_host_color_src_index_ColorfulRgbaBase, vec![], "ColorfulRgbaBase"), p_ao_screen_host_color_src_index_ColorfulRgbaBase as ProcFn))])?);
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

/// ao_screen_host_color_src_index_Screen_lambda_3_lambda_4 (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:62#ao_screen_host_color_src_index_Screen_lambda_3_lambda_4
pub fn p_ao_screen_host_color_src_index_Screen_lambda_3_lambda_4(bound: &[V], args: &[V]) -> R {
    let ao_undef = V::Undef;
    let v_prev: &V = (if bound.is_empty() { args.get(0) } else { args.get(0) }).unwrap_or(&ao_undef);
    let mut ao_h_actions = V::Undef;
    let v_actions: &V = if bound.is_empty() { args.get(1).unwrap_or(&ao_undef) } else { bound_lent(bound, 0, &mut ao_h_actions) };
    return Ok((call_text(&(call_text(&(p_storeUpdater_storeUpdater_value(&[], &[])?), &[v_actions.clone()], "fn_1")?), &[v_prev.clone()], "called_2")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorfulHex (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:39#ColorfulHex
pub fn p_ao_screen_host_color_src_index_ColorfulHex(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::color_port("react-colorful.value.HexColorPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_list(&[obj_lit(vec![("ColorfulPicker", v_port_1.clone())]), (*v_props).clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorfulHslaBase (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:40#ColorfulHslaBase
pub fn p_ao_screen_host_color_src_index_ColorfulHslaBase(bound: &[V], args: &[V]) -> R {
    let v_props = args.get(0).unwrap_or(&V::Undef);
    let mut v_port_1 = crate::rt::Lv::of(adapters::color_port("react-colorful.value.HslaColorPicker", &[], "")?);
    return Ok((adapters::port("framework.element", &[declared_value(proc_value(p_WidgetColorful_WidgetColorful, vec![], "WidgetColorful"), p_WidgetColorful_WidgetColorful as ProcFn), merge_list(&[obj_lit(vec![("ColorfulPicker", v_port_1.clone())]), (*v_props).clone()])?], "")?));
    #[allow(unreachable_code)]
    Ok(V::Undef)
}

/// ColorfulRgbaBase (packages/ao-screen-host-color/src/index.tsx)
/// @origin @ui-schema/ao-screen-host-color@0.0.0/index.tsx:41#ColorfulRgbaBase
pub fn p_ao_screen_host_color_src_index_ColorfulRgbaBase(bound: &[V], args: &[V]) -> R {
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
