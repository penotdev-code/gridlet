// Live catalogue: prices and availability set in the admin page override the
// defaults of config.js. Read once at start-up; if the database cannot be
// reached the site keeps working with the built-in values.
import { SIZES, FRAMES, BACKGROUNDS, SHIPPING, OFFERS } from './config.js'

const num = (x) => Number(x)
const bySort = (a, b) => a.sort - b.sort

/** Replace the contents of a config array in place (it is imported by reference). */
function replace(target, items) {
  target.splice(0, target.length, ...items)
}

export function applyCatalog({ tiles, frames, backgrounds, shipping }) {
  for (const t of tiles ?? []) {
    const s = SIZES.find((x) => x.value === t.code)
    if (s) Object.assign(s, { label: t.label, price: num(t.price) })
  }
  if (frames) {
    replace(
      FRAMES,
      frames.filter((f) => f.available).sort(bySort)
        .map((f) => ({ value: f.code, w: f.width_mm, h: f.height_mm, price: num(f.price), parcel: f.parcel }))
    )
    // No frame on sale: the "ready to hang" offer is not shown.
    if (!FRAMES.length) replace(OFFERS, OFFERS.filter((o) => o.value !== 'cadre'))
  }
  const bgs = (backgrounds ?? []).filter((b) => b.available).sort(bySort)
  if (bgs.length) replace(BACKGROUNDS, bgs.map((b) => ({ value: b.code, label: b.label, color: b.color })))
  const ships = (shipping ?? []).filter((s) => s.available).sort(bySort)
  if (ships.length) {
    replace(
      SHIPPING,
      ships.map((s) => ({
        value: s.code,
        label: s.label,
        hint: s.hint,
        price: { lettres: num(s.price_lettres), petit: num(s.price_petit), grand: num(s.price_grand) },
      }))
    )
  }
}

/** Fetch the catalogue (at most `timeoutMs`), then apply it. Never throws. */
export async function loadCatalog(timeoutMs = 3000) {
  // Plain REST calls (read-only, public key): no Supabase library on the site.
  const url = import.meta.env.VITE_SUPABASE_URL
  const key = import.meta.env.VITE_SUPABASE_PUBLISHABLE_KEY
  if (!url || !key) return false
  const ctrl = new AbortController()
  const timer = setTimeout(() => ctrl.abort(), timeoutMs)
  const get = async (table) => {
    const r = await fetch(`${url}/rest/v1/${table}?select=*`, { headers: { apikey: key }, signal: ctrl.signal })
    if (!r.ok) throw new Error(`${table} : ${r.status}`)
    return r.json()
  }
  try {
    const [tiles, frames, backgrounds, shipping] = await Promise.all(
      ['tile_ranges', 'frames', 'backgrounds', 'shipping_methods'].map(get)
    )
    applyCatalog({ tiles, frames, backgrounds, shipping })
    return true
  } catch {
    return false
  } finally {
    clearTimeout(timer)
  }
}
