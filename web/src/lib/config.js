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

export const SIZES = [
  { value: 'S', mm: 15, hint: 'cases 15 mm' },
  { value: 'M', mm: 20, hint: 'cases 20 mm' },
  { value: 'L', mm: 25, hint: 'cases 25 mm' },
]

/** Space between tiles once glued (mm), as in the gluing template. */
export const ASSEMBLY_GAP_MM = 2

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
