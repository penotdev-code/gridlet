//! Every workshop file of one order, from its stored configuration.
//!
//! Used by the `gridlet` admin page (WebAssembly build with the `atelier`
//! feature): the order keeps the exact grid and tile options chosen by the
//! customer, so the files can be produced again at any time, identical to
//! what the command-line tool writes.

use crate::gcode::{sheets_gcode, GcodeOptions};
use crate::generate::GridOut;
use crate::pieces::{workshop, SheetOptions, TileOptions};
use crate::template::template_pdf;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

/// What is needed to replay an order.
#[derive(Clone, Debug, Deserialize)]
pub struct FilesInput {
    pub grid: GridOut,
    #[serde(default)]
    pub tile: TileOptions,
    /// Backing board size as hung (mm), for the frame offer.
    #[serde(default)]
    pub board: Option<(f64, f64)>,
    #[serde(default)]
    pub sheet: SheetOptions,
    #[serde(default)]
    pub gcode: GcodeOptions,
    /// Printed on the gluing template and in the G-code header.
    #[serde(default)]
    pub title: String,
}

/// One output file: `text` for SVG, G-code and JSON, `bytes` for the PDF.
#[derive(Clone, Debug, Serialize)]
pub struct OutFile {
    pub name: String,
    pub mime: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", with = "serde_bytes_opt")]
    pub bytes: Option<Vec<u8>>,
}

#[derive(Clone, Debug, Serialize)]
pub struct FilesOutput {
    pub files: Vec<OutFile>,
    pub sheets: usize,
    pub tile_count: usize,
    /// Assembled grid size (mm).
    pub grid_width: f64,
    pub grid_height: f64,
}

/// PDF bytes go to JavaScript as a `Uint8Array`, not an array of numbers.
mod serde_bytes_opt {
    use serde::Serializer;
    pub fn serialize<S: Serializer>(v: &Option<Vec<u8>>, s: S) -> Result<S::Ok, S::Error> {
        match v {
            Some(b) => s.serialize_bytes(b),
            None => s.serialize_none(),
        }
    }
}

fn text(name: String, mime: &'static str, content: String) -> OutFile {
    OutFile { name, mime, text: Some(content), bytes: None }
}

/// Laser sheets (SVG combined / engrave / cut, G-code), gluing template (PDF)
/// and the grid (JSON).
pub fn order_files(input: &FilesInput) -> Result<FilesOutput, String> {
    if input.grid.cells.is_empty() {
        return Err("grille vide".into());
    }
    if !(5.0..=100.0).contains(&input.tile.cell_size) {
        return Err(format!("taille de case invalide : {} mm", input.tile.cell_size));
    }
    let w = workshop(&input.grid, &input.tile, &input.sheet)?;
    let mut files = Vec::new();
    for (i, s) in w.sheets.iter().enumerate() {
        let n = i + 1;
        files.push(text(format!("plaque-{n}.svg"), "image/svg+xml", s.svg.clone()));
        files.push(text(format!("plaque-{n}-gravure.svg"), "image/svg+xml", s.engrave_svg.clone()));
        files.push(text(format!("plaque-{n}-decoupe.svg"), "image/svg+xml", s.cut_svg.clone()));
    }
    let gcodes = sheets_gcode(&input.grid, &input.tile, &input.sheet, &input.gcode, &input.title)?;
    for (i, g) in gcodes.into_iter().enumerate() {
        files.push(text(format!("plaque-{}.gcode", i + 1), "text/plain", g));
    }
    files.push(OutFile {
        name: "gabarit.pdf".into(),
        mime: "application/pdf",
        text: None,
        bytes: Some(template_pdf(&input.grid, &input.tile, &input.title, input.board)),
    });
    let json = serde_json::to_string_pretty(&input.grid).map_err(|e| e.to_string())?;
    files.push(text("grille.json".into(), "application/json", json));
    Ok(FilesOutput {
        files,
        sheets: w.sheets.len(),
        tile_count: w.tile_count,
        grid_width: w.grid_width,
        grid_height: w.grid_height,
    })
}

/// WebAssembly entry point: `input` matches [`FilesInput`], the result
/// [`FilesOutput`].
#[wasm_bindgen]
pub fn workshop_files(input: JsValue) -> Result<JsValue, JsValue> {
    let parsed: FilesInput =
        serde_wasm_bindgen::from_value(input).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let out = order_files(&parsed).map_err(|e| JsValue::from_str(&e))?;
    out.serialize(&serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true))
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{generate, sort_aesthetic, GenerateInput, WordDir, WordSpec};

    #[test]
    fn files_of_an_order() {
        let words = ["PAUL", "LEA"].iter().map(|w| WordSpec { text: w.to_string(), direction: WordDir::Both }).collect();
        let mut out = generate(GenerateInput { words, gap: 1 });
        sort_aesthetic(&mut out.grids);
        let input = FilesInput {
            grid: out.grids[0].clone(),
            tile: TileOptions::default(),
            board: Some((300.0, 300.0)),
            sheet: SheetOptions::default(),
            gcode: GcodeOptions::default(),
            title: "PAUL, LEA".into(),
        };
        let f = order_files(&input).unwrap();
        let names: Vec<&str> = f.files.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["plaque-1.svg", "plaque-1-gravure.svg", "plaque-1-decoupe.svg", "plaque-1.gcode", "gabarit.pdf", "grille.json"]);
        assert_eq!(f.tile_count, 6);
        assert!(f.files[4].bytes.as_ref().unwrap().starts_with(b"%PDF"));
    }

    #[test]
    fn config_from_json_with_defaults() {
        let v = r#"{"grid":{"rows":1,"cols":2,"crossings":0,"letters":2,"words":1,
            "cells":[{"row":0,"col":0,"ch":"O","crossing":false},{"row":0,"col":1,"ch":"K","crossing":false}]},
            "tile":{"cell_size":15,"font":"elegante","mode":"scrabble"}}"#;
        let input: FilesInput = serde_json::from_str(v).unwrap();
        assert_eq!(input.tile.cell_size, 15.0);
        assert_eq!(input.tile.letter_ratio, TileOptions::default().letter_ratio);
        assert!(order_files(&input).is_ok());
    }
}
