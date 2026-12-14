//! Letter outlines from the embedded fonts, in millimetres.
//!
//! Every font is SIL Open Font License (commercial use allowed); licence
//! texts sit next to the font files in `engine/fonts/`.

use serde::{Deserialize, Serialize};
use ttf_parser::{Face, OutlineBuilder, Tag};

static POPPINS: &[u8] = include_bytes!("../fonts/Poppins-SemiBold.ttf");
static FRAUNCES: &[u8] = include_bytes!("../fonts/Fraunces-Variable.ttf");
static SPACE_MONO: &[u8] = include_bytes!("../fonts/SpaceMono-Bold.ttf");
static CAVEAT: &[u8] = include_bytes!("../fonts/Caveat-Variable.ttf");

/// Lettering style offered to customers.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum FontChoice {
    /// Poppins SemiBold.
    #[default]
    Moderne,
    /// Fraunces, weight 600.
    Elegante,
    /// Space Mono Bold.
    Machine,
    /// Caveat, weight 700.
    Manuscrite,
}

impl FontChoice {
    pub fn parse(s: &str) -> Option<FontChoice> {
        match s.to_lowercase().as_str() {
            "moderne" => Some(FontChoice::Moderne),
            "elegante" | "élégante" => Some(FontChoice::Elegante),
            "machine" => Some(FontChoice::Machine),
            "manuscrite" => Some(FontChoice::Manuscrite),
            _ => None,
        }
    }

    /// Handwriting has small capitals relative to its em: scale it up so all
    /// fonts look the same size at the same setting.
    pub fn optical_boost(self) -> f64 {
        match self {
            FontChoice::Manuscrite => 1.2,
            _ => 1.0,
        }
    }

    pub fn face(self) -> Face<'static> {
        let (data, axes): (&'static [u8], &[(&[u8; 4], f32)]) = match self {
            FontChoice::Moderne => (POPPINS, &[]),
            FontChoice::Elegante => (FRAUNCES, &[(b"wght", 600.0), (b"opsz", 72.0)]),
            FontChoice::Machine => (SPACE_MONO, &[]),
            FontChoice::Manuscrite => (CAVEAT, &[(b"wght", 700.0)]),
        };
        let mut face = Face::parse(data, 0).expect("embedded font is valid");
        for (axis, value) in axes {
            let _ = face.set_variation(Tag::from_bytes(axis), *value);
        }
        face
    }
}

/// One drawing command, coordinates in millimetres (y down).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Move(f64, f64),
    Line(f64, f64),
    Quad(f64, f64, f64, f64),
    Cubic(f64, f64, f64, f64, f64, f64),
    Close,
}

struct Sink {
    segs: Vec<Seg>,
    ox: f64,
    oy: f64,
    k: f64,
}

impl Sink {
    fn p(&self, x: f32, y: f32) -> (f64, f64) {
        (self.ox + x as f64 * self.k, self.oy - y as f64 * self.k)
    }
}

impl OutlineBuilder for Sink {
    fn move_to(&mut self, x: f32, y: f32) {
        let (a, b) = self.p(x, y);
        self.segs.push(Seg::Move(a, b));
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let (a, b) = self.p(x, y);
        self.segs.push(Seg::Line(a, b));
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (a, b) = self.p(x1, y1);
        let (c, d) = self.p(x, y);
        self.segs.push(Seg::Quad(a, b, c, d));
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (a, b) = self.p(x1, y1);
        let (c, d) = self.p(x2, y2);
        let (e, f) = self.p(x, y);
        self.segs.push(Seg::Cubic(a, b, c, d, e, f));
    }
    fn close(&mut self) {
        self.segs.push(Seg::Close);
    }
}

/// Height of a capital letter in font units.
pub fn cap_height(face: &Face) -> f64 {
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

/// Outline of `ch` centred on `(cx, cy)` with capital height `h` mm, never
/// wider than `max_w` mm. Empty for characters without a drawable glyph.
pub fn glyph_centered(face: &Face, ch: char, cx: f64, cy: f64, h: f64, max_w: f64) -> Vec<Seg> {
    let Some(gid) = face.glyph_index(ch) else { return vec![] };
    let Some(bbox) = face.glyph_bounding_box(gid) else { return vec![] };
    let cap = cap_height(face);
    let mut k = h / cap;
    let gw = (bbox.x_max - bbox.x_min).max(1) as f64;
    if gw * k > max_w {
        k = max_w / gw;
    }
    let mid_x = (bbox.x_min as f64 + bbox.x_max as f64) / 2.0;
    let mut sink = Sink { segs: vec![], ox: cx - mid_x * k, oy: cy + cap * k / 2.0, k };
    face.outline_glyph(gid, &mut sink);
    sink.segs
}

/// Outline of a short text whose right edge is at `right`, baseline at
/// `baseline`, capital height `h` mm (used for Scrabble points).
pub fn text_right(face: &Face, text: &str, right: f64, baseline: f64, h: f64) -> Vec<Seg> {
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
    // Align on the ink of the last glyph, not its advance.
    let last_pad = text
        .chars()
        .last()
        .and_then(|c| face.glyph_index(c))
        .and_then(|g| Some((face.glyph_hor_advance(g)? as f64, face.glyph_bounding_box(g)?.x_max as f64)))
        .map(|(adv, xmax)| (adv - xmax) * k)
        .unwrap_or(0.0);
    let width: f64 = advances.iter().map(|(_, a)| a).sum::<f64>() * k;
    let mut x = right - width + last_pad;
    let mut segs = vec![];
    for (c, adv) in advances {
        if let Some(gid) = face.glyph_index(c) {
            let mut sink = Sink { segs: vec![], ox: x, oy: baseline, k };
            if face.outline_glyph(gid, &mut sink).is_some() {
                segs.extend(sink.segs);
            }
        }
        x += adv * k;
    }
    segs
}

/// Format a millimetre value compactly (3 decimals, trailing zeros removed).
pub fn f(v: f64) -> String {
    let s = format!("{:.3}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" {
        "0".to_string()
    } else {
        s.to_string()
    }
}

/// SVG path data for `segs`.
pub fn to_svg_path(segs: &[Seg]) -> String {
    let mut d = String::new();
    for s in segs {
        match *s {
            Seg::Move(x, y) => d.push_str(&format!("M{} {}", f(x), f(y))),
            Seg::Line(x, y) => d.push_str(&format!("L{} {}", f(x), f(y))),
            Seg::Quad(a, b, x, y) => d.push_str(&format!("Q{} {} {} {}", f(a), f(b), f(x), f(y))),
            Seg::Cubic(a, b, c, e, x, y) => {
                d.push_str(&format!("C{} {} {} {} {} {}", f(a), f(b), f(c), f(e), f(x), f(y)))
            }
            Seg::Close => d.push('Z'),
        }
    }
    d
}

/// Scrabble letter values (French edition). Accented letters count as their
/// base letter; anything else has no value.
pub fn scrabble_points(ch: char) -> Option<u8> {
    let base = crate::generate::normalize_char(ch);
    Some(match base {
        'A' | 'E' | 'I' | 'L' | 'N' | 'O' | 'R' | 'S' | 'T' | 'U' => 1,
        'D' | 'G' | 'M' => 2,
        'B' | 'C' | 'P' => 3,
        'F' | 'H' | 'V' => 4,
        'J' | 'Q' => 8,
        'K' | 'W' | 'X' | 'Y' | 'Z' => 10,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_font_draws_accented_capitals() {
        for font in [FontChoice::Moderne, FontChoice::Elegante, FontChoice::Machine, FontChoice::Manuscrite] {
            let face = font.face();
            for ch in ['A', 'É', 'Ç', 'Ö', 'W', '-'] {
                let segs = glyph_centered(&face, ch, 10.0, 10.0, 10.0, 16.0);
                assert!(!segs.is_empty(), "{font:?} has no outline for {ch}");
            }
        }
    }

    #[test]
    fn glyph_is_centred_and_sized() {
        let face = FontChoice::Moderne.face();
        let segs = glyph_centered(&face, 'H', 50.0, 50.0, 10.0, 100.0);
        let ys: Vec<f64> = segs
            .iter()
            .filter_map(|s| match *s {
                Seg::Move(_, y) | Seg::Line(_, y) => Some(y),
                _ => None,
            })
            .collect();
        let (lo, hi) = ys.iter().fold((f64::MAX, f64::MIN), |(a, b), &y| (a.min(y), b.max(y)));
        assert!((hi - lo - 10.0).abs() < 0.2, "cap height {}", hi - lo);
        assert!(((hi + lo) / 2.0 - 50.0).abs() < 0.2);
    }

    #[test]
    fn scrabble_values() {
        assert_eq!(scrabble_points('É'), Some(1));
        assert_eq!(scrabble_points('z'), Some(10));
        assert_eq!(scrabble_points('-'), None);
    }
}
