// Web Worker hosting the Rust/WASM engine, so the interface never freezes
// while grids are being computed.
import init, { generate_grid, render_grid_svg } from './pkg/gridlet_engine.js'
import wasmUrl from './pkg/gridlet_engine_bg.wasm?url'

const ready = init({ module_or_path: wasmUrl })

const HANDLERS = {
  generate: generate_grid,
  render: render_grid_svg,
}

self.onmessage = async ({ data }) => {
  const { id, type, payload } = data
  try {
    await ready
    const handler = HANDLERS[type]
    if (!handler) throw new Error(`Commande inconnue : ${type}`)
    self.postMessage({ id, ok: true, result: handler(payload) })
  } catch (e) {
    self.postMessage({ id, ok: false, error: String(e?.message ?? e) })
  }
}
