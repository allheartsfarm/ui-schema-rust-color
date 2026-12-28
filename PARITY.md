# Parity

How close these crates are to react-color at commit `b52c862`, counted by the release command (`node convert/cli.mjs package release ui-schema-rust-color`) each time the crates are made. A count that falls fails the release.

## Parity per package

Ours of the original's, counted by the release command. Tests: the original's own test cases that run and pass as Rust tests. Exports: each export of the package's source found in the crates. Imports: the crate depends on what its package.json names. Functions: the original's functions with a Rust function. Files: the original's source files, and the Rust modules they are written into today. Model types: the parameters, results and locals of the package's own functions that the model types (annotations and the TypeScript checker).

| Package | Crate | Tests | Exports | Imports | Functions | Plain Rust types | Typed answers checked | Model types | Files |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `@ui-schema/material-color` | `ui-schema-rust-material-color` | 0 of 0 | 26 of 26 | match, 18 of 18 files | 54 of 54 | 0 of 26 | 0 of 0 | 176 of 206 | 18 files in 1 module |
| `@ui-schema/material-colorful` | `ui-schema-rust-material-colorful` | 0 of 0 | 1 of 1 | match, 1 of 1 files | 5 of 5 | 0 of 1 | 0 of 0 | 25 of 33 | 1 files in 1 module |

### Exports without plain Rust types, and why

- `@ui-schema/material-color`: 26 exports are runtime values (V) in Rust; no typed signatures yet
- `@ui-schema/material-colorful`: 1 exports are runtime values (V) in Rust; no typed signatures yet

The original packages ship no test files of their own, so "Tests" has nothing to count. Their behaviour is held instead by the recorded uses below and by the demo's checks.

## Types, recorded uses, JavaScript

| Package | Types | Recorded uses (unique calls) | Replayed on the translated JavaScript | Replayed on Rust | JavaScript files in the crate |
| --- | --- | --- | --- | --- | --- |
| `@ui-schema/material-color` | 0 of 26 | 1081 | 1081 (42 functions) | not yet | 0 |
| `@ui-schema/material-colorful` | 0 of 1 | 48 | 48 (2 functions) | not yet | 0 |

Types: each export's TypeScript signature. In Rust the exports are functions over the runtime's values, so none has a typed signature yet. Recorded uses: the calls recorded while the original's demo and stories ran (the translator's package gate), replayed on the translated JavaScript; replaying them on the Rust crates is not done yet.

## The demo's checks (`cargo test`)

| Test file | Passed | Failed |
| --- | --- | --- |
| `lib` | 0 | 0 |
| `screens` | 2 | 0 |
| `doc` | 0 | 0 |

Screens drawn headlessly: all 2.

## Every original function, by source file and line

| Package | Source | Function | Rust |
| --- | --- | --- | --- |
| `@ui-schema/material-color` | `Alpha/Alpha.tsx:7` | `WrappedAlphaPicker` | `p_Alpha_WrappedAlphaPicker` |
| `@ui-schema/material-color` | `Alpha/Alpha.tsx:16` | `ColorAlpha` | `p_Alpha_ColorAlpha` |
| `@ui-schema/material-color` | `Base/ColorBase/ColorBase.tsx:36` | `ColorCloser` | `p_ColorBase_ColorCloser` |
| `@ui-schema/material-color` | `Base/ColorBase/ColorBase.tsx:41` | `ColorBase_ColorCloser_lambda_10` | `p_ColorBase_ColorCloser_lambda_51` |
| `@ui-schema/material-color` | `Base/ColorBase/ColorBase.tsx:43` | `ColorBase_ColorCloser_lambda_11` | `p_ColorBase_ColorCloser_lambda_52` |
| `@ui-schema/material-color` | `Base/ColorBase/ColorBase.tsx:46` | `PickerPosition` | `p_ColorBase_PickerPosition` |
| `@ui-schema/material-color` | `Base/ColorBase/ColorBase.tsx:52` | `ColorBase` | `p_ColorBase_ColorBase` |
| `@ui-schema/material-color` | `Base/ColorBase/ColorBase.tsx:90` | `ColorBase_ColorBase_lambda_1` | `p_ColorBase_ColorBase_lambda_7` |
| `@ui-schema/material-color` | `Base/ColorBase/ColorBase.tsx:107` | `ColorBase_ColorBase_lambda_2` | `p_ColorBase_ColorBase_lambda_8` |
| `@ui-schema/material-color` | `Base/ColorBase/ColorBase.tsx:118` | `ColorBase_ColorBase_lambda_3` | `p_ColorBase_ColorBase_lambda_9` |
| `@ui-schema/material-color` | `Base/ColorDialogBase/ColorDialogBase.tsx:17` | `ColorDialogDialog` | `p_ColorDialogBase_ColorDialogDialog` |
| `@ui-schema/material-color` | `Base/ColorDialogBase/ColorDialogBase.tsx:18` | `ColorDialogBase_ColorDialogDialog_lambda_14` | `p_ColorDialogBase_ColorDialogDialog_lambda_55` |
| `@ui-schema/material-color` | `Base/ColorDialogBase/ColorDialogBase.tsx:21` | `ColorDialogBase_ColorDialogDialog_lambda_15` | `p_ColorDialogBase_ColorDialogDialog_lambda_56` |
| `@ui-schema/material-color` | `Base/ColorDialogBase/ColorDialogBase.tsx:25` | `ColorDialogBase` | `p_ColorDialogBase_ColorDialogBase` |
| `@ui-schema/material-color` | `Base/ColorStaticBase/ColorStaticBase.tsx:12` | `ColorStaticBase` | `p_ColorStaticBase_ColorStaticBase` |
| `@ui-schema/material-color` | `Base/ColorStaticBase/ColorStaticBase.tsx:30` | `ColorStaticBase_ColorStaticBase_lambda_4` | `p_ColorStaticBase_ColorStaticBase_lambda_10` |
| `@ui-schema/material-color` | `Base/restrictColors/restrictColors.ts:4` | `restrictColors` | `p_restrictColors_restrictColors` |
| `@ui-schema/material-color` | `Base/transformers/transformers.ts:13` | `converters (made once)` | `p_transformers_converters_value` |
| `@ui-schema/material-color` | `Base/transformers/transformers.ts:14` | `transformers_converters_value_lambda_5` | `p_transformers_converters_value_lambda_11` |
| `@ui-schema/material-color` | `Base/transformers/transformers.ts:15` | `transformers_converters_value_lambda_6` | `p_transformers_converters_value_lambda_12` |
| `@ui-schema/material-color` | `Base/transformers/transformers.ts:16` | `transformers_converters_value_lambda_7` | `p_transformers_converters_value_lambda_13` |
| `@ui-schema/material-color` | `Base/transformers/transformers.ts:18` | `transformers_converters_value_lambda_8` | `p_transformers_converters_value_lambda_14` |
| `@ui-schema/material-color` | `Base/transformers/transformers.ts:19` | `transformers_converters_value_lambda_9` | `p_transformers_converters_value_lambda_15` |
| `@ui-schema/material-color` | `Base/transformers/transformers.ts:22` | `convertColor` | `p_transformers_convertColor` |
| `@ui-schema/material-color` | `Block/Block.tsx:7` | `ColorBlock` | `p_Block_ColorBlock` |
| `@ui-schema/material-color` | `Circle/Circle.tsx:9` | `styles` | `p_Circle_styles` |
| `@ui-schema/material-color` | `Circle/Circle.tsx:29` | `ColorCircle` | `p_Circle_ColorCircle` |
| `@ui-schema/material-color` | `Circle/Circle.tsx:42` | `stylesStatic` | `p_Circle_stylesStatic` |
| `@ui-schema/material-color` | `Circle/Circle.tsx:56` | `ColorCircleStatic` | `p_Circle_ColorCircleStatic` |
| `@ui-schema/material-color` | `Color/Color.tsx:9` | `Color` | `p_Color_Color` |
| `@ui-schema/material-color` | `Color/Color.tsx:14` | `chromeStyles` | `p_Color_chromeStyles` |
| `@ui-schema/material-color` | `Color/Color.tsx:25` | `stylesDialog` | `p_Color_stylesDialog` |
| `@ui-schema/material-color` | `Color/Color.tsx:33` | `ColorDialog` | `p_Color_ColorDialog` |
| `@ui-schema/material-color` | `Color/Color.tsx:38` | `stylesStatic` | `p_Color_stylesStatic` |
| `@ui-schema/material-color` | `Color/Color.tsx:47` | `ColorStatic` | `p_Color_ColorStatic` |
| `@ui-schema/material-color` | `Compact/Compact.tsx:7` | `ColorCompact` | `p_Compact_ColorCompact` |
| `@ui-schema/material-color` | `Hue/Hue.tsx:7` | `WrappedHuePicker` | `p_Hue_WrappedHuePicker` |
| `@ui-schema/material-color` | `Hue/Hue.tsx:12` | `ColorHue` | `p_Hue_ColorHue` |
| `@ui-schema/material-color` | `Material/Material.tsx:6` | `ColorMaterial` | `p_Material_ColorMaterial` |
| `@ui-schema/material-color` | `mergeStyles/mergeStyles.ts:3` | `mergeStyles` | `p_mergeStyles_mergeStyles` |
| `@ui-schema/material-color` | `Sketch/Sketch.tsx:10` | `styles` | `p_Sketch_styles` |
| `@ui-schema/material-color` | `Sketch/Sketch.tsx:21` | `ColorSketch` | `p_Sketch_ColorSketch` |
| `@ui-schema/material-color` | `Sketch/Sketch.tsx:36` | `stylesDialog` | `p_Sketch_stylesDialog` |
| `@ui-schema/material-color` | `Sketch/Sketch.tsx:44` | `ColorSketchDialog` | `p_Sketch_ColorSketchDialog` |
| `@ui-schema/material-color` | `Sketch/Sketch.tsx:58` | `stylesStatic` | `p_Sketch_stylesStatic` |
| `@ui-schema/material-color` | `Sketch/Sketch.tsx:70` | `ColorSketchStatic` | `p_Sketch_ColorSketchStatic` |
| `@ui-schema/material-color` | `Slider/Slider.tsx:7` | `ColorSlider` | `p_Slider_ColorSlider` |
| `@ui-schema/material-color` | `Slider/Slider.tsx:22` | `ColorSliderStatic` | `p_Slider_ColorSliderStatic` |
| `@ui-schema/material-color` | `styleWrapper/styleWrapper.tsx:4` | `styleWrapper` | `p_styleWrapper_styleWrapper` |
| `@ui-schema/material-color` | `Swatches/Swatches.tsx:7` | `ColorSwatches` | `p_Swatches_ColorSwatches` |
| `@ui-schema/material-color` | `Twitter/Twitter.tsx:9` | `styles` | `p_Twitter_styles` |
| `@ui-schema/material-color` | `Twitter/Twitter.tsx:38` | `ColorTwitter` | `p_Twitter_ColorTwitter` |
| `@ui-schema/material-color` | `Twitter/Twitter.tsx:51` | `stylesStatic` | `p_Twitter_stylesStatic` |
| `@ui-schema/material-color` | `Twitter/Twitter.tsx:66` | `ColorTwitterStatic` | `p_Twitter_ColorTwitterStatic` |
| `@ui-schema/material-colorful` | `WidgetColorful/WidgetColorful.tsx:29` | `WidgetColorful` | `p_WidgetColorful_WidgetColorful` |
| `@ui-schema/material-colorful` | `WidgetColorful/WidgetColorful.tsx:36` | `WidgetColorful_WidgetColorful_lambda_1` | `p_WidgetColorful_WidgetColorful_lambda_16` |
| `@ui-schema/material-colorful` | `WidgetColorful/WidgetColorful.tsx:79` | `WidgetColorful_WidgetColorful_lambda_2` | `p_WidgetColorful_WidgetColorful_lambda_17` |
| `@ui-schema/material-colorful` | `WidgetColorful/WidgetColorful.tsx:130` | `WidgetColorful_WidgetColorful_lambda_3` | `p_WidgetColorful_WidgetColorful_lambda_18` |
| `@ui-schema/material-colorful` | `WidgetColorful/WidgetColorful.tsx:143` | `getColorString` | `p_WidgetColorful_getColorString` |
