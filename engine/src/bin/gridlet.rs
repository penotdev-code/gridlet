//! `gridlet` — command-line tool producing the workshop files for a grid:
//! the laser sheets (one cut tile per letter) and the paper gluing template.
//!
//! Examples:
//!   gridlet --mots "Paul,Camille,Arthur" --liste
//!   gridlet --mots "Paul:h,Camille:v,Arthur" --dossier atelier
//!   gridlet --mots "Paul,Camille,Arthur" --choix 3 --police elegante --mode scrabble
//!
//! Run `gridlet --aide` for every option.

use gridlet_engine::frame::{self, FRAMES};
use gridlet_engine::gcode::{sheets_gcode, GcodeOptions};
use gridlet_engine::glyph::FontChoice;
use gridlet_engine::pieces::{workshop, SheetOptions, TileMode, TileOptions};
use gridlet_engine::template::template_pdf;
use gridlet_engine::{generate, sort_aesthetic, GenerateInput, GridOut, WordDir, WordSpec};
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::ExitCode;

const AIDE: &str = "\
gridlet : génère une grille de mots et les fichiers d'atelier pour la découper
lettre par lettre au laser, plus le gabarit papier pour coller les lettres.

Usage : gridlet --mots \"Paul,Camille,Arthur\" [options]

Mots
  --mots LISTE          mots séparés par des virgules ; suffixe :h ou :v pour
                        imposer le sens (ex. \"Paul:h,Camille:v\")
  --ecart N             cases vides minimum entre mots parallèles (0-5, défaut 1)
  --liste               affiche les meilleures grilles en texte et s'arrête
  --choix N             numéro de la grille à produire (défaut 1 = la plus belle)

Lettres (mm)
  --case MM             côté d'une case (défaut 20)
  --lettre RATIO        hauteur des capitales / côté de case (défaut 0.56)
  --police NOM          moderne | elegante | machine | manuscrite (défaut moderne)
  --mode NOM            simple | scrabble (points en bas à droite) (défaut simple)
  --ecart-collage MM    espace entre les lettres une fois collées (défaut 2)

Cadre (offre « prêt à accrocher »)
  --cadre FORMAT        format du cadre en cm : 30x30, 30x40, 40x40, 40x50, 50x50
                        ou 50x70. La taille des cases est alors calculée pour
                        remplir le fond (--case peut la réduire) et le gabarit couvre
                        tout le fond du cadre, grille centrée.

Plaques
  --plaque LxH          taille de la plaque de MDF, ex. 460x810 (défaut : plateau
                        de la NEJE Master 2S Max, 460x810)
  --marge MM            bord inutilisé de la plaque (défaut 5)
  --espacement MM       matière entre deux lettres sur la plaque (défaut 1.5)

G-code (GRBL, une plaque par fichier : gravure puis découpe)
  --s-max N             valeur S pour 100 % (réglage GRBL $30, défaut 1000)
  --gravure V,P         vitesse mm/min et puissance % de gravure (défaut 3000,35)
  --pas MM              distance entre les lignes de gravure (défaut 0.1)
  --decoupe V,P,N       vitesse, puissance % et passes de découpe (défaut 300,100,2)

Sortie
  --dossier CHEMIN      dossier des fichiers (défaut ./atelier)
  --titre TEXTE         titre imprimé sur le gabarit (défaut : les mots)

Fichiers produits : plaque-N.gcode (origine = coin avant gauche de la zone utilisée), plaque-N.svg (gravure noire + découpe rouge), plaque-N-gravure.svg
et plaque-N-decoupe.svg (une opération par fichier, pour LaserGRBL), gabarit.pdf
(à imprimer à 100 %) et grille.json.
";

fn parse_args() -> Result<HashMap<String, String>, String> {
    let mut map = HashMap::new();
    let mut args = std::env::args().skip(1).peekable();
    while let Some(a) = args.next() {
        let key = a
            .strip_prefix("--")
            .ok_or_else(|| format!("argument inattendu : {a}"))?
            .to_string();
        let flag = matches!(key.as_str(), "liste" | "aide" | "help");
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
    if args.contains_key("aide") || args.contains_key("help") {
        print!("{AIDE}");
        return Ok(());
    }
    if !args.contains_key("mots") {
        print!("{AIDE}");
        return Err("--mots est obligatoire".into());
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

    let td = TileOptions::default();
    let tile = TileOptions {
        cell_size: num(&args, "case", td.cell_size)?,
        letter_ratio: num(&args, "lettre", td.letter_ratio)?,
        assembly_gap: num(&args, "ecart-collage", td.assembly_gap)?,
        font: match args.get("police") {
            None => td.font,
            Some(p) => FontChoice::parse(p).ok_or_else(|| format!("--police : « {p} » inconnue"))?,
        },
        mode: match args.get("mode").map(String::as_str) {
            None | Some("simple") => TileMode::Simple,
            Some("scrabble") => TileMode::Scrabble,
            Some(m) => return Err(format!("--mode : « {m} » inconnu (simple ou scrabble)")),
        },
        ..td
    };
    let mut tile = tile;
    let board = match args.get("cadre") {
        None => None,
        Some(name) => {
            let names: Vec<&str> = FRAMES.iter().map(|f| f.name).collect();
            let fr = frame::find(name)
                .ok_or_else(|| format!("--cadre : « {name} » inconnu ({})", names.join(", ")))?;
            let fit = frame::fit(fr, grid.cols, grid.rows, tile.assembly_gap).ok_or_else(|| {
                format!("la grille ({} x {} cases) ne tient pas dans un cadre {} cm", grid.cols, grid.rows, fr.name)
            })?;
            // --case choisit une taille plus petite que le maximum du cadre.
            tile.cell_size = match args.get("case") {
                Some(_) => num(&args, "case", fit.cell)?.min(fit.cell),
                None => fit.cell,
            };
            Some((fit.board_w, fit.board_h))
        }
    };
    let sd = SheetOptions::default();
    let (width, height) = match args.get("plaque") {
        None => (sd.width, sd.height),
        Some(v) => {
            let (w, h) = v.to_lowercase().split_once('x').map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))
                .ok_or("--plaque attend LxH, ex. 460x810")?;
            let p = |s: &str| s.replace(',', ".").parse::<f64>().map_err(|_| "--plaque invalide".to_string());
            (p(&w)?, p(&h)?)
        }
    };
    let sheet = SheetOptions {
        width,
        height,
        margin: num(&args, "marge", sd.margin)?,
        spacing: num(&args, "espacement", sd.spacing)?,
        ..sd
    };

    let w = workshop(grid, &tile, &sheet)?;
    let dir = PathBuf::from(args.get("dossier").cloned().unwrap_or_else(|| "atelier".into()));
    std::fs::create_dir_all(&dir).map_err(|e| format!("création de {} : {e}", dir.display()))?;
    let write = |name: &str, bytes: &[u8]| {
        let p = dir.join(name);
        std::fs::write(&p, bytes).map_err(|e| format!("écriture de {} : {e}", p.display()))
    };
    for (i, s) in w.sheets.iter().enumerate() {
        write(&format!("plaque-{}.svg", i + 1), s.svg.as_bytes())?;
        write(&format!("plaque-{}-gravure.svg", i + 1), s.engrave_svg.as_bytes())?;
        write(&format!("plaque-{}-decoupe.svg", i + 1), s.cut_svg.as_bytes())?;
    }
    let title = args.get("titre").cloned().unwrap_or_else(|| {
        words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(", ")
    });
    let gd = GcodeOptions::default();
    let triple = |key: &str, n: usize| -> Result<Option<Vec<f64>>, String> {
        let Some(v) = args.get(key) else { return Ok(None) };
        let parts: Result<Vec<f64>, _> = v.split(',').map(|p| p.trim().parse::<f64>()).collect();
        match parts {
            Ok(p) if p.len() == n => Ok(Some(p)),
            _ => Err(format!("--{key} attend {n} nombres séparés par des virgules")),
        }
    };
    let mut gopts = GcodeOptions { s_max: num(&args, "s-max", gd.s_max)?, line_step: num(&args, "pas", gd.line_step)?, ..gd };
    if let Some(v) = triple("gravure", 2)? {
        (gopts.engrave_speed, gopts.engrave_power) = (v[0], v[1] / 100.0);
    }
    if let Some(v) = triple("decoupe", 3)? {
        (gopts.cut_speed, gopts.cut_power, gopts.cut_passes) = (v[0], v[1] / 100.0, v[2].max(1.0) as u32);
    }
    for (i, g) in sheets_gcode(grid, &tile, &sheet, &gopts, &title)?.iter().enumerate() {
        write(&format!("plaque-{}.gcode", i + 1), g.as_bytes())?;
    }
    write("gabarit.pdf", &template_pdf(grid, &tile, &title, board))?;
    write("grille.json", serde_json::to_string_pretty(grid).map_err(|e| e.to_string())?.as_bytes())?;

    println!("{}", ascii(grid));
    println!(
        "Grille assemblée : {:.1} x {:.1} cm, {} lettres à découper.",
        w.grid_width / 10.0,
        w.grid_height / 10.0,
        w.tile_count
    );
    if let Some((bw, bh)) = board {
        println!("Cadre {} x {} cm : cases de {} mm, grille centrée.", bw / 10.0, bh / 10.0, tile.cell_size);
    }
    println!(
        "{} plaque(s) de {} x {} mm ({} lettres max par plaque). Fichiers dans {}",
        w.sheets.len(),
        sheet.width,
        sheet.height,
        w.per_sheet,
        dir.display()
    );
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
