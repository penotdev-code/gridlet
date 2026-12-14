//! Paper gluing template: a PDF at real scale (1:1) showing where each letter
//! tile goes. Printed at 100 %, it sits under or beside the backing board while
//! the tiles are glued. Grids larger than an A4 page are split over several
//! pages that are trimmed along their frame and butted edge to edge.
//!
//! The PDF is written by hand (no dependency): A4 pages, vector outlines for
//! the letters (same glyphs as the engraving) and Helvetica for the labels.

use crate::generate::GridOut;
use crate::glyph::Seg;
use crate::pieces::{tile_engraving, TileOptions};

const MM: f64 = 72.0 / 25.4;
const PAGE_W: f64 = 210.0;
const PAGE_H: f64 = 297.0;
const SIDE: f64 = 12.0;
const TOP: f64 = 18.0;
const BOTTOM: f64 = 20.0;

fn n(v: f64) -> String {
    crate::glyph::f(v)
}

/// Encode text for a WinAnsi Helvetica string literal.
fn pdf_text(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let byte: u8 = match c {
            '(' | ')' | '\\' => {
                out.push('\\');
                c as u8
            }
            ' '..='~' => c as u8,
            '\u{a0}'..='\u{ff}' => c as u32 as u8,
            '\u{2014}' => 0x97,
            '\u{2013}' => 0x96,
            '\u{2019}' => 0x92,
            '\u{2026}' => 0x85,
            _ => b'?',
        };
        if byte < 0x80 {
            out.push(byte as char);
        } else {
            out.push_str(&format!("\\{:03o}", byte));
        }
    }
    out
}

fn text(ops: &mut String, x: f64, y: f64, size: f64, bold: bool, s: &str) {
    let font = if bold { "F2" } else { "F1" };
    ops.push_str(&format!("BT /{font} {} Tf 1 0 0 -1 {} {} Tm ({}) Tj ET\n", n(size), n(x), n(y), pdf_text(s)));
}

fn path(ops: &mut String, segs: &[Seg]) {
    let mut cur = (0.0, 0.0);
    let mut start = (0.0, 0.0);
    for s in segs {
        match *s {
            Seg::Move(x, y) => {
                ops.push_str(&format!("{} {} m ", n(x), n(y)));
                cur = (x, y);
                start = cur;
            }
            Seg::Line(x, y) => {
                ops.push_str(&format!("{} {} l ", n(x), n(y)));
                cur = (x, y);
            }
            Seg::Quad(qx, qy, x, y) => {
                let c1 = (cur.0 + 2.0 / 3.0 * (qx - cur.0), cur.1 + 2.0 / 3.0 * (qy - cur.1));
                let c2 = (x + 2.0 / 3.0 * (qx - x), y + 2.0 / 3.0 * (qy - y));
                ops.push_str(&format!("{} {} {} {} {} {} c ", n(c1.0), n(c1.1), n(c2.0), n(c2.1), n(x), n(y)));
                cur = (x, y);
            }
            Seg::Cubic(a, b, c, d, x, y) => {
                ops.push_str(&format!("{} {} {} {} {} {} c ", n(a), n(b), n(c), n(d), n(x), n(y)));
                cur = (x, y);
            }
            Seg::Close => {
                ops.push_str("h ");
                cur = start;
            }
        }
    }
}

/// Pages needed for a `w × h` mm drawing in a `aw × ah` area.
fn pages_for(w: f64, h: f64, aw: f64, ah: f64) -> (usize, usize) {
    (((w / aw).ceil() as usize).max(1), ((h / ah).ceil() as usize).max(1))
}

/// Build the template PDF. `title` is printed in each page header.
///
/// With `board` (`width, height` in mm, as hung), the template covers the
/// whole backing board of a frame, with its outline and the grid centred: lay
/// it on the board edge to edge and glue the tiles in place.
pub fn template_pdf(grid: &GridOut, opts: &TileOptions, title: &str, board: Option<(f64, f64)>) -> Vec<u8> {
    let s = opts.cell_size;
    let gap = opts.assembly_gap.max(0.0);
    let pitch = s + gap;
    let gw = grid.cols as f64 * pitch - gap;
    let gh = grid.rows as f64 * pitch - gap;
    // Drawing size, and where the grid sits in it.
    let (dw, dh) = board.unwrap_or((gw, gh));
    let (gx, gy) = ((dw - gw) / 2.0, (dh - gh) / 2.0);

    // Portrait or landscape, whichever needs fewer pages (portrait on a tie).
    let portrait = (PAGE_W, PAGE_H);
    let landscape = (PAGE_H, PAGE_W);
    let area = |(pw, ph): (f64, f64)| (pw - 2.0 * SIDE, ph - TOP - BOTTOM);
    let (ap, al) = (area(portrait), area(landscape));
    let np = pages_for(dw, dh, ap.0, ap.1);
    let nl = pages_for(dw, dh, al.0, al.1);
    let ((pw, ph), (mut aw, mut ah), (mut nx, mut ny)) =
        if nl.0 * nl.1 < np.0 * np.1 { (landscape, al, nl) } else { (portrait, ap, np) };
    if nx * ny > 1 && board.is_none() {
        // Split pages between tiles, never through one.
        let snap = |a: f64| (((a + gap) / pitch).floor() * pitch).max(pitch);
        aw = snap(aw);
        ah = snap(ah);
        (nx, ny) = pages_for(gw + gap, gh + gap, aw, ah);
    }
    let total = nx * ny;
    let single = total == 1;

    let face = opts.font.face();
    let mut contents: Vec<String> = Vec::new();
    for py in 0..ny {
        for px in 0..nx {
            let page_no = py * nx + px + 1;
            let mut ops = String::new();
            // Millimetres, origin top-left, y down.
            ops.push_str(&format!("q {} 0 0 {} 0 {} cm\n", n(MM), n(-MM), n(ph * MM)));

            // Header.
            ops.push_str("0 g\n");
            text(&mut ops, SIDE, 9.0, 4.2, true, &format!("Gabarit de collage \u{2014} {title}"));
            let info = if let (Some((bw, bh)), true) = (board, single) {
                format!("Imprimer \u{e0} 100 % (taille r\u{e9}elle). Fond du cadre {} \u{d7} {} cm, {} lettres.", n(bw / 10.0), n(bh / 10.0), grid.cells.len())
            } else if single {
                format!("Imprimer \u{e0} 100 % (taille r\u{e9}elle). Grille {} \u{d7} {} mm, {} lettres.", n(gw), n(gh), grid.cells.len())
            } else {
                format!(
                    "Imprimer \u{e0} 100 %. Page {page_no}/{total} : ligne {}, colonne {}. D\u{e9}couper le long du cadre et assembler bord \u{e0} bord.",
                    py + 1,
                    px + 1
                )
            };
            text(&mut ops, SIDE, 14.0, 3.0, false, &info);

            // Grid region visible on this page.
            // Drawing origin on this page.
            let (dx, dy) = if single {
                (SIDE + (aw - dw) / 2.0, TOP + (ah - dh).max(0.0) / 2.0)
            } else {
                (SIDE - px as f64 * aw, TOP - py as f64 * ah)
            };
            let (ox, oy) = (dx + gx, dy + gy);
            ops.push_str("q\n");
            ops.push_str(&format!("{} {} {} {} re W n\n", n(SIDE), n(TOP), n(aw), n(ah)));
            if board.is_some() {
                // Board outline, with the centre lines as alignment marks.
                ops.push_str(&format!("0 G 0.4 w {} {} {} {} re S\n", n(dx), n(dy), n(dw), n(dh)));
                ops.push_str(&format!(
                    "0.6 G 0.2 w [1 2] 0 d {} {} m {} {} l S {} {} m {} {} l S [] 0 d\n",
                    n(dx + dw / 2.0), n(dy), n(dx + dw / 2.0), n(dy + 8.0),
                    n(dx), n(dy + dh / 2.0), n(dx + 8.0), n(dy + dh / 2.0)
                ));
            }
            for c in &grid.cells {
                let x = ox + c.col as f64 * pitch;
                let y = oy + c.row as f64 * pitch;
                if x > SIDE + aw || y > TOP + ah || x + s < SIDE || y + s < TOP {
                    continue;
                }
                ops.push_str(&format!("0.35 G 0.25 w {} {} {} {} re S\n", n(x), n(y), n(s), n(s)));
                let segs = tile_engraving(&face, &c.ch, x, y, opts);
                if !segs.is_empty() {
                    ops.push_str("0.72 g ");
                    path(&mut ops, &segs);
                    ops.push_str("f\n");
                }
            }
            ops.push_str("Q\n");

            // Frame for trimming and butting pages together.
            if !single {
                ops.push_str(&format!("0.5 G 0.2 w [2 1.5] 0 d {} {} {} {} re S [] 0 d\n", n(SIDE), n(TOP), n(aw), n(ah)));
            }

            // Scale check on every page: a 50 mm bar.
            let by = ph - 10.0;
            ops.push_str(&format!("0 G 0.35 w {} {} m {} {} l S\n", n(SIDE), n(by), n(SIDE + 50.0), n(by)));
            for t in 0..=5 {
                let tx = SIDE + t as f64 * 10.0;
                let th = if t % 5 == 0 { 2.5 } else { 1.5 };
                ops.push_str(&format!("{} {} m {} {} l S\n", n(tx), n(by - th), n(tx), n(by)));
            }
            ops.push_str("0 g\n");
            text(&mut ops, SIDE + 54.0, by + 0.2, 3.0, false, "Ce trait doit mesurer exactement 5 cm (sinon : impression \u{e0} 100 %, sans ajustement).");
            ops.push_str("Q\n");
            contents.push(ops);
        }
    }

    // Assemble the PDF objects.
    let page_count = contents.len();
    let mut objs: Vec<Vec<u8>> = Vec::new();
    // 1 catalog, 2 pages, 3 Helvetica, 4 Helvetica-Bold, then (page, content) pairs.
    objs.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
    let kids: Vec<String> = (0..page_count).map(|i| format!("{} 0 R", 5 + 2 * i)).collect();
    objs.push(format!("<< /Type /Pages /Kids [{}] /Count {page_count} >>", kids.join(" ")).into_bytes());
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec());
    objs.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>".to_vec());
    for (i, c) in contents.iter().enumerate() {
        objs.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {} 0 R >>",
                n(pw * MM),
                n(ph * MM),
                6 + 2 * i
            )
            .into_bytes(),
        );
        let mut stream = format!("<< /Length {} >>\nstream\n", c.len()).into_bytes();
        stream.extend_from_slice(c.as_bytes());
        stream.extend_from_slice(b"\nendstream");
        objs.push(stream);
    }

    let mut pdf: Vec<u8> = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        pdf.extend_from_slice(o);
        pdf.extend_from_slice(b"\nendobj\n");
    }
    let xref = pdf.len();
    pdf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for off in offsets {
        pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes(),
    );
    pdf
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

    fn page_count(pdf: &[u8]) -> usize {
        String::from_utf8_lossy(pdf).matches("/Type /Page ").count()
    }

    #[test]
    fn small_grid_fits_one_page() {
        let pdf = template_pdf(&grid(&["Paul", "Camille", "Arthur"]), &TileOptions::default(), "Test", None);
        assert!(pdf.starts_with(b"%PDF-1.4"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        assert_eq!(page_count(&pdf), 1);
    }

    #[test]
    fn large_grid_is_split_over_pages() {
        let opts = TileOptions { cell_size: 40.0, ..Default::default() };
        let g = grid(&["Etienne", "Odile", "Bertrand", "Louis", "Thomas", "Marie-Claire", "Paul"]);
        assert!(page_count(&template_pdf(&g, &opts, "Test", None)) > 1);
    }

    #[test]
    fn xref_offsets_point_at_objects() {
        let pdf = template_pdf(&grid(&["Paul", "Camille"]), &TileOptions::default(), "Test", None);
        let find = |hay: &[u8], needle: &[u8]| hay.windows(needle.len()).rposition(|w| w == needle).unwrap();
        let sx = find(&pdf, b"startxref\n") + 10;
        let end = sx + pdf[sx..].iter().position(|&b| b == b'\n').unwrap();
        let xref_at: usize = std::str::from_utf8(&pdf[sx..end]).unwrap().parse().unwrap();
        assert!(pdf[xref_at..].starts_with(b"xref"));
        let first_line = &pdf[xref_at..].split(|&b| b == b'\n').nth(3).unwrap()[..10];
        let first: usize = std::str::from_utf8(first_line).unwrap().parse().unwrap();
        assert!(pdf[first..].starts_with(b"1 0 obj"));
    }

    #[test]
    fn frame_template_covers_the_board() {
        let g = grid(&["Paul", "Camille", "Arthur"]);
        let pdf = template_pdf(&g, &TileOptions::default(), "Test", Some((300.0, 400.0)));
        // 300 x 400 mm on A4 (186 x 259 usable): 2 x 2 portrait pages.
        assert_eq!(page_count(&pdf), 4);
        assert!(String::from_utf8_lossy(&pdf).contains("300 400 re S"));
    }

    #[test]
    fn accents_are_encoded() {
        assert_eq!(pdf_text("é(x)"), "\\351\\(x\\)");
    }
}
