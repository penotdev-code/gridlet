//! Gridlet engine: word-grid generation and workshop files.
//!
//! The same crate is compiled twice:
//!   * to WebAssembly (`wasm-pack … --no-default-features`) for the instant
//!     grid search in the browser;
//!   * natively, with the `atelier` feature, for the `gridlet` command-line
//!     tool and, later, the server that re-validates orders and produces the
//!     workshop files.
//!
//! Modules:
//!   * [`generate`] enumerates grids from a list of words;
//!   * `glyph` letter outlines from the embedded fonts (atelier);
//!   * `pieces` one cut tile per letter, laid out on laser sheets (atelier);
//!   * `frame` standard frame sizes and tile fitting (atelier);
//!   * `gcode` G-code for GRBL lasers, one file per sheet (atelier);
//!   * `template` the printable 1:1 gluing template, as PDF (atelier);
//!   * `files` every workshop file of an order at once, also exported to
//!     WebAssembly for the admin page (atelier).

pub mod generate;
#[cfg(feature = "atelier")]
pub mod frame;
#[cfg(feature = "atelier")]
pub mod gcode;
#[cfg(feature = "atelier")]
pub mod glyph;
#[cfg(feature = "atelier")]
pub mod pieces;
#[cfg(feature = "atelier")]
pub mod template;
#[cfg(feature = "atelier")]
pub mod files;

pub use generate::{generate, sort_aesthetic, CellOut, GenerateInput, GridOut, Output, WordDir, WordSpec};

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
