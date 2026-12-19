// Server-side price of an order, recomputed from the catalogue tables: the
// price sent by the browser is never trusted. Mirrors quote() in
// web/src/lib/config.js; keep both in step.

export type TileRange = { code: string; label: string; min_mm: number; max_mm: number; price: number; sort: number }
export type Frame = { code: string; width_mm: number; height_mm: number; price: number; parcel: string; available: boolean }
export type Background = { code: string; label: string; available: boolean }
export type Shipping = {
  code: string
  label: string
  hint: string
  price_lettres: number
  price_petit: number
  price_grand: number
  available: boolean
}
export type Catalog = { tiles: TileRange[]; frames: Frame[]; backgrounds: Background[]; shipping: Shipping[] }

export class OrderError extends Error {}

const FONTS = ['moderne', 'elegante', 'machine', 'manuscrite']
const MODES = ['simple', 'scrabble']
const DIRECTIONS = ['both', 'horizontal', 'vertical']
const TILE_MIN = 12
const TILE_MAX = 35
const MAX_TILES = 600

const cents = (x: number) => Math.round(Number(x) * 100)
const isNum = (x: unknown, min: number, max: number): x is number =>
  typeof x === 'number' && Number.isFinite(x) && x >= min && x <= max

function fail(msg: string): never {
  throw new OrderError(msg)
}

/** Range (S, M, L…) of a tile size, as sizeRange() on the site. */
export function rangeFor(tiles: TileRange[], mm: number): TileRange {
  const sorted = [...tiles].sort((a, b) => a.sort - b.sort || Number(a.max_mm) - Number(b.max_mm))
  if (!sorted.length) fail('Catalogue des tuiles vide.')
  return sorted.find((r) => mm <= Number(r.max_mm)) ?? sorted[sorted.length - 1]
}

/** Checks the grid sent by the browser and returns it trimmed to known fields. */
function cleanGrid(g: any) {
  if (!g || typeof g !== 'object' || !Array.isArray(g.cells)) fail('Grille manquante.')
  if (!isNum(g.rows, 1, 200) || !isNum(g.cols, 1, 200)) fail('Grille invalide.')
  if (g.cells.length < 1 || g.cells.length > MAX_TILES) fail(`Une grille compte de 1 à ${MAX_TILES} lettres.`)
  const seen = new Set<string>()
  const cells = g.cells.map((c: any) => {
    if (!isNum(c?.row, 0, g.rows - 1) || !isNum(c?.col, 0, g.cols - 1)) fail('Case hors de la grille.')
    if (typeof c.ch !== 'string' || [...c.ch].length !== 1) fail('Lettre invalide.')
    const k = `${c.row},${c.col}`
    if (seen.has(k)) fail('Deux lettres sur la même case.')
    seen.add(k)
    return { row: c.row, col: c.col, ch: c.ch, crossing: !!c.crossing }
  })
  const int = (x: unknown) => (isNum(x, 0, 1e6) ? Math.round(x) : 0)
  return {
    rows: g.rows,
    cols: g.cols,
    crossings: int(g.crossings),
    letters: cells.length,
    words: int(g.words),
    islands: Math.max(1, int(g.islands)),
    cells,
  }
}

/**
 * Validates what the browser sent and prices it.
 * Returns the row to insert in `orders` (without customer / payment fields)
 * and the Stripe line items, in cents.
 */
export function priceOrder(input: any, cat: Catalog) {
  if (!input || typeof input !== 'object') fail('Commande vide.')
  const offer = input.offer
  if (offer !== 'lettres' && offer !== 'cadre') fail('Offre inconnue.')

  const words = Array.isArray(input.words) ? input.words : []
  if (!words.length || words.length > 60) fail('De 1 à 60 mots.')
  const cleanWords = words.map((w: any) => {
    if (typeof w?.text !== 'string' || !w.text.trim() || w.text.length > 40) fail('Mot invalide.')
    return { text: w.text.trim(), direction: DIRECTIONS.includes(w.direction) ? w.direction : 'both' }
  })

  const grid = cleanGrid(input.grid)

  const t = input.tile ?? {}
  if (!isNum(t.cell_size, TILE_MIN, TILE_MAX)) fail('Taille de tuile invalide.')
  if (!isNum(t.letter_ratio, 0.2, 0.9)) fail('Taille de lettre invalide.')
  if (!FONTS.includes(t.font)) fail('Police inconnue.')
  if (!MODES.includes(t.mode)) fail('Mode inconnu.')
  if (!isNum(t.assembly_gap, 0, 10)) fail('Espacement invalide.')
  const tile = { cell_size: t.cell_size, letter_ratio: t.letter_ratio, font: t.font, mode: t.mode, assembly_gap: t.assembly_gap }

  const range = rangeFor(cat.tiles, tile.cell_size)

  let frame: Frame | null = null
  let board: [number, number] | null = null
  let background: Background | null = null
  if (offer === 'cadre') {
    frame = cat.frames.find((f) => f.code === input.frame && f.available) ?? fail('Ce cadre n’est plus disponible.')
    background = cat.backgrounds.find((b) => b.code === input.background && b.available) ?? fail('Ce fond n’est plus disponible.')
    // The board is hung portrait or landscape: both sides must be the frame's.
    const b = input.board
    const ok =
      Array.isArray(b) && b.length === 2 &&
      ((b[0] === frame.width_mm && b[1] === frame.height_mm) || (b[0] === frame.height_mm && b[1] === frame.width_mm))
    if (!ok) fail('Dimensions du cadre incohérentes.')
    board = [b[0], b[1]]
    // The tiles must fit on the board (same margins as the site, give or take rounding).
    const p = tile.cell_size + tile.assembly_gap
    const w = grid.cols * p - tile.assembly_gap
    const h = grid.rows * p - tile.assembly_gap
    if (w > board[0] || h > board[1]) fail('La grille ne tient pas dans ce cadre.')
  }

  const ship = cat.shipping.find((s) => s.code === input.shipping && s.available) ?? fail('Mode de livraison indisponible.')
  const parcel = frame ? frame.parcel : 'lettres'
  const shipPrice = parcel === 'petit' ? ship.price_petit : parcel === 'grand' ? ship.price_grand : ship.price_lettres

  const n = grid.cells.length
  const unit = cents(range.price)
  const tilesCents = unit * n
  const frameCents = frame ? cents(frame.price) : 0
  const shipCents = cents(shipPrice)

  const mm = String(tile.cell_size).replace('.', ',')
  const lineItems = [
    {
      quantity: n,
      price_data: {
        currency: 'eur',
        unit_amount: unit,
        product_data: {
          name: `Tuile lettre gravée, gamme ${range.code} (${mm} mm)`,
          description: `MDF 3 mm couleur bois. Mots : ${cleanWords.map((w: any) => w.text).join(', ')}`.slice(0, 500),
        },
      },
    },
  ]
  if (frame) {
    lineItems.push({
      quantity: 1,
      price_data: {
        currency: 'eur',
        unit_amount: frameCents,
        product_data: {
          name: `Cadre ${frame.width_mm / 10} × ${frame.height_mm / 10} cm, lettres collées`,
          description: `Fond ${background!.label}`,
        },
      },
    })
  }

  const order = {
    offer,
    shipping_method: ship.code,
    config: {
      words: cleanWords,
      grid,
      tile,
      board,
      frame: frame?.code ?? null,
      background: background?.code ?? null,
      range: range.code,
    },
    tiles_total: tilesCents / 100,
    frame_total: frameCents / 100,
    shipping_total: shipCents / 100,
    total: (tilesCents + frameCents + shipCents) / 100,
  }
  const shipping = { label: ship.label, hint: ship.hint, amount: shipCents, relay: ship.code === 'relais' }
  return { order, lineItems, shipping }
}
