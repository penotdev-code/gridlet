//! Ready-to-hang offer: the tiles are glued on the backing board of a standard
//! frame bought in a DIY store. Only a few common sizes are offered; for each,
//! the tile size is chosen so the grid fills the board, leaving a margin.
//!
//! Mirrors `fitFrame` in `web/src/lib/config.js`: keep both in step.

/// A standard frame: inside size of the backing board, in mm (portrait).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub name: &'static str,
    pub width: f64,
    pub height: f64,
}

/// Frame sizes offered on the site (DIY-store formats, in cm: 30x30, 30x40…).
pub const FRAMES: [Frame; 6] = [
    Frame { name: "30x30", width: 300.0, height: 300.0 },
    Frame { name: "30x40", width: 300.0, height: 400.0 },
    Frame { name: "40x40", width: 400.0, height: 400.0 },
    Frame { name: "40x50", width: 400.0, height: 500.0 },
    Frame { name: "50x50", width: 500.0, height: 500.0 },
    Frame { name: "50x70", width: 500.0, height: 700.0 },
];

/// Smallest and largest tile side used in a frame (mm).
pub const CELL_MIN: f64 = 12.0;
pub const CELL_MAX: f64 = 35.0;
/// Empty border around the grid, as a share of the short side, and at least
/// `MARGIN_MIN` mm (the frame's rebate hides a few mm of the board).
pub const MARGIN_RATIO: f64 = 0.1;
pub const MARGIN_MIN: f64 = 25.0;

/// How a grid sits in a frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fit {
    /// Tile side (mm), rounded down to 0.5 mm.
    pub cell: f64,
    /// Board size as hung (mm): width × height, landscape when wider.
    pub board_w: f64,
    pub board_h: f64,
}

pub fn find(name: &str) -> Option<Frame> {
    let key = name.to_lowercase().replace("cm", "").replace(" ", "").replace("×", "x");
    FRAMES.iter().copied().find(|f| f.name == key || {
        // Accept "40x30" for a landscape 30x40.
        let mut p = f.name.split('x');
        let (a, b) = (p.next().unwrap(), p.next().unwrap());
        key == format!("{b}x{a}")
    })
}

fn cell_for(cols: i32, rows: i32, w: f64, h: f64, gap: f64) -> f64 {
    let m = (MARGIN_RATIO * w.min(h)).max(MARGIN_MIN);
    let by_w = (w - 2.0 * m + gap) / cols as f64 - gap;
    let by_h = (h - 2.0 * m + gap) / rows as f64 - gap;
    (by_w.min(by_h).min(CELL_MAX) * 2.0).floor() / 2.0
}

/// Fit a `cols × rows` grid in `frame`, hung portrait or landscape (whichever
/// gives bigger tiles). `None` when the tiles would be smaller than
/// [`CELL_MIN`].
pub fn fit(frame: Frame, cols: i32, rows: i32, gap: f64) -> Option<Fit> {
    let (w, h) = (frame.width, frame.height);
    let portrait = cell_for(cols, rows, w, h, gap);
    let landscape = cell_for(cols, rows, h, w, gap);
    let (cell, board_w, board_h) = if landscape > portrait { (landscape, h, w) } else { (portrait, w, h) };
    (cell >= CELL_MIN).then_some(Fit { cell, board_w, board_h })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_grid_gets_big_tiles_capped() {
        let f = fit(find("40x40").unwrap(), 4, 3, 2.0).unwrap();
        assert_eq!(f.cell, CELL_MAX);
    }

    #[test]
    fn wide_grid_hangs_landscape() {
        let f = fit(find("30x40").unwrap(), 14, 6, 2.0).unwrap();
        assert_eq!((f.board_w, f.board_h), (400.0, 300.0));
        // 400 - 2*30 = 340 mm for 14 tiles: (340 + 2) / 14 - 2 = 22.4 → 22
        assert_eq!(f.cell, 22.0);
    }

    #[test]
    fn too_big_grid_does_not_fit() {
        assert!(fit(find("30x30").unwrap(), 25, 25, 2.0).is_none());
    }

    #[test]
    fn names_are_lenient() {
        assert_eq!(find("40 × 30 cm").unwrap().name, "30x40");
        assert!(find("21x29").is_none());
    }
}
