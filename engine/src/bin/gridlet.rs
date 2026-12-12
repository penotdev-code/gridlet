//! `gridlet` — command-line tool to produce laser-ready SVG plates.
//!
//! Examples:
//!   gridlet --mots "Paul,Camille,Arthur" --sortie grille.svg
//!   gridlet --mots "Paul:h,Camille:v,Arthur" --liste
//!   gridlet --mots "Paul,Camille,Arthur" --choix 3 --dedicace "Famille Martin" --apercu
//!
//! Run `gridlet --aide` for every option.

use gridlet_engine::{
    generate, render_svg, sort_aesthetic, GenerateInput, GridOut, OutlineShape, RenderOptions,
    RenderStyle, WordDir, WordSpec,
};
use std::collections::HashMap;
use std::process::ExitCode;

const AIDE: &str = "\
gridlet : génère une grille de mots et son fichier SVG prêt pour la découpe laser.

Usage : gridlet --mots \"Paul,Camille,Arthur\" [options]

Mots
  --mots LISTE          mots séparés par des virgules ; suffixe :h ou :v pour
                        imposer le sens (ex. \"Paul:h,Camille:v\")
  --ecart N             cases vides minimum entre mots parallèles (0-5, défaut 1)
  --liste               affiche les meilleures grilles en texte et s'arrête
  --choix N             numéro de la grille à exporter (défaut 1 = la plus belle)

Dimensions (mm)
  --case MM             côté d'une case (défaut 20)
  --espacement MM       espace entre deux cases (défaut 2)
  --marge MM            matière autour des lettres (défaut 6)
  --rayon MM            arrondi des coins du contour (défaut 4)
  --lettre RATIO        hauteur des capitales / côté de case (défaut 0.55)
  --contour forme|rect  contour qui suit les mots ou rectangle (défaut forme)
  --sans-cases          ne grave pas le cadre des cases
  --ajours              découpe aussi les zones vides encerclées par les mots
  --dedicace TEXTE      texte gravé sous la grille
  --taille-dedicace MM  hauteur des capitales de la dédicace (défaut 6)
  --plateau LxH         surface utile de la laser, ex. 600x400 (vérifie que ça rentre)

Sortie
  --sortie FICHIER      fichier SVG (défaut grille.svg)
  --apercu              rendu « bois » pour le client au lieu des calques laser
  --json                écrit la grille choisie en JSON à côté du SVG

Calques du SVG laser : rouge #FF0000 = découpe, bleu #0000FF = gravure des cases,
noir #000000 = gravure remplie des lettres.
";

fn parse_args() -> Result<HashMap<String, String>, String> {
    let mut map = HashMap::new();
    let mut args = std::env::args().skip(1).peekable();
    while let Some(a) = args.next() {
        let key = a
            .strip_prefix("--")
            .ok_or_else(|| format!("argument inattendu : {a}"))?
            .to_string();
        let flag = matches!(key.as_str(), "liste" | "apercu" | "sans-cases" | "ajours" | "json" | "aide" | "help");
        if flag {
            map.insert(key, String::new());
        } else {
            let v = args.next().ok_or_else(|| format!("--{key} attend une valeur"))?;
            map.insert(key, v);
        }
    }
    Ok(map)
}

fn num(map: &HashMap<String, String>, key: &str, default: f64) -> Result<f64, String> {
    match map.get(key) {
        None => Ok(default),
        Some(v) => v
            .replace(',', ".")
            .parse::<f64>()
            .map_err(|_| format!("--{key} : nombre invalide « {v} »")),
    }
}

fn ascii(g: &GridOut) -> String {
    let mut cells: HashMap<(i32, i32), &str> = HashMap::new();
    for c in &g.cells {
        cells.insert((c.row, c.col), c.ch.as_str());
    }
    let mut out = String::new();
    for r in 0..g.rows {
        out.push_str("    ");
        for c in 0..g.cols {
            out.push_str(cells.get(&(r, c)).copied().unwrap_or("·"));
            out.push(' ');
        }
        out.push('\n');
    }
    out
}

fn run() -> Result<(), String> {
    let args = parse_args()?;
    if args.contains_key("aide") || args.contains_key("help") || !args.contains_key("mots") {
        print!("{AIDE}");
        return if args.contains_key("mots") || args.contains_key("aide") || args.contains_key("help") {
            Ok(())
        } else {
            Err("--mots est obligatoire".into())
        };
    }

    let words: Vec<WordSpec> = args["mots"]
        .split(',')
        .map(str::trim)
        .filter(|w| !w.is_empty())
        .map(|w| {
            let (text, direction) = match w.rsplit_once(':') {
                Some((t, "h")) => (t, WordDir::Horizontal),
                Some((t, "v")) => (t, WordDir::Vertical),
                _ => (w, WordDir::Both),
            };
            WordSpec { text: text.trim().to_string(), direction }
        })
        .collect();
    if words.is_empty() {
        return Err("aucun mot fourni".into());
    }

    let gap = num(&args, "ecart", 1.0)? as i32;
    let mut out = generate(GenerateInput { words: words.clone(), gap });
    if out.grids.is_empty() {
        return Err("aucune grille possible avec ces mots".into());
    }
    sort_aesthetic(&mut out.grids);
    let placed = out.grids[0].words as usize;
    if placed < words.len() {
        eprintln!(
            "Attention : impossible de placer les {} mots ensemble, meilleures grilles avec {} mots.",
            words.len(),
            placed
        );
    }

    if args.contains_key("liste") {
        println!("{} grilles trouvées (les 5 plus belles) :\n", out.count);
        for (i, g) in out.grids.iter().take(5).enumerate() {
            println!("  #{}  {} x {} cases, {} croisements", i + 1, g.cols, g.rows, g.crossings);
            println!("{}", ascii(g));
        }
        return Ok(());
    }

    let choice = num(&args, "choix", 1.0)? as usize;
    let grid = out
        .grids
        .get(choice.saturating_sub(1))
        .ok_or_else(|| format!("--choix {choice} : seulement {} grilles", out.grids.len()))?;

    let defaults = RenderOptions::default();
    let (max_width, max_height) = match args.get("plateau") {
        None => (None, None),
        Some(v) => {
            let (w, h) = v
                .to_lowercase()
                .split_once('x')
                .map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))
                .ok_or("--plateau attend LxH, ex. 600x400")?;
            let p = |s: &str| s.replace(',', ".").parse::<f64>().map_err(|_| "--plateau invalide".to_string());
            (Some(p(&w)?), Some(p(&h)?))
        }
    };
    let opts = RenderOptions {
        cell_size: num(&args, "case", defaults.cell_size)?,
        cell_spacing: num(&args, "espacement", defaults.cell_spacing)?,
        margin: num(&args, "marge", defaults.margin)?,
        corner_radius: num(&args, "rayon", defaults.corner_radius)?,
        letter_ratio: num(&args, "lettre", defaults.letter_ratio)?,
        cell_frames: !args.contains_key("sans-cases"),
        outline: match args.get("contour").map(String::as_str) {
            None | Some("forme") => OutlineShape::Shape,
            Some("rect") => OutlineShape::Rect,
            Some(o) => return Err(format!("--contour : « {o} » inconnu (forme ou rect)")),
        },
        fill_holes: !args.contains_key("ajours"),
        dedication: args.get("dedicace").cloned(),
        dedication_size: num(&args, "taille-dedicace", defaults.dedication_size)?,
        max_width,
        max_height,
        style: if args.contains_key("apercu") { RenderStyle::Preview } else { RenderStyle::Laser },
        ..defaults
    };

    let rendered = render_svg(grid, &opts);
    let path = args.get("sortie").cloned().unwrap_or_else(|| "grille.svg".into());
    std::fs::write(&path, &rendered.svg).map_err(|e| format!("écriture de {path} : {e}"))?;
    if args.contains_key("json") {
        let jpath = format!("{}.json", path.trim_end_matches(".svg"));
        let json = serde_json::to_string_pretty(grid).map_err(|e| e.to_string())?;
        std::fs::write(&jpath, json).map_err(|e| format!("écriture de {jpath} : {e}"))?;
    }

    println!("{}", ascii(grid));
    println!(
        "{path} : plaque de {:.1} x {:.1} mm ({} lettres, {} croisements)",
        rendered.width, rendered.height, grid.letters, grid.crossings
    );
    if rendered.fits == Some(false) {
        eprintln!("Attention : la plaque ne rentre pas sur le plateau indiqué, même tournée.");
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Erreur : {e}");
            ExitCode::FAILURE
        }
    }
}
