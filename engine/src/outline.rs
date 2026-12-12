//! Plate outline geometry: union of axis-aligned rectangles, traced into
//! closed loops, then turned into an SVG path with filleted (rounded) corners.
//!
//! Coordinates are millimetres. Internally values are snapped to integer
//! micrometres so that edges computed from the same arithmetic compare equal.

use std::collections::HashMap;

/// Axis-aligned rectangle `[x0, x1] × [y0, y1]` in millimetres.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

fn um(v: f64) -> i64 {
    (v * 1000.0).round() as i64
}

/// Union of `rects` as closed rectilinear loops (clockwise on screen for outer
/// boundaries, counter-clockwise for holes). Uncovered slits narrower than
/// `min_feature` mm and closed on both sides are filled, so the laser never
/// has to cut a sliver of material.
pub fn union_loops(rects: &[Rect], min_feature: f64) -> Vec<Vec<(f64, f64)>> {
    if rects.is_empty() {
        return vec![];
    }
    let mut xs: Vec<i64> = rects.iter().flat_map(|r| [um(r.x0), um(r.x1)]).collect();
    let mut ys: Vec<i64> = rects.iter().flat_map(|r| [um(r.y0), um(r.y1)]).collect();
    xs.sort_unstable();
    xs.dedup();
    ys.sort_unstable();
    ys.dedup();
    let nx = xs.len() - 1;
    let ny = ys.len() - 1;
    let xi: HashMap<i64, usize> = xs.iter().enumerate().map(|(i, &v)| (v, i)).collect();
    let yi: HashMap<i64, usize> = ys.iter().enumerate().map(|(i, &v)| (v, i)).collect();

    // covered[j][i] = compressed cell (column i, row j) lies inside the union.
    let mut covered = vec![vec![false; nx]; ny];
    for r in rects {
        let (i0, i1) = (xi[&um(r.x0)], xi[&um(r.x1)]);
        let (j0, j1) = (yi[&um(r.y0)], yi[&um(r.y1)]);
        for row in covered.iter_mut().take(j1).skip(j0) {
            for c in row.iter_mut().take(i1).skip(i0) {
                *c = true;
            }
        }
    }

    // Fill narrow slits (bounded on both opposite sides).
    let min_um = um(min_feature);
    loop {
        let mut changed = false;
        for j in 0..ny {
            for i in 0..nx {
                if covered[j][i] {
                    continue;
                }
                let w = xs[i + 1] - xs[i];
                let h = ys[j + 1] - ys[j];
                let horiz = w < min_um && i > 0 && i + 1 < nx && covered[j][i - 1] && covered[j][i + 1];
                let vert = h < min_um && j > 0 && j + 1 < ny && covered[j - 1][i] && covered[j + 1][i];
                if horiz || vert {
                    covered[j][i] = true;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let cov = |i: isize, j: isize| -> bool {
        i >= 0 && j >= 0 && (i as usize) < nx && (j as usize) < ny && covered[j as usize][i as usize]
    };

    // Directed boundary edges between lattice vertices, interior on the right
    // (screen coordinates, y down).
    type V = (usize, usize);
    let mut out_edges: HashMap<V, Vec<V>> = HashMap::new();
    let mut count = 0usize;
    for j in 0..ny {
        for i in 0..nx {
            if !covered[j][i] {
                continue;
            }
            let (ii, jj) = (i as isize, j as isize);
            let mut add = |a: V, b: V| {
                out_edges.entry(a).or_default().push(b);
                count += 1;
            };
            if !cov(ii, jj - 1) {
                add((i, j), (i + 1, j));
            }
            if !cov(ii + 1, jj) {
                add((i + 1, j), (i + 1, j + 1));
            }
            if !cov(ii, jj + 1) {
                add((i + 1, j + 1), (i, j + 1));
            }
            if !cov(ii - 1, jj) {
                add((i, j + 1), (i, j));
            }
        }
    }

    let dir = |a: V, b: V| -> (i32, i32) {
        ((b.0 as i32 - a.0 as i32).signum(), (b.1 as i32 - a.1 as i32).signum())
    };

    let mut loops = Vec::new();
    while count > 0 {
        // Start anywhere.
        let start = *out_edges.iter().find(|(_, v)| !v.is_empty()).unwrap().0;
        let mut pts: Vec<V> = vec![start];
        let mut cur = start;
        let mut prev_dir: Option<(i32, i32)> = None;
        loop {
            let outs = out_edges.get_mut(&cur).unwrap();
            let pick = if outs.len() == 1 || prev_dir.is_none() {
                0
            } else {
                // Pinch point: prefer a right turn, then straight, then left.
                let (dx, dy) = prev_dir.unwrap();
                let right = (-dy, dx);
                let rank = |d: (i32, i32)| {
                    if d == right {
                        0
                    } else if d == (dx, dy) {
                        1
                    } else {
                        2
                    }
                };
                (0..outs.len()).min_by_key(|&k| rank(dir(cur, outs[k]))).unwrap()
            };
            let next = outs.swap_remove(pick);
            count -= 1;
            prev_dir = Some(dir(cur, next));
            cur = next;
            if cur == start {
                break;
            }
            pts.push(cur);
        }
        // Drop collinear vertices.
        let n = pts.len();
        let mut simplified: Vec<(f64, f64)> = Vec::new();
        for k in 0..n {
            let a = pts[(k + n - 1) % n];
            let b = pts[k];
            let c = pts[(k + 1) % n];
            if dir(a, b) != dir(b, c) {
                simplified.push((xs[b.0] as f64 / 1000.0, ys[b.1] as f64 / 1000.0));
            }
        }
        if simplified.len() >= 3 {
            loops.push(simplified);
        }
    }
    loops
}

/// Signed area of a loop (positive for outer boundaries, negative for holes,
/// with the orientation produced by [`union_loops`]).
pub fn signed_area(pts: &[(f64, f64)]) -> f64 {
    let n = pts.len();
    (0..n)
        .map(|k| {
            let (a, b) = (pts[k], pts[(k + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0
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

/// SVG path data for closed loops whose corners are rounded with `radius` mm
/// (clamped so neighbouring fillets never overlap).
pub fn rounded_path(loops: &[Vec<(f64, f64)>], radius: f64) -> String {
    let mut d = String::new();
    for pts in loops {
        let n = pts.len();
        let mut segs: Vec<((f64, f64), (f64, f64), f64, bool)> = Vec::with_capacity(n);
        for k in 0..n {
            let a = pts[(k + n - 1) % n];
            let p = pts[k];
            let b = pts[(k + 1) % n];
            let la = ((a.0 - p.0).powi(2) + (a.1 - p.1).powi(2)).sqrt();
            let lb = ((b.0 - p.0).powi(2) + (b.1 - p.1).powi(2)).sqrt();
            let r = radius.min(la / 2.0).min(lb / 2.0).max(0.0);
            let p1 = (p.0 + (a.0 - p.0) / la * r, p.1 + (a.1 - p.1) / la * r);
            let p2 = (p.0 + (b.0 - p.0) / lb * r, p.1 + (b.1 - p.1) / lb * r);
            let cross = (p.0 - a.0) * (b.1 - p.1) - (p.1 - a.1) * (b.0 - p.0);
            segs.push((p1, p2, r, cross > 0.0));
        }
        let first = segs[0].1;
        d.push_str(&format!("M{} {}", f(first.0), f(first.1)));
        for k in 1..=n {
            let (p1, p2, r, cw) = segs[k % n];
            d.push_str(&format!("L{} {}", f(p1.0), f(p1.1)));
            if r > 0.0 {
                d.push_str(&format!(
                    "A{} {} 0 0 {} {} {}",
                    f(r),
                    f(r),
                    if cw { 1 } else { 0 },
                    f(p2.0),
                    f(p2.1)
                ));
            }
        }
        d.push('Z');
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(x0: f64, y0: f64, x1: f64, y1: f64) -> Rect {
        Rect { x0, y0, x1, y1 }
    }

    #[test]
    fn single_rect_is_one_four_corner_loop() {
        let loops = union_loops(&[r(0.0, 0.0, 10.0, 5.0)], 1.0);
        assert_eq!(loops.len(), 1);
        assert_eq!(loops[0].len(), 4);
    }

    #[test]
    fn cross_shape_has_twelve_corners() {
        let loops = union_loops(&[r(0.0, 10.0, 30.0, 20.0), r(10.0, 0.0, 20.0, 30.0)], 1.0);
        assert_eq!(loops.len(), 1);
        assert_eq!(loops[0].len(), 12);
    }

    #[test]
    fn narrow_slit_is_filled() {
        // Two blocks 0.5 mm apart, joined by a bridge: the slit must vanish.
        let rects = [r(0.0, 0.0, 10.0, 10.0), r(10.5, 0.0, 20.0, 10.0), r(0.0, 10.0, 20.0, 15.0)];
        let loops = union_loops(&rects, 2.0);
        assert_eq!(loops.len(), 1);
        assert_eq!(loops[0].len(), 4, "slit should have been filled: {:?}", loops[0]);
    }

    #[test]
    fn ring_produces_outer_and_hole() {
        let rects = [
            r(0.0, 0.0, 30.0, 10.0),
            r(0.0, 20.0, 30.0, 30.0),
            r(0.0, 0.0, 10.0, 30.0),
            r(20.0, 0.0, 30.0, 30.0),
        ];
        let loops = union_loops(&rects, 1.0);
        assert_eq!(loops.len(), 2);
        let outer = loops.iter().filter(|l| signed_area(l) > 0.0).count();
        assert_eq!(outer, 1, "exactly one outer loop, one hole");
        let total: f64 = loops.iter().map(|l| signed_area(l)).sum();
        assert!((total - 800.0).abs() < 1e-6, "ring area should be 900 - 100, got {total}");
    }

    #[test]
    fn rounded_path_is_closed() {
        let loops = union_loops(&[r(0.0, 0.0, 10.0, 10.0)], 1.0);
        let d = rounded_path(&loops, 2.0);
        assert!(d.starts_with('M') && d.ends_with('Z'));
        assert_eq!(d.matches('A').count(), 4);
    }
}
