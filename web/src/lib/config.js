// Product options. Values mirror the Rust `TileOptions` (engine/src/pieces.rs)
// so an order can be replayed by the workshop tooling.

export const MODES = [
  { value: 'simple', label: 'Lettre seule', icon: 'A' },
  { value: 'scrabble', label: 'Scrabble', icon: 'A₁' },
]

export const FONTS = [
  { value: 'moderne', label: 'Moderne', family: "'Poppins', sans-serif", weight: 600, boost: 1 },
  { value: 'elegante', label: 'Élégante', family: "'Fraunces', serif", weight: 600, boost: 1 },
  { value: 'machine', label: 'Machine à écrire', family: "'Space Mono', monospace", weight: 700, boost: 1 },
  { value: 'manuscrite', label: 'Manuscrite', family: "'Caveat', cursive", weight: 700, boost: 1.2 },
]

/**
 * Price ranges of loose letters: each tile size (mm) belongs to one range.
 * `mm` is the size picked when the customer taps the range.
 */
export const SIZES = [
  { value: 'S', label: 'Petites', min: 12, max: 17, mm: 15 },
  { value: 'M', label: 'Moyennes', min: 18, max: 24, mm: 20 },
  { value: 'L', label: 'Grandes', min: 25, max: 35, mm: 28 },
]

/** Price range (S, M or L) of a tile size. */
export function sizeRange(mm) {
  return SIZES.find((s) => mm <= s.max) ?? SIZES.at(-1)
}

/** Space between tiles once glued (mm), as in the gluing template. */
export const ASSEMBLY_GAP_MM = 2
/** Range offered for the space between tiles in a frame (mm). */
export const GAP_MIN = 0
export const GAP_MAX = 10

export const MATERIAL = 'MDF 3 mm, couleur bois'

const POINTS = {
  A: 1, E: 1, I: 1, L: 1, N: 1, O: 1, R: 1, S: 1, T: 1, U: 1,
  D: 2, G: 2, M: 2, B: 3, C: 3, P: 3, F: 4, H: 4, V: 4,
  J: 8, Q: 8, K: 10, W: 10, X: 10, Y: 10, Z: 10,
}

/** French Scrabble value of a letter (accents ignored), or null. */
export function scrabblePoints(ch) {
  const base = ch.normalize('NFD').replace(/[̀-ͯ]/g, '').toUpperCase()
  return POINTS[base] ?? null
}

// --- Offers ------------------------------------------------------------------

export const OFFERS = [
  { value: 'lettres', label: 'Lettres seules', hint: 'à coller vous-même' },
  { value: 'cadre', label: 'Cadre prêt à accrocher', hint: 'lettres déjà collées' },
]

/**
 * Standard frame sizes (backing board, mm, portrait), as found in DIY stores.
 * Mirrors engine/src/frame.rs: keep both in step.
 */
export const FRAMES = [
  { value: '30x30', w: 300, h: 300 },
  { value: '30x40', w: 300, h: 400 },
  { value: '40x40', w: 400, h: 400 },
  { value: '40x50', w: 400, h: 500 },
  { value: '50x50', w: 500, h: 500 },
  { value: '50x70', w: 500, h: 700 },
]
const CELL_MIN = 12
const CELL_MAX = 35
const MARGIN_RATIO = 0.1
const MARGIN_MIN = 25
/** Below this tile size, a frame is not the one we suggest first. */
const CELL_COMFORT = 18

function cellFor(cols, rows, w, h, gap) {
  const m = Math.max(MARGIN_RATIO * Math.min(w, h), MARGIN_MIN)
  const byW = (w - 2 * m + gap) / cols - gap
  const byH = (h - 2 * m + gap) / rows - gap
  return Math.floor(Math.min(byW, byH, CELL_MAX) * 2) / 2
}

/**
 * How a `cols × rows` grid sits in `frame`: tile side (mm) and board size as
 * hung (landscape when that gives bigger tiles), or null if it does not fit.
 */
export function fitFrame(frame, cols, rows, gap = ASSEMBLY_GAP_MM) {
  const portrait = cellFor(cols, rows, frame.w, frame.h, gap)
  const landscape = cellFor(cols, rows, frame.h, frame.w, gap)
  const [cell, w, h] = landscape > portrait ? [landscape, frame.h, frame.w] : [portrait, frame.w, frame.h]
  return cell >= CELL_MIN ? { cell, w, h } : null
}

/** The frame we suggest: the smallest with comfortable tiles, else the biggest that fits. */
export function suggestFrame(cols, rows, gap = ASSEMBLY_GAP_MM) {
  const ok = FRAMES.filter((f) => fitFrame(f, cols, rows, gap))
  return (ok.find((f) => fitFrame(f, cols, rows, gap).cell >= CELL_COMFORT) ?? ok.at(-1))?.value ?? null
}

/** Tile size range offered (mm). Mirrors CELL_MIN / CELL_MAX in engine/src/frame.rs. */
export const TILE_MIN = 12
export const TILE_MAX = 35

/**
 * Backing paper for the frame (Canson-type drawing paper, bought by the
 * workshop). Colours are approximate, for the preview.
 */
export const BACKGROUNDS = [
  { value: 'blanc', label: 'Blanc', color: '#f7f6f2' },
  { value: 'ivoire', label: 'Ivoire', color: '#efe6d2' },
  { value: 'sable', label: 'Sable', color: '#dcc9a6' },
  { value: 'gris-perle', label: 'Gris perle', color: '#c9cbc8' },
  { value: 'ardoise', label: 'Ardoise', color: '#5b6166' },
  { value: 'bleu-nuit', label: 'Bleu nuit', color: '#23324a' },
  { value: 'vert-sapin', label: 'Vert sapin', color: '#2f4a3c' },
  { value: 'noir', label: 'Noir', color: '#1d1d1d' },
]
