//! G-code for GRBL lasers (NEJE Master 2S Max with LaserGRBL / LightBurn, or
//! the Raspberry Pi launcher in `atelier/pi`).
//!
//! One file per sheet: first the engraving of every tile (letters filled by
//! horizontal back-and-forth lines), then the cut of every tile square, pass
//! after pass. Power uses `M4` (dynamic laser mode, `$32=1`), so the laser
//! dims when the head slows down and goes off on rapid moves and stops.
//!
//! Coordinates: millimetres, origin at the **front-left corner of the used
//! area of the sheet**, X to the right, Y away from the operator. The file
//! starts with `G92 X0 Y0`: place the head on that corner before launching;
//! the offset is cleared at the end (`G92.1`).

use crate::generate::GridOut;
use crate::glyph::Seg;
use crate::pieces::{placements, rounded_square_segs, tile_engraving, used_height, SheetOptions, TileOptions};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(default)]
pub struct GcodeOptions {
    /// `S` value for 100 % power (GRBL `$30`).
    pub s_max: f64,
    /// Engraving: speed (mm/min), power (0–1), distance between lines (mm).
    pub engrave_speed: f64,
    pub engrave_power: f64,
    pub line_step: f64,
    /// Cutting: speed (mm/min), power (0–1), number of passes.
    pub cut_speed: f64,
    pub cut_power: f64,
    pub cut_passes: u32,
}

impl Default for GcodeOptions {
    /// Starting values for 3 mm MDF with a 10 W optical diode: to be tuned on
    /// a scrap piece.
    fn default() -> Self {
        GcodeOptions {
            s_max: 1000.0,
            engrave_speed: 3000.0,
            engrave_power: 0.35,
            line_step: 0.1,
            cut_speed: 300.0,
            cut_power: 1.0,
            cut_passes: 2,
        }
    }
}

type Poly = Vec<(f64, f64)>;

/// Flatten path segments into closed polygons.
pub fn flatten(segs: &[Seg]) -> Vec<Poly> {
    let mut polys: Vec<Poly> = Vec::new();
    let mut cur = (0.0, 0.0);
    let mut poly: Poly = Vec::new();
    let close = |poly: &mut Poly, polys: &mut Vec<Poly>| {
        if poly.len() > 2 {
            polys.push(std::mem::take(poly));
        } else {
            poly.clear();
        }
    };
    for s in segs {
        match *s {
            Seg::Move(x, y) => {
                close(&mut poly, &mut polys);
                cur = (x, y);
                poly.push(cur);
            }
            Seg::Line(x, y) => {
                cur = (x, y);
                poly.push(cur);
            }
            Seg::Quad(qx, qy, x, y) => {
                let (x0, y0) = cur;
                for i in 1..=8 {
                    let t = i as f64 / 8.0;
                    let u = 1.0 - t;
                    poly.push((u * u * x0 + 2.0 * u * t * qx + t * t * x, u * u * y0 + 2.0 * u * t * qy + t * t * y));
                }
                cur = (x, y);
            }
            Seg::Cubic(ax, ay, bx, by, x, y) => {
                let (x0, y0) = cur;
                for i in 1..=12 {
                    let t = i as f64 / 12.0;
                    let u = 1.0 - t;
                    let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    poly.push((a * x0 + b * ax + c * bx + d * x, a * y0 + b * ay + c * by + d * y));
                }
                cur = (x, y);
            }
            Seg::Close => {
                if let Some(&first) = poly.first() {
                    cur = first;
                }
                close(&mut poly, &mut polys);
            }
        }
    }
    close(&mut poly, &mut polys);
    polys
}

/// Horizontal fill lines inside `polys` (even-odd rule), `step` mm apart,
/// alternating direction. Each item is `(y, x_from, x_to)`.
pub fn hatch(polys: &[Poly], step: f64) -> Vec<(f64, f64, f64)> {
    let (mut y0, mut y1) = (f64::MAX, f64::MIN);
    for p in polys {
        for &(_, y) in p {
            y0 = y0.min(y);
            y1 = y1.max(y);
        }
    }
    let mut out = Vec::new();
    if y0 >= y1 || step <= 0.0 {
        return out;
    }
    let mut y = y0 + step / 2.0;
    let mut forward = true;
    while y < y1 {
        let mut xs: Vec<f64> = Vec::new();
        for p in polys {
            for i in 0..p.len() {
                let (ax, ay) = p[i];
                let (bx, by) = p[(i + 1) % p.len()];
                if (ay <= y && y < by) || (by <= y && y < ay) {
                    xs.push(ax + (y - ay) / (by - ay) * (bx - ax));
                }
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mut spans: Vec<(f64, f64)> = xs.chunks_exact(2).map(|c| (c[0], c[1])).collect();
        if !forward {
            spans.reverse();
            spans.iter_mut().for_each(|s| *s = (s.1, s.0));
        }
        out.extend(spans.into_iter().map(|(a, b)| (y, a, b)));
        forward = !forward;
        y += step;
    }
    out
}

fn n(v: f64) -> String {
    let r = (v * 1000.0).round() / 1000.0;
    let s = format!("{r:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// G-code of every sheet of a grid, in order.
pub fn sheets_gcode(
    grid: &GridOut,
    tile: &TileOptions,
    sheet: &SheetOptions,
    g: &GcodeOptions,
    title: &str,
) -> Result<Vec<String>, String> {
    let (layout, _) = placements(grid, tile, sheet)?;
    let face = tile.font.face();
    let total = layout.len();
    Ok(layout
        .iter()
        .enumerate()
        .map(|(i, placed)| {
            // Flip Y: origin at the front-left corner of the used area.
            let h = used_height(placed, tile) + sheet.margin;
            let p = |x: f64, y: f64| format!("X{} Y{}", n(x), n(h - y));
            let s_engrave = n(g.engrave_power.clamp(0.0, 1.0) * g.s_max);
            let s_cut = n(g.cut_power.clamp(0.0, 1.0) * g.s_max);
            let mut o = String::new();
            o.push_str(&format!("; Gridlet - {title} - plaque {}/{total}, {} lettres\n", i + 1, placed.len()));
            o.push_str(&format!(
                "; Zone utilisee : {} x {} mm. Placer la tete au coin AVANT GAUCHE de cette zone.\n",
                n(sheet.width),
                n(h)
            ));
            o.push_str(&format!(
                "; Gravure {} mm/min {} %, pas {} mm ; decoupe {} mm/min {} %, {} passe(s). GRBL $32=1 (mode laser).\n",
                n(g.engrave_speed),
                n(g.engrave_power * 100.0),
                n(g.line_step),
                n(g.cut_speed),
                n(g.cut_power * 100.0),
                g.cut_passes
            ));
            o.push_str("G21\nG90\nM5\nG92 X0 Y0\nM4 S0\n");

            o.push_str("; --- Gravure\n");
            for (t, x, y) in placed {
                let segs = tile_engraving(&face, &t.ch, *x, *y, tile);
                let lines = hatch(&flatten(&segs), g.line_step);
                if lines.is_empty() {
                    continue;
                }
                o.push_str(&format!("; lettre {}\n", t.ch));
                o.push_str(&format!("F{}\n", n(g.engrave_speed)));
                for (ly, a, b) in lines {
                    o.push_str(&format!("G0 {}\nG1 {} S{s_engrave}\n", p(a, ly), p(b, ly)));
                }
            }

            o.push_str("; --- Decoupe\n");
            for pass in 1..=g.cut_passes.max(1) {
                o.push_str(&format!("; passe {pass}\nF{}\n", n(g.cut_speed)));
                for (_, x, y) in placed {
                    for poly in flatten(&rounded_square_segs(*x, *y, tile.cell_size, tile.corner_radius)) {
                        let (sx, sy) = poly[0];
                        o.push_str(&format!("G0 {}\n", p(sx, sy)));
                        for &(px, py) in poly.iter().skip(1).chain(std::iter::once(&poly[0])) {
                            o.push_str(&format!("G1 {} S{s_cut}\n", p(px, py)));
                        }
                    }
                }
            }
            o.push_str("M5\nG0 X0 Y0\nG92.1\n; fin\n");
            o
        })
        .collect())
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
    fn square_is_hatched_edge_to_edge() {
        let sq = vec![vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]];
        let lines = hatch(&sq, 1.0);
        assert_eq!(lines.len(), 10);
        assert_eq!(lines[0], (0.5, 0.0, 10.0));
        assert_eq!(lines[1], (1.5, 10.0, 0.0)); // back and forth
    }

    #[test]
    fn hole_is_left_empty() {
        let outer = vec![(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)];
        let inner = vec![(3.0, 3.0), (7.0, 3.0), (7.0, 7.0), (3.0, 7.0)];
        let lines = hatch(&[outer, inner], 1.0);
        // Rows through the hole are split in two spans.
        assert_eq!(lines.iter().filter(|l| (l.0 - 5.5).abs() < 1e-9).count(), 2);
    }

    #[test]
    fn sheet_gcode_engraves_then_cuts_inside_the_sheet() {
        let g = grid(&["Paul", "Camille", "Arthur"]);
        let files = sheets_gcode(&g, &TileOptions::default(), &SheetOptions::default(), &GcodeOptions::default(), "Test").unwrap();
        assert_eq!(files.len(), 1);
        let gc = &files[0];
        assert!(gc.find("; --- Gravure").unwrap() < gc.find("; --- Decoupe").unwrap());
        assert!(gc.contains("G92 X0 Y0") && gc.trim_end().ends_with("; fin"));
        assert_eq!(gc.matches("; passe ").count(), 2);
        for line in gc.lines().filter(|l| l.starts_with("G0 X") || l.starts_with("G1 X")) {
            let mut it = line.split_whitespace().skip(1);
            let x: f64 = it.next().unwrap()[1..].parse().unwrap();
            let y: f64 = it.next().unwrap()[1..].parse().unwrap();
            assert!((0.0..=460.0).contains(&x) && (0.0..=810.0).contains(&y), "{line}");
        }
    }
}
