# Gridlet

Générateur de grilles de mots croisés (style Scrabble) où les mots se croisent
sur leurs lettres communes.

- **Front** : Svelte 5 + Vite — saisie d'une liste de mots, **sens autorisé par
  mot** (horizontal / vertical / les deux), écart minimum, tri esthétique des
  résultats, pagination et statistiques.
- **Moteur** : crate Rust partagée, compilée en **WebAssembly** (exécutée dans
  un Web Worker du navigateur) et en **natif** (outil `gridlet` en ligne de
  commande, futur serveur). Elle énumère les grilles et produit le **fichier SVG
  prêt pour la découpe laser**, en millimètres.

```
gridlet/
├── engine/              # Crate Rust partagée (WASM + natif)
│   ├── fonts/           # Police embarquée (Poppins SemiBold, licence OFL)
│   └── src/
│       ├── lib.rs       # Points d'entrée WASM
│       ├── generate.rs  # Génération des grilles + tri esthétique
│       ├── render.rs    # Rendu SVG laser / aperçu bois
│       ├── outline.rs   # Contour de découpe (union + coins arrondis)
│       └── bin/gridlet.rs  # Outil en ligne de commande
└── web/                 # Application Svelte
    └── src/
        ├── engine/      # Wrapper JS + sortie wasm-pack (pkg/, générée)
        ├── lib/         # Composants (WordRow, GridView)
        └── App.svelte   # Interface principale
```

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

## Tester le moteur (Rust)

```bash
cd engine
cargo test
```

## Fichier pour la découpe laser

Le moteur produit un SVG dont les dimensions sont en **millimètres réels**
(`width="274mm"`), importé à l'échelle exacte par LightBurn, xTool Creative
Space, LaserGRBL ou Inkscape. Une couleur par opération :

| Calque | Couleur | Opération |
| --- | --- | --- |
| Découpe | rouge `#FF0000` | contour de la plaque (suit les mots ou rectangle, coins arrondis) |
| Cases | bleu `#0000FF` | gravure vectorielle du cadre de chaque case |
| Lettres | noir `#000000` | gravure remplie ; lettres et dédicace converties en tracés |

Les zones vides encerclées par les mots sont remplies (pas de chute), et les
fentes de moins de 3 mm sont comblées pour ne jamais découper un copeau fragile.
Le même rendu, en style « bois », sert d'aperçu dans l'interface : ce que le
client voit est exactement ce qui sera découpé.

### Outil en ligne de commande

```bash
cd engine
cargo run --release --bin gridlet -- --mots "Paul,Camille,Arthur" --liste
cargo run --release --bin gridlet -- --mots "Paul,Camille:v,Arthur" \
  --case 20 --dedicace "Famille Martin · 2026" --plateau 600x400 --sortie grille.svg
cargo run --release --bin gridlet -- --aide   # toutes les options
```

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
- Pistes : export DXF, police pochoir pour les lettres ajourées, sélection /
  épinglage de grilles favorites.
