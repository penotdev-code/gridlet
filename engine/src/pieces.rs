//! Workshop files for the "one tile per letter" product.
//!
//! Every letter of the grid is cut as its own square of MDF and engraved;
//! the tiles are then glued side by side onto a backing board using the paper
//! template (see [`crate::template`]). This module lays the tiles out on as
//! few laser sheets as possible and writes one SVG per sheet.
//!
//! SVG conventions (millimetres, `width="…mm"`):
//!   * `#000000` filled paths — engrave (letters, Scrabble points), listed first;
//!   * `#FF0000` hairlines — cut (tile outlines), listed last so pieces are
//!     only freed once engraved.
//! LaserGRBL applies one setting per imported file, so each sheet is also
//! available as an engrave-only and a cut-only SVG with identical placement.

use crate::generate::{normalize_char, GridOut};
use crate::glyph::{f, glyph_centered, scrabble_points, text_right, to_svg_path, FontChoice, Seg};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TileMode {
    /// The letter alone.
    #[default]
    Simple,
    /// The letter plus its Scrabble value in the bottom-right corner.
    Scrabble,
}

/// What each tile looks like (millimetres).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct TileOptions {
    /// Side of one square tile.
    pub cell_size: f64,
    /// Capital-letter height as a fraction of `cell_size`.
    pub letter_ratio: f64,
    pub font: FontChoice,
    pub mode: TileMode,
    /// Corner radius of each cut tile.
    pub corner_radius: f64,
    /// Space left between tiles once glued (template only).
    pub assembly_gap: f64,
}

impl Default for TileOptions {
    fn default() -> Self {
        TileOptions {
            cell_size: 20.0,
            letter_ratio: 0.56,
            font: FontChoice::Moderne,
            mode: TileMode::Simple,
            corner_radius: 1.5,
            assembly_gap: 2.0,
        }
    }
}

/// The material sheet placed on the laser bed (millimetres).
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct SheetOptions {
    pub width: f64,
    pub height: f64,
    /// Unused border along every edge of the sheet.
    pub margin: f64,
    /// Material left between two tiles.
    pub spacing: f64,
    /// Stroke width of cut lines.
    pub hairline: f64,
}

impl Default for SheetOptions {
    fn default() -> Self {
        // NEJE Master 2S Max bed: 460 × 810 mm.
        SheetOptions { width: 460.0, height: 810.0, margin: 5.0, spacing: 1.5, hairline: 0.1 }
    }
}

/// One tile to cut.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tile {
    pub ch: String,
    /// Position in the grid (for the template).
    pub row: i32,
    pub col: i32,
}

/// One laser sheet.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sheet {
    /// Engrave + cut, colour-coded.
    pub svg: String,
    /// Engrave operations only.
    pub engrave_svg: String,
    /// Cut operations only.
    pub cut_svg: String,
    pub tiles: usize,
    /// Height actually used on the sheet, from its top edge (mm).
    pub used_height: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Workshop {
    pub sheets: Vec<Sheet>,
    pub tile_count: usize,
    /// Tiles that fit on one sheet.
    pub per_sheet: usize,
    /// Size of the assembled grid (mm).
    pub grid_width: f64,
    pub grid_height: f64,
}

/// Tiles of a grid, grouped by letter (identical letters are interchangeable
/// when gluing, so grouping them makes sorting the pieces easy).
pub fn tiles_of(grid: &GridOut) -> Vec<Tile> {
    let mut tiles: Vec<Tile> = grid
        .cells
        .iter()
        .map(|c| Tile { ch: c.ch.clone(), row: c.row, col: c.col })
        .collect();
    tiles.sort_by(|a, b| {
        let ka: String = a.ch.chars().map(normalize_char).collect();
        let kb: String = b.ch.chars().map(normalize_char).collect();
        ka.cmp(&kb).then(a.ch.cmp(&b.ch)).then((a.row, a.col).cmp(&(b.row, b.col)))
    });
    tiles
}

/// Engraving of one tile whose top-left corner is `(x, y)`.
pub fn tile_engraving(face: &ttf_parser::Face, ch: &str, x: f64, y: f64, opts: &TileOptions) -> Vec<Seg> {
    let s = opts.cell_size;
    let h = s * opts.letter_ratio * opts.font.optical_boost();
    let mut segs = Vec::new();
    let Some(c) = ch.chars().next() else { return segs };
    match opts.mode {
        TileMode::Simple => segs.extend(glyph_centered(face, c, x + s / 2.0, y + s / 2.0, h, s * 0.8)),
        TileMode::Scrabble => {
            segs.extend(glyph_centered(face, c, x + s * 0.46, y + s * 0.47, h, s * 0.72));
            if let Some(p) = scrabble_points(c) {
                let ph = s * 0.15;
                segs.extend(text_right(face, &p.to_string(), x + s * 0.9, y + s * 0.9, ph));
            }
        }
    }
    segs
}

pub fn rounded_square_segs(x: f64, y: f64, s: f64, r: f64) -> Vec<Seg> {
    // Quarter circles as cubic Béziers (k = 0.5523).
    let r = r.clamp(0.0, s / 2.0);
    let k = 0.552_284_75 * r;
    let (x1, y1) = (x + s, y + s);
    vec![
        Seg::Move(x + r, y),
        Seg::Line(x1 - r, y),
        Seg::Cubic(x1 - r + k, y, x1, y + r - k, x1, y + r),
        Seg::Line(x1, y1 - r),
        Seg::Cubic(x1, y1 - r + k, x1 - r + k, y1, x1 - r, y1),
        Seg::Line(x + r, y1),
        Seg::Cubic(x + r - k, y1, x, y1 - r + k, x, y1 - r),
        Seg::Line(x, y + r),
        Seg::Cubic(x, y + r - k, x + r - k, y, x + r, y),
        Seg::Close,
    ]
}

/// Rounded square outline as SVG path data.
fn rounded_square(x: f64, y: f64, s: f64, r: f64) -> String {
    let r = r.clamp(0.0, s / 2.0);
    if r == 0.0 {
        return format!("M{} {}h{}v{}h{}Z", f(x), f(y), f(s), f(s), f(-s));
    }
    let e = s - 2.0 * r;
    format!(
        "M{} {}h{}a{r} {r} 0 0 1 {r} {r}v{}a{r} {r} 0 0 1 {nr} {r}h{}a{r} {r} 0 0 1 {nr} {nr}v{}a{r} {r} 0 0 1 {r} {nr}Z",
        f(x + r),
        f(y),
        f(e),
        f(e),
        f(-e),
        f(-e),
        r = f(r),
        nr = f(-r)
    )
}

fn svg_doc(w: f64, h: f64, title: &str, body: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\" \
width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\"><title>{title}</title>{body}</svg>",
        w = f(w),
        h = f(h)
    )
}

/// Where each tile goes on the laser sheets: for each sheet, the tiles with
/// the top-left corner of their square (mm, y down), and the number of tiles
/// one sheet holds.
pub fn placements(
    grid: &GridOut,
    tile: &TileOptions,
    sheet: &SheetOptions,
) -> Result<(Vec<Vec<(Tile, f64, f64)>>, usize), String> {
    let s = tile.cell_size;
    if s <= 0.0 {
        return Err("la taille de case doit être positive".into());
    }
    let pitch = s + sheet.spacing.max(0.0);
    let usable_w = sheet.width - 2.0 * sheet.margin;
    let usable_h = sheet.height - 2.0 * sheet.margin;
    let cols = ((usable_w + sheet.spacing) / pitch).floor() as usize;
    let rows = ((usable_h + sheet.spacing) / pitch).floor() as usize;
    if cols == 0 || rows == 0 {
        return Err(format!(
            "une case de {} mm ne tient pas sur une plaque de {} × {} mm",
            f(s),
            f(sheet.width),
            f(sheet.height)
        ));
    }
    let per_sheet = cols * rows;
    let sheets = tiles_of(grid)
        .chunks(per_sheet)
        .map(|chunk| {
            chunk
                .iter()
                .enumerate()
                .map(|(i, t)| {
                    let (r, c) = (i / cols, i % cols);
                    (t.clone(), sheet.margin + c as f64 * pitch, sheet.margin + r as f64 * pitch)
                })
                .collect()
        })
        .collect();
    Ok((sheets, per_sheet))
}

/// Bottom of the last row of tiles on a sheet, from the sheet's top edge (mm).
pub fn used_height(placed: &[(Tile, f64, f64)], tile: &TileOptions) -> f64 {
    placed.iter().map(|(_, _, y)| y + tile.cell_size).fold(0.0, f64::max)
}

/// Lay the grid's tiles out on laser sheets.
pub fn workshop(grid: &GridOut, tile: &TileOptions, sheet: &SheetOptions) -> Result<Workshop, String> {
    let s = tile.cell_size;
    let (layout, per_sheet) = placements(grid, tile, sheet)?;
    let face = tile.font.face();
    let hl = f(sheet.hairline.max(0.01));

    let mut sheets = Vec::new();
    for chunk in &layout {
        let mut engrave = String::new();
        let mut cut = String::new();
        for (t, x, y) in chunk {
            let (x, y) = (*x, *y);
            let segs = tile_engraving(&face, &t.ch, x, y, tile);
            if !segs.is_empty() {
                engrave.push_str(&format!("<path d=\"{}\"/>", to_svg_path(&segs)));
            }
            cut.push_str(&format!("<path d=\"{}\"/>", rounded_square(x, y, s, tile.corner_radius)));
        }
        let engrave_g = format!(
            "<g id=\"gravure\" inkscape:groupmode=\"layer\" inkscape:label=\"Gravure\" fill=\"#000000\" stroke=\"none\">{engrave}</g>"
        );
        let cut_g = format!(
            "<g id=\"decoupe\" inkscape:groupmode=\"layer\" inkscape:label=\"D\u{e9}coupe\" fill=\"none\" stroke=\"#FF0000\" stroke-width=\"{hl}\">{cut}</g>"
        );
        let n = sheets.len() + 1;
        let title = format!("Gridlet plaque {n}, {} lettres", chunk.len());
        sheets.push(Sheet {
            svg: svg_doc(sheet.width, sheet.height, &title, &format!("{engrave_g}{cut_g}")),
            engrave_svg: svg_doc(sheet.width, sheet.height, &format!("{title} (gravure)"), &engrave_g),
            cut_svg: svg_doc(sheet.width, sheet.height, &format!("{title} (d\u{e9}coupe)"), &cut_g),
            tiles: chunk.len(),
            used_height: used_height(chunk, tile),
        });
    }

    let gap = tile.assembly_gap.max(0.0);
    Ok(Workshop {
        tile_count: grid.cells.len(),
        per_sheet,
        grid_width: grid.cols as f64 * (s + gap) - gap,
        grid_height: grid.rows as f64 * (s + gap) - gap,
        sheets,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::{generate, GenerateInput, WordDir, WordSpec};

    fn grid(words: &[&str]) -> GridOut {
        generate(GenerateInput {
            words: words
                .iter()
                .map(|t| WordSpec { text: t.to_string(), direction: WordDir::Both })
                .collect(),
            gap: 1,
        })
        .grids
        .remove(0)
    }

    #[test]
    fn one_cut_and_one_engraving_per_tile() {
        let g = grid(&["Paul", "Camille", "Arthur"]);
        let w = workshop(&g, &TileOptions::default(), &SheetOptions::default()).unwrap();
        assert_eq!(w.sheets.len(), 1);
        assert_eq!(w.tile_count, g.cells.len());
        let s = &w.sheets[0];
        assert_eq!(s.cut_svg.matches("<path").count(), g.cells.len());
        assert_eq!(s.engrave_svg.matches("<path").count(), g.cells.len());
        // Engraving comes before cutting in the combined file.
        assert!(s.svg.find("id=\"gravure\"").unwrap() < s.svg.find("id=\"decoupe\"").unwrap());
        assert!(s.svg.contains("width=\"460mm\""));
    }

    #[test]
    fn spills_onto_more_sheets_when_needed() {
        let g = grid(&["Etienne", "Odile", "Bertrand", "Louis", "Thomas", "Marie-Claire", "Paul"]);
        let sheet = SheetOptions { width: 100.0, height: 100.0, ..Default::default() };
        let w = workshop(&g, &TileOptions::default(), &sheet).unwrap();
        // 100 mm sheet, 5 mm margins, 20 mm tiles + 1.5 mm: 4 × 4 per sheet.
        assert_eq!(w.per_sheet, 16);
        assert_eq!(w.sheets.len(), (g.cells.len() + 15) / 16);
        assert_eq!(w.sheets.iter().map(|s| s.tiles).sum::<usize>(), g.cells.len());
    }

    #[test]
    fn scrabble_adds_points() {
        let g = grid(&["Paul", "Camille"]);
        let simple = workshop(&g, &TileOptions::default(), &SheetOptions::default()).unwrap();
        let scrabble = workshop(
            &g,
            &TileOptions { mode: TileMode::Scrabble, ..Default::default() },
            &SheetOptions::default(),
        )
        .unwrap();
        assert!(scrabble.sheets[0].engrave_svg.len() > simple.sheets[0].engrave_svg.len());
    }

    #[test]
    fn tiles_are_grouped_by_letter() {
        let g = grid(&["Anna", "Nina"]);
        let letters: String = tiles_of(&g).iter().map(|t| t.ch.clone()).collect();
        let mut sorted: Vec<char> = letters.chars().collect();
        sorted.sort();
        assert_eq!(letters, sorted.into_iter().collect::<String>());
    }

    #[test]
    fn too_small_sheet_is_an_error() {
        let g = grid(&["Paul", "Camille"]);
        let sheet = SheetOptions { width: 20.0, height: 20.0, ..Default::default() };
        assert!(workshop(&g, &TileOptions::default(), &sheet).is_err());
    }
}
