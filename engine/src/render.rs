//! Laser-ready SVG rendering of a grid.
//!
//! The SVG is expressed in millimetres (`width="…mm"`, viewBox in mm) so laser
//! software (LightBurn, xTool Creative Space, LaserGRBL, Inkscape) imports it at
//! the exact physical size. Operations are separated by colour, the convention
//! those tools map to layers:
//!
//! | Layer            | Colour    | Operation                    |
//! |------------------|-----------|------------------------------|
//! | `decoupe`        | `#FF0000` | cut through (plate outline)  |
//! | `cases`          | `#0000FF` | vector engrave (cell frames) |
//! | `lettres`        | `#000000` | filled engrave (glyph paths) |
//!
//! Letters are converted to outlines from an embedded font (Poppins SemiBold,
//! SIL Open Font License), so the file never depends on fonts installed on the
//! workshop computer. The `preview` style renders the same geometry as a wood
//! plate for customers: what they see is exactly what gets cut.

use crate::generate::GridOut;
use crate::outline::{f, rounded_path, signed_area, union_loops, Rect};
use serde::{Deserialize, Serialize};
use ttf_parser::{Face, OutlineBuilder};

static FONT: &[u8] = include_bytes!("../fonts/Poppins-SemiBold.ttf");

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OutlineShape {
    /// The plate follows the shape of the words.
    Shape,
    /// A plain rounded rectangle around the grid.
    Rect,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum RenderStyle {
    /// Colour-coded layers for the laser.
    Laser,
    /// Wood-like rendering for the customer preview.
    Preview,
}

/// Physical parameters, all in millimetres.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct RenderOptions {
    /// Side of one letter cell.
    pub cell_size: f64,
    /// Space between two adjacent cells.
    pub cell_spacing: f64,
    /// Corner radius of each engraved cell frame.
    pub cell_radius: f64,
    /// Engrave the frame of each cell.
    pub cell_frames: bool,
    /// Capital-letter height as a fraction of `cell_size`.
    pub letter_ratio: f64,
    /// Material kept around the letters.
    pub margin: f64,
    /// Corner radius of the cut outline.
    pub corner_radius: f64,
    pub outline: OutlineShape,
    /// Keep the plate solid where words enclose an empty area (no inner cut).
    pub fill_holes: bool,
    /// Optional dedication engraved under the grid.
    pub dedication: Option<String>,
    /// Capital height of the dedication text.
    pub dedication_size: f64,
    /// Laser bed limits; when set, `fits` tells whether the plate fits.
    pub max_width: Option<f64>,
    pub max_height: Option<f64>,
    /// Stroke width used for cut and vector-engrave lines.
    pub hairline: f64,
    pub style: RenderStyle,
    /// Prefix for SVG element ids, so several previews can share one page.
    pub id_prefix: String,
}

impl Default for RenderOptions {
    fn default() -> Self {
        RenderOptions {
            cell_size: 20.0,
            cell_spacing: 2.0,
            cell_radius: 2.0,
            cell_frames: true,
            letter_ratio: 0.55,
            margin: 6.0,
            corner_radius: 4.0,
            outline: OutlineShape::Shape,
            fill_holes: true,
            dedication: None,
            dedication_size: 6.0,
            max_width: None,
            max_height: None,
            hairline: 0.1,
            style: RenderStyle::Laser,
            id_prefix: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RenderOutput {
    pub svg: String,
    /// Plate dimensions in millimetres.
    pub width: f64,
    pub height: f64,
    /// `Some(false)` when the plate exceeds `max_width` / `max_height`.
    pub fits: Option<bool>,
}

// ---------------------------------------------------------------------------
// Glyph outlines
// ---------------------------------------------------------------------------

/// Collects a glyph outline as SVG path data, mapping font units to mm.
struct PathSink {
    d: String,
    ox: f64,
    oy: f64,
    k: f64,
}

impl PathSink {
    fn x(&self, x: f32) -> String {
        f(self.ox + x as f64 * self.k)
    }
    fn y(&self, y: f32) -> String {
        f(self.oy - y as f64 * self.k)
    }
}

impl OutlineBuilder for PathSink {
    fn move_to(&mut self, x: f32, y: f32) {
        let s = format!("M{} {}", self.x(x), self.y(y));
        self.d.push_str(&s);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let s = format!("L{} {}", self.x(x), self.y(y));
        self.d.push_str(&s);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let s = format!("Q{} {} {} {}", self.x(x1), self.y(y1), self.x(x), self.y(y));
        self.d.push_str(&s);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let s = format!(
            "C{} {} {} {} {} {}",
            self.x(x1),
            self.y(y1),
            self.x(x2),
            self.y(y2),
            self.x(x),
            self.y(y)
        );
        self.d.push_str(&s);
    }
    fn close(&mut self) {
        self.d.push('Z');
    }
}

fn face() -> Face<'static> {
    Face::parse(FONT, 0).expect("embedded font is valid")
}

fn cap_height(face: &Face) -> f64 {
    face.capital_height()
        .map(|v| v as f64)
        .filter(|&v| v > 0.0)
        .or_else(|| {
            face.glyph_index('H')
                .and_then(|g| face.glyph_bounding_box(g))
                .map(|b| b.y_max as f64)
        })
        .unwrap_or(face.units_per_em() as f64 * 0.7)
}

/// Path for one character centred in the box `(cx, cy)`, capital height `h`,
/// never wider than `max_w`.
fn glyph_in_cell(face: &Face, ch: char, cx: f64, cy: f64, h: f64, max_w: f64) -> Option<String> {
    let gid = face.glyph_index(ch)?;
    let bbox = face.glyph_bounding_box(gid)?;
    let mut k = h / cap_height(face);
    let gw = (bbox.x_max - bbox.x_min) as f64;
    if gw * k > max_w {
        k = max_w / gw;
    }
    let mid_x = (bbox.x_min as f64 + bbox.x_max as f64) / 2.0;
    let mut sink = PathSink {
        d: String::new(),
        ox: cx - mid_x * k,
        oy: cy + cap_height(face) * k / 2.0,
        k,
    };
    face.outline_glyph(gid, &mut sink)?;
    Some(sink.d)
}

/// Path for a line of text, horizontally centred on `cx`, baseline at
/// `baseline`, capital height `h`. Returns the path and its width.
fn text_line(face: &Face, text: &str, cx: f64, baseline: f64, h: f64) -> (String, f64) {
    let k = h / cap_height(face);
    let fallback = face.units_per_em() as f64 * 0.3;
    let advances: Vec<(char, f64)> = text
        .chars()
        .map(|c| {
            let adv = face
                .glyph_index(c)
                .and_then(|g| face.glyph_hor_advance(g))
                .map(|a| a as f64)
                .unwrap_or(fallback);
            (c, adv)
        })
        .collect();
    let width: f64 = advances.iter().map(|(_, a)| a).sum::<f64>() * k;
    let mut x = cx - width / 2.0;
    let mut d = String::new();
    for (c, adv) in advances {
        if let Some(gid) = face.glyph_index(c) {
            let mut sink = PathSink { d: String::new(), ox: x, oy: baseline, k };
            if face.outline_glyph(gid, &mut sink).is_some() {
                d.push_str(&sink.d);
            }
        }
        x += adv * k;
    }
    (d, width)
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

// ---------------------------------------------------------------------------
// Rendering
// ---------------------------------------------------------------------------

/// Render `grid` as an SVG plate according to `opts`.
pub fn render_svg(grid: &GridOut, opts: &RenderOptions) -> RenderOutput {
    let face = face();
    let s = opts.cell_size.max(1.0);
    let g = opts.cell_spacing.max(0.0);
    let pitch = s + g;
    // Margin must at least bridge the spacing between neighbouring cells.
    let m = opts.margin.max(g / 2.0 + 0.5);

    // Cell origins, before shifting everything by the margin.
    let cell_xy = |row: i32, col: i32| (col as f64 * pitch, row as f64 * pitch);

    let grid_w = grid.cols as f64 * pitch - g;
    let grid_h = grid.rows as f64 * pitch - g;

    // Dedication block under the grid.
    let dedication = opts
        .dedication
        .as_ref()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    let ded_h = opts.dedication_size.max(1.0);
    let ded_gap = (m * 0.75).max(ded_h * 0.8);
    let ded_width = dedication
        .as_ref()
        .map(|t| text_line(&face, t, 0.0, 0.0, ded_h).1)
        .unwrap_or(0.0);

    // Plate pieces, in grid coordinates (origin = top-left of first cell).
    let mut rects: Vec<Rect> = Vec::new();
    match opts.outline {
        OutlineShape::Shape => {
            for c in &grid.cells {
                let (x, y) = cell_xy(c.row, c.col);
                rects.push(Rect { x0: x - m, y0: y - m, x1: x + s + m, y1: y + s + m });
            }
        }
        OutlineShape::Rect => {
            rects.push(Rect { x0: -m, y0: -m, x1: grid_w + m, y1: grid_h + m });
        }
    }
    if dedication.is_some() {
        let half = (grid_w.max(ded_width) / 2.0) + m;
        let mid = grid_w / 2.0;
        rects.push(Rect {
            x0: mid - half,
            y0: grid_h - s, // overlaps the bottom row so the base stays attached
            x1: mid + half,
            y1: grid_h + ded_gap + ded_h + m,
        });
    }

    let min_x = rects.iter().map(|r| r.x0).fold(f64::INFINITY, f64::min);
    let min_y = rects.iter().map(|r| r.y0).fold(f64::INFINITY, f64::min);
    let max_x = rects.iter().map(|r| r.x1).fold(f64::NEG_INFINITY, f64::max);
    let max_y = rects.iter().map(|r| r.y1).fold(f64::NEG_INFINITY, f64::max);
    // Small border so the hairline is not clipped by the viewBox.
    let pad = 1.0;
    let (dx, dy) = (pad - min_x, pad - min_y);
    for r in rects.iter_mut() {
        r.x0 += dx;
        r.x1 += dx;
        r.y0 += dy;
        r.y1 += dy;
    }
    let width = max_x - min_x;
    let height = max_y - min_y;
    let doc_w = width + 2.0 * pad;
    let doc_h = height + 2.0 * pad;

    let mut loops = union_loops(&rects, (g * 2.0).max(3.0));
    if opts.fill_holes {
        loops.retain(|l| signed_area(l) > 0.0);
    }
    let outline_d = rounded_path(&loops, opts.corner_radius.max(0.0));

    let mut frames = String::new();
    let mut letters = String::new();
    let r = opts.cell_radius.clamp(0.0, s / 2.0);
    for c in &grid.cells {
        let (x, y) = cell_xy(c.row, c.col);
        let (x, y) = (x + dx, y + dy);
        if opts.cell_frames {
            frames.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"{}\"/>",
                f(x),
                f(y),
                f(s),
                f(s),
                f(r)
            ));
        }
        if let Some(ch) = c.ch.chars().next() {
            if let Some(d) =
                glyph_in_cell(&face, ch, x + s / 2.0, y + s / 2.0, s * opts.letter_ratio, s * 0.8)
            {
                if !d.is_empty() {
                    letters.push_str(&format!("<path d=\"{}\"/>", d));
                }
            }
        }
    }
    if let Some(t) = &dedication {
        let baseline = grid_h + ded_gap + ded_h + dy;
        let (d, _) = text_line(&face, t, grid_w / 2.0 + dx, baseline, ded_h);
        if !d.is_empty() {
            letters.push_str(&format!("<path d=\"{}\"/>", d));
        }
    }

    let hl = f(opts.hairline.max(0.01));
    let px: String = opts
        .id_prefix
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let (cut_attr, frame_attr, letter_attr, defs) = match opts.style {
        RenderStyle::Laser => (
            format!("fill=\"none\" stroke=\"#FF0000\" stroke-width=\"{hl}\""),
            format!("fill=\"none\" stroke=\"#0000FF\" stroke-width=\"{hl}\""),
            "fill=\"#000000\" stroke=\"none\"".to_string(),
            String::new(),
        ),
        RenderStyle::Preview => (
            format!("fill=\"url(#{px}bois)\" stroke=\"#8a5a2b\" stroke-width=\"0.6\" fill-rule=\"evenodd\" filter=\"url(#{px}ombre)\""),
            "fill=\"#00000008\" stroke=\"#7a4a1e\" stroke-opacity=\"0.55\" stroke-width=\"0.35\"".to_string(),
            "fill=\"#4a2a10\" fill-opacity=\"0.9\" stroke=\"none\"".to_string(),
            format!("<defs><linearGradient id=\"{px}bois\" x1=\"0\" y1=\"0\" x2=\"1\" y2=\"0.35\">\
<stop offset=\"0\" stop-color=\"#e9c79a\"/><stop offset=\"0.5\" stop-color=\"#dcb382\"/>\
<stop offset=\"1\" stop-color=\"#e6c191\"/></linearGradient>\
<filter id=\"{px}ombre\" x=\"-5%\" y=\"-5%\" width=\"110%\" height=\"115%\">\
<feDropShadow dx=\"0\" dy=\"0.8\" stdDeviation=\"0.8\" flood-opacity=\"0.25\"/></filter></defs>"),
        ),
    };

    let mut svg = String::new();
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" \
xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\" \
width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\">",
        w = f(doc_w),
        h = f(doc_h)
    ));
    svg.push_str(&format!(
        "<title>Gridlet {} x {} mm</title>",
        f(width),
        f(height)
    ));
    svg.push_str(&defs);
    svg.push_str(&format!(
        "<g id=\"{px}decoupe\" inkscape:groupmode=\"layer\" inkscape:label=\"{}\" {}><path d=\"{}\"/></g>",
        xml_escape("Découpe"),
        cut_attr,
        outline_d
    ));
    if opts.cell_frames {
        svg.push_str(&format!(
            "<g id=\"{px}cases\" inkscape:groupmode=\"layer\" inkscape:label=\"Cases\" {}>{}</g>",
            frame_attr, frames
        ));
    }
    svg.push_str(&format!(
        "<g id=\"{px}lettres\" inkscape:groupmode=\"layer\" inkscape:label=\"Lettres\" {}>{}</g>",
        letter_attr, letters
    ));
    svg.push_str("</svg>");

    let fits = match (opts.max_width, opts.max_height) {
        (None, None) => None,
        (mw, mh) => {
            let ok = |w: f64, h: f64| {
                mw.map_or(true, |v| w <= v) && mh.map_or(true, |v| h <= v)
            };
            // Allow rotating the plate by 90° on the bed.
            Some(ok(width, height) || ok(height, width))
        }
    };

    RenderOutput { svg, width, height, fits }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generate::{generate, GenerateInput, WordDir, WordSpec};

    fn sample_grid() -> GridOut {
        let out = generate(GenerateInput {
            words: ["Paul", "Camille", "Arthur"]
                .iter()
                .map(|t| WordSpec { text: t.to_string(), direction: WordDir::Both })
                .collect(),
            gap: 1,
        });
        out.grids.into_iter().next().unwrap()
    }

    #[test]
    fn dimensions_follow_cell_size() {
        let g = sample_grid();
        let o = RenderOptions { outline: OutlineShape::Rect, ..Default::default() };
        let out = render_svg(&g, &o);
        let expected_w = g.cols as f64 * 22.0 - 2.0 + 2.0 * 6.0;
        assert!((out.width - expected_w).abs() < 1e-6, "{} vs {}", out.width, expected_w);
        assert!(out.svg.contains(&format!("width=\"{}mm\"", f(out.width + 2.0))));
    }

    #[test]
    fn laser_layers_are_colour_coded() {
        let out = render_svg(&sample_grid(), &RenderOptions::default());
        assert!(out.svg.contains("stroke=\"#FF0000\""));
        assert!(out.svg.contains("stroke=\"#0000FF\""));
        assert!(out.svg.contains("fill=\"#000000\""));
        // Letters are outlines, never live text.
        assert!(!out.svg.contains("<text"));
    }

    #[test]
    fn one_glyph_path_per_cell() {
        let g = sample_grid();
        let out = render_svg(&g, &RenderOptions::default());
        let letters = out.svg.split("id=\"lettres\"").nth(1).unwrap();
        assert_eq!(letters.matches("<path").count(), g.cells.len());
    }

    #[test]
    fn accented_letters_and_hyphen_render() {
        let out = generate(GenerateInput {
            words: ["Hélène", "Marie-Claire", "Noël"]
                .iter()
                .map(|t| WordSpec { text: t.to_string(), direction: WordDir::Both })
                .collect(),
            gap: 1,
        });
        let g = &out.grids[0];
        let svg = render_svg(g, &RenderOptions::default()).svg;
        let letters = svg.split("id=\"lettres\"").nth(1).unwrap();
        assert_eq!(letters.matches("<path").count(), g.cells.len());
    }

    #[test]
    fn dedication_adds_height() {
        let g = sample_grid();
        let a = render_svg(&g, &RenderOptions::default());
        let b = render_svg(
            &g,
            &RenderOptions { dedication: Some("Famille Martin 2026".into()), ..Default::default() },
        );
        assert!(b.height > a.height);
    }

    #[test]
    fn fits_checks_bed_size_with_rotation() {
        let g = sample_grid();
        let out = render_svg(&g, &RenderOptions::default());
        let o = RenderOptions {
            max_width: Some(out.height + 1.0),
            max_height: Some(out.width + 1.0),
            ..Default::default()
        };
        assert_eq!(render_svg(&g, &o).fits, Some(true));
        let tiny = RenderOptions { max_width: Some(10.0), max_height: Some(10.0), ..Default::default() };
        assert_eq!(render_svg(&g, &tiny).fits, Some(false));
    }

    #[test]
    fn enclosed_areas_are_filled_unless_asked() {
        // This family list encloses empty areas between the words.
        let out = generate(GenerateInput {
            words: ["Etienne", "Odile", "Bertrand", "Louis", "Thomas", "Marie-Claire", "Paul"]
                .iter()
                .map(|t| WordSpec { text: t.to_string(), direction: WordDir::Both })
                .collect(),
            gap: 1,
        });
        let mut grids = out.grids;
        crate::generate::sort_aesthetic(&mut grids);
        let g = &grids[0];
        let cut = |o: &RenderOptions| {
            let svg = render_svg(g, o).svg;
            let c = svg.split("id=\"decoupe\"").nth(1).unwrap().split("</g>").next().unwrap().to_string();
            c.matches('M').count()
        };
        assert_eq!(cut(&RenderOptions::default()), 1);
        assert!(cut(&RenderOptions { fill_holes: false, ..Default::default() }) > 1);
    }

    #[test]
    fn shape_outline_is_single_closed_path() {
        let out = render_svg(&sample_grid(), &RenderOptions::default());
        let cut = out.svg.split("id=\"decoupe\"").nth(1).unwrap();
        let d = cut.split("d=\"").nth(1).unwrap().split('"').next().unwrap();
        assert_eq!(d.matches('M').count(), 1, "plate should be one piece");
        assert!(d.ends_with('Z'));
    }
}
