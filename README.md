# Gridlet

Configurateur de **grilles de mots en bois** : le client saisit ses mots, le
moteur les croise façon Scrabble, chaque lettre est découpée au laser sur sa
propre tuile en MDF 3 mm, puis les tuiles sont collées sur un fond à l'aide
d'un gabarit papier imprimé à l'échelle 1:1.

- **Front** : Svelte 5 + Vite. Configurateur en 3 étapes (Mots, Style,
  Gravure) avec aperçu animé des tuiles en bois : mode *Lettre seule* ou
  *Scrabble* (points gravés), 4 polices, taille des lettres. Deux offres :
  lettres seules (cases S/M/L) ou cadre standard prêt à accrocher.
- **Moteur** : crate Rust partagée. En **WebAssembly** (Web Worker du
  navigateur), elle ne fait que calculer les grilles. En **natif** (outil
  `gridlet`, futur serveur / Raspberry Pi), elle produit aussi les fichiers
  d'atelier : plaques de découpe et gabarit de collage.

```
gridlet/
├── engine/              # Crate Rust partagée (WASM + natif)
│   ├── fonts/           # Polices embarquées (Poppins, Fraunces, Space Mono, Caveat — OFL)
│   └── src/
│       ├── lib.rs       # Point d'entrée WASM (generate_grid)
│       ├── generate.rs  # Génération des grilles + tri esthétique
│       ├── gcode.rs     # G-code GRBL (M4), une plaque par fichier
│       ├── glyph.rs     # Lettres converties en tracés (mm), points Scrabble
│       ├── frame.rs     # Formats de cadres standards, taille des cases
│       ├── pieces.rs    # Tuiles + rangement sur le moins de plaques possible
│       ├── template.rs  # Gabarit de collage PDF A4 à l'échelle 1:1
│       └── bin/gridlet.rs  # Outil en ligne de commande
└── web/                 # Application Svelte
    └── src/
        ├── engine/      # Wrapper JS + sortie wasm-pack (pkg/, générée)
        ├── lib/         # Étapes, aperçu des tuiles, configuration
        └── App.svelte   # Configurateur
```

La feature Cargo `atelier` (activée par défaut) regroupe glyph, pieces et
template. Le build WASM la désactive (`--no-default-features`) : le module
envoyé au navigateur pèse ~100 Ko.

## Administration

Page `/admin/` (réservée à Paul : mot de passe + code TOTP) pour régler les prix
des lettres, des cadres et de la livraison, la disponibilité des cadres et des
couleurs de fond, suivre les commandes et télécharger leurs fichiers d'atelier
(plaques SVG / G-code, gabarit PDF), par commande ou en lot. Données sur
Supabase ; règles d'accès et mise en place dans [`supabase/README.md`](supabase/README.md).

## Prérequis

- [Rust](https://rustup.rs) avec la cible `wasm32-unknown-unknown`
  (`rustup target add wasm32-unknown-unknown`)
- [`wasm-pack`](https://rustwasm.github.io/wasm-pack/) (`cargo install wasm-pack`)
- Node.js 18+

## Démarrer

```bash
cd web
npm install
npm run dev      # compile le moteur Rust→WASM puis lance Vite
```

Ouvrir http://localhost:5173.

Les scripts `predev` / `prebuild` reconstruisent automatiquement le moteur
(`npm run build:engine`) avant de lancer Vite.

## Build de production

```bash
cd web
npm run build    # → web/dist/
npm run preview
```

## Image Docker (serveur maison)

```bash
docker build -t gridlet .
docker run -p 8081:80 gridlet   # http://localhost:8081
```

L'image compile le moteur en WASM, construit le front servi à la racine (`/`)
et le sert avec nginx (`deploy/nginx.conf`, type `application/wasm`). Elle se
construit aussi bien en arm64 (Raspberry Pi 5, Dokploy) qu'en x86_64.

## Production (gridlet.fr)

Chaque push sur `main` est testé, construit en image Docker (ghcr.io) puis mis
en ligne sur le VPS OVH par GitHub Actions. Préparation du serveur, DNS et
secrets à créer : [`deploy/vps/README.md`](deploy/vps/README.md).

## Tester le moteur (Rust)

```bash
cd engine
cargo test
```

## Fichiers d'atelier (découpe laser)

```bash
cd engine
cargo run --release --bin gridlet -- --mots "Paul,Camille,Arthur" --liste
cargo run --release --bin gridlet -- --mots "Paul,Camille:v,Arthur" \
  --mode scrabble --police elegante --case 20 --lettre 56 --titre "Famille Martin"
cargo run --release --bin gridlet -- --aide   # toutes les options
```

Pour l'offre « cadre prêt à accrocher », `--cadre 30x40` (formats 30x30, 30x40,
40x40, 40x50, 50x50, 50x70) calcule la taille des cases qui remplit le fond du
cadre, avec une marge, et le gabarit couvre alors tout le fond, avec la grille centrée.
La même règle est dans `engine/src/frame.rs` et `web/src/lib/config.js`.

Le dossier `./atelier` (option `--dossier`) reçoit :

| Fichier | Contenu |
| --- | --- |
| `plaque-N.gcode` | G-code GRBL : gravure (lignes aller-retour) puis découpe, origine au coin avant gauche de la zone utilisée |
| `plaque-N.svg` | plaque complète : gravure (noir, rempli) puis découpe (rouge `#FF0000`, trait fin) |
| `plaque-N-gravure.svg` | la gravure seule (un réglage LaserGRBL par fichier) |
| `plaque-N-decoupe.svg` | la découpe seule, à lancer après la gravure |
| `gabarit.pdf` | gabarit de collage A4, échelle 1:1, avec règle de contrôle de 50 mm |
| `grille.json` | la grille choisie (mots, positions) |

Les SVG sont en **millimètres réels**. Les tuiles sont rangées sur des plaques
de 460 × 810 mm par défaut (`--plaque`, `--marge`, `--espacement`), regroupées
par lettre (les lettres identiques sont interchangeables), pour utiliser le
moins de plaques possible. Le gabarit se découpe entre les tuiles, jamais au
milieu d'une case, et choisit portrait ou paysage selon ce qui demande le moins
de pages.

## Comment fonctionne l'algorithme

L'entrée : une liste de mots, chacun avec son sens autorisé (`horizontal`,
`vertical` ou `both`), et un écart minimum entre mots parallèles (0–5).

Le moteur **énumère** des grilles (pas une seule) :

1. Les mots sont normalisés (majuscules, accents repliés) pour comparer les
   lettres lors des croisements.
2. **Chaque mot est testé comme pivot de départ**, placé horizontalement.
3. Un backtracking ajoute les autres mots en générant **tous les croisements
   possibles** via les lettres communes. À chaque étape on choisit le mot
   connectable le plus contraint (MRV) et on explore tous ses placements.
4. Chaque placement est validé : une case = une seule lettre (pas de conflit),
   croisements perpendiculaires uniquement, pas de mots « collés » bout à bout,
   et respect de l'écart minimum entre mots parallèles.
5. Les grilles complètes sont **dédupliquées** (signature normalisée). Si aucune
   grille ne place tous les mots, les meilleures grilles partielles sont gardées.

### Tri esthétique (côté JS)

Le moteur renvoie la liste brute ; le front calcule les métriques et trie selon
le critère choisi :

| Critère | Optimise |
| --- | --- |
| **Esthétique** (défaut) | score combiné (croisements, densité, équilibre, centrage, compacité) |
| Compacité | moins d'espace vide |
| Équilibre | dimensions proches du carré |
| Centrage | lettres bien centrées |
| Croisements | maximum de points de croisement |
| Densité | remplissage maximal |

### Limites & pistes

- La recherche est bornée (≤ 400 grilles, budget de nœuds) pour rester instantanée.
- Pistes : génération du G-code et envoi au Raspberry Pi, commande en ligne (Supabase + Stripe), prix.
