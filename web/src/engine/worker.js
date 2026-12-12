// Web Worker hosting the Rust/WASM engine, so the interface never freezes
// while grids are being computed.
import init, { generate_grid } from './pkg/gridlet_engine.js'
import wasmUrl from './pkg/gridlet_engine_bg.wasm?url'

const ready = init({ module_or_path: wasmUrl })

self.onmessage = async ({ data }) => {
  const { id, payload } = data
  try {
    await ready
    self.postMessage({ id, ok: true, result: generate_grid(payload) })
  } catch (e) {
    self.postMessage({ id, ok: false, error: String(e?.message ?? e) })
  }
}
