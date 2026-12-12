// Promise-based client for the engine worker (see worker.js). The Rust/WASM
// engine runs off the main thread so animations stay smooth during a search.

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

function call(type, payload) {
  return new Promise((resolve, reject) => {
    const id = nextId++
    pending.set(id, { resolve, reject })
    // Plain JSON copy: Svelte state proxies cannot cross the worker boundary.
    getWorker().postMessage({ id, type, payload: JSON.parse(JSON.stringify(payload)) })
  })
}

/**
 * Generate crossword grids.
 * @param {{ words: { text: string, direction: 'horizontal'|'vertical'|'both' }[],
 *           gap: number }} input
 * @returns {Promise<{ grids: any[], count: number, pivots_tested: number, truncated: boolean }>}
 */
export function generateGrid(input) {
  return call('generate', input)
}

/**
 * Render a grid as an SVG plate (sizes in millimetres).
 * Options mirror the Rust `RenderOptions` (snake_case): cell_size, cell_spacing,
 * margin, corner_radius, outline ('shape'|'rect'), dedication, style
 * ('laser'|'preview'), max_width, max_height…
 * @returns {Promise<{ svg: string, width: number, height: number, fits: boolean|null }>}
 */
export function renderSvg(grid, options = {}) {
  const { m, aesthetic, ...plain } = grid
  return call('render', { grid: plain, options })
}

/** Trigger a browser download of an SVG string. */
export function downloadSvg(svg, filename) {
  const url = URL.createObjectURL(new Blob([svg], { type: 'image/svg+xml' }))
  const a = Object.assign(document.createElement('a'), { href: url, download: filename })
  document.body.appendChild(a)
  a.click()
  a.remove()
  setTimeout(() => URL.revokeObjectURL(url), 1000)
}
