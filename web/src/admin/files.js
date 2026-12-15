// Workshop files of an order, produced in the browser by the same Rust engine
// as the command-line tool (WebAssembly build with the `atelier` feature),
// plus the files stored with the order in Supabase Storage, zipped together.
import init, { workshop_files } from './pkg/gridlet_atelier.js'
import wasmUrl from './pkg/gridlet_atelier_bg.wasm?url'
import { zipSync, strToU8 } from 'fflate'
import { sb } from './client.js'

let ready = null
const engine = () => (ready ??= init({ module_or_path: wasmUrl }))

export const STATUSES = [
  { value: 'a_produire', label: 'À produire' },
  { value: 'en_production', label: 'En production' },
  { value: 'expediee', label: 'Expédiée' },
  { value: 'livree', label: 'Livrée' },
  { value: 'annulee', label: 'Annulée' },
]
export const statusLabel = (v) => STATUSES.find((s) => s.value === v)?.label ?? v

export const FONT_LABEL = { moderne: 'Moderne', elegante: 'Élégante', machine: 'Machine à écrire', manuscrite: 'Manuscrite' }
export const MODE_LABEL = { simple: 'Lettre seule', scrabble: 'Scrabble' }
export const OFFER_LABEL = { lettres: 'Lettres seules', cadre: 'Cadre prêt à accrocher' }

export const orderName = (o) => `commande-${String(o.number).padStart(4, '0')}`
export const euros = (x) =>
  Number(x ?? 0).toLocaleString('fr-FR', { minimumFractionDigits: 2, maximumFractionDigits: 2 }) + ' €'
const date = (d) => (d ? new Date(d).toLocaleString('fr-FR', { dateStyle: 'long', timeStyle: 'short' }) : '–')

/** The words of an order, as text. */
export function wordsOf(o) {
  return (o.config?.words ?? []).map((w) => (typeof w === 'string' ? w : w.text)).join(', ')
}

/** Letters to cut, grouped: "A × 3, B × 1…" */
export function letterCounts(grid) {
  const n = {}
  for (const c of grid?.cells ?? []) n[c.ch] = (n[c.ch] ?? 0) + 1
  return Object.entries(n).sort(([a], [b]) => a.localeCompare(b, 'fr')).map(([ch, k]) => `${ch} × ${k}`).join(', ')
}

/** Files generated from the order's configuration. */
export async function generateFiles(o) {
  const c = o.config ?? {}
  if (!c.grid) throw new Error("Cette commande n'a pas de grille enregistrée : fichiers impossibles à produire.")
  await engine()
  return workshop_files({
    grid: c.grid,
    tile: c.tile ?? {},
    board: c.board ?? null,
    title: c.title ?? `#${o.number} · ${wordsOf(o)}`,
  })
}

/** Plain-text production sheet of an order. */
export function orderSheet(o, gen) {
  const c = o.config ?? {}
  const t = c.tile ?? {}
  const cust = o.customer ?? {}
  const a = o.shipping_address ?? {}
  const lines = [
    `GRIDLET · COMMANDE #${o.number}`,
    `Passée le ${date(o.created_at)}${o.paid_at ? ` · payée le ${date(o.paid_at)}` : ''}`,
    `Statut : ${statusLabel(o.status)}`,
    '',
    'CLIENT',
    `  ${cust.name ?? ''}`,
    cust.email ? `  ${cust.email}` : null,
    cust.phone ? `  ${cust.phone}` : null,
    '',
    `LIVRAISON : ${o.shipping_method ?? '–'}`,
    a.relay ? `  Point relais : ${a.relay}` : null,
    ...[a.line1, a.line2, [a.postal_code, a.city].filter(Boolean).join(' '), a.country].filter(Boolean).map((l) => `  ${l}`),
    o.tracking_number ? `  Suivi : ${o.tracking_number}` : null,
    '',
    'PRODUIT',
    `  Offre : ${OFFER_LABEL[o.offer] ?? o.offer}`,
    `  Mots : ${wordsOf(o)}`,
    `  Style : ${MODE_LABEL[t.mode] ?? t.mode ?? 'Lettre seule'} · police ${FONT_LABEL[t.font] ?? t.font ?? 'Moderne'}`,
    `  Tuiles : ${t.cell_size ?? 20} mm${c.range ? ` (palier ${c.range})` : ''} · lettres à ${Math.round((t.letter_ratio ?? 0.56) * 100)} % · espace collage ${t.assembly_gap ?? 2} mm`,
    c.frame ? `  Cadre : ${c.frame} cm${c.board ? ` (fond ${c.board[0]} × ${c.board[1]} mm)` : ''}` : null,
    c.background ? `  Fond : ${c.background}` : null,
    c.grid ? `  Grille : ${c.grid.cols} × ${c.grid.rows} cases, ${c.grid.cells.length} tuiles` : null,
    c.grid ? `  Lettres : ${letterCounts(c.grid)}` : null,
    gen ? `  Assemblée : ${(gen.grid_width / 10).toFixed(1)} × ${(gen.grid_height / 10).toFixed(1)} cm · ${gen.sheets} plaque(s)` : null,
    '',
    'MONTANTS (TTC)',
    `  Lettres ${euros(o.tiles_total)} · Cadre ${euros(o.frame_total)} · Livraison ${euros(o.shipping_total)}`,
    `  Total ${euros(o.total)}`,
    o.admin_note ? `\nNOTE\n  ${o.admin_note}` : null,
  ]
  return lines.filter((l) => l !== null).join('\n') + '\n'
}

/** Files saved with the order in the private "orders" bucket. */
export async function storedFiles(o) {
  const { data, error } = await sb.storage.from('orders').list(o.id, { limit: 100 })
  if (error) throw new Error(error.message)
  return (data ?? []).filter((f) => f.id)
}

export async function storedFileBytes(o, name) {
  const { data, error } = await sb.storage.from('orders').download(`${o.id}/${name}`)
  if (error) throw new Error(error.message)
  return new Uint8Array(await data.arrayBuffer())
}

/** { path: bytes } of everything for one order, under `prefix`. */
async function orderEntries(o, prefix = '') {
  const out = {}
  let gen = null
  try {
    gen = await generateFiles(o)
    for (const f of gen.files) out[prefix + f.name] = f.bytes ? new Uint8Array(f.bytes) : strToU8(f.text)
  } catch (e) {
    out[prefix + 'ERREUR-fichiers.txt'] = strToU8(String(e.message ?? e) + '\n')
  }
  out[prefix + 'fiche-commande.txt'] = strToU8(orderSheet(o, gen))
  out[prefix + 'commande.json'] = strToU8(JSON.stringify(o, null, 2))
  for (const f of await storedFiles(o).catch(() => [])) {
    out[`${prefix}enregistres/${f.name}`] = await storedFileBytes(o, f.name)
  }
  return out
}

export function download(name, bytes, mime = 'application/octet-stream') {
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }))
  const a = Object.assign(document.createElement('a'), { href: url, download: name })
  document.body.append(a)
  a.click()
  a.remove()
  setTimeout(() => URL.revokeObjectURL(url), 10_000)
}

/** One zip per order: workshop files, sheet, raw order, stored files. */
export async function downloadOrderZip(o) {
  const zip = zipSync(await orderEntries(o), { level: 6 })
  download(`${orderName(o)}.zip`, zip, 'application/zip')
}

/** One zip with a folder per order. */
export async function downloadBatchZip(orders, name) {
  const all = {}
  for (const o of orders) Object.assign(all, await orderEntries(o, `${orderName(o)}/`))
  download(name, zipSync(all, { level: 6 }), 'application/zip')
}
