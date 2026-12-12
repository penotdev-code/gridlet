//! Gridlet engine: word-grid generation and laser-ready rendering.
//!
//! The same crate is compiled twice:
//!   * to WebAssembly (`wasm-pack`) for the instant preview in the browser;
//!   * natively, for the `gridlet` command-line tool and, later, the server
//!     that re-validates orders and produces the cutting files.
//!
//! Modules:
//!   * [`generate`] enumerates grids from a list of words;
//!   * [`render`] turns a grid into a millimetre-accurate SVG plate;
//!   * [`outline`] computes the plate's cut outline.

pub mod generate;
pub mod outline;
pub mod render;

pub use generate::{generate, sort_aesthetic, CellOut, GenerateInput, GridOut, Output, WordDir, WordSpec};
pub use render::{render_svg, OutlineShape, RenderOptions, RenderOutput, RenderStyle};

use serde::Deserialize;
use wasm_bindgen::prelude::*;

/// Generate crossword grids. `input` matches `GenerateInput`; the result matches
/// `Output`.
#[wasm_bindgen]
pub fn generate_grid(input: JsValue) -> Result<JsValue, JsValue> {
    let parsed: GenerateInput =
        serde_wasm_bindgen::from_value(input).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = generate(parsed);
    serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}

#[derive(Deserialize)]
struct RenderInput {
    grid: GridOut,
    #[serde(default)]
    options: RenderOptions,
}

/// Render a grid as an SVG plate. `input` is `{ grid, options }`; the result
/// matches `RenderOutput` (`{ svg, width, height, fits }`, sizes in mm).
#[wasm_bindgen]
pub fn render_grid_svg(input: JsValue) -> Result<JsValue, JsValue> {
    let parsed: RenderInput =
        serde_wasm_bindgen::from_value(input).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let result = render_svg(&parsed.grid, &parsed.options);
    serde_wasm_bindgen::to_value(&result).map_err(|e| JsValue::from_str(&e.to_string()))
}
