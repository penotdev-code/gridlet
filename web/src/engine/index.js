// Promise-based client for the engine worker (see worker.js). The Rust/WASM
// grid search runs off the main thread so animations stay smooth.
//
// Workshop files (laser sheets, gluing template) are produced by the native
// build of the same crate (`gridlet` CLI today, the order server later), not
// in the browser.

let worker = null
let nextId = 0
const pending = new Map()

function getWorker() {
  if (!worker) {
    worker = new Worker(new URL('./worker.js', import.meta.url), { type: 'module' })
    worker.onmessage = ({ data }) => {
      const p = pending.get(data.id)
      if (!p) return
      pending.delete(data.id)
      data.ok ? p.resolve(data.result) : p.reject(new Error(data.error))
    }
    worker.onerror = (e) => {
      for (const p of pending.values()) p.reject(new Error(e.message || 'Erreur du moteur'))
      pending.clear()
    }
  }
  return worker
}

/**
 * Generate crossword grids.
 * @param {{ words: { text: string, direction: 'horizontal'|'vertical'|'both' }[],
 *           gap: number }} input
 * @returns {Promise<{ grids: any[], count: number, pivots_tested: number, truncated: boolean }>}
 */
export function generateGrid(input) {
  return new Promise((resolve, reject) => {
    const id = nextId++
    pending.set(id, { resolve, reject })
    // Plain JSON copy: Svelte state proxies cannot cross the worker boundary.
    getWorker().postMessage({ id, payload: JSON.parse(JSON.stringify(input)) })
  })
}
