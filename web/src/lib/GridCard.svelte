<script>
  // A result card: realistic preview of the laser-cut plate, its physical size
  // and a download of the laser-ready SVG. The preview is produced by the same
  // Rust renderer as the cutting file, so what is shown is what gets cut.
  import { renderSvg, downloadSvg } from '../engine/index.js'

  let { grid, rank, options = {} } = $props()

  // Unique SVG ids per card (gradients/filters must not collide on the page).
  const uid = `c${Math.random().toString(36).slice(2, 8)}-`

  let preview = $state(null) // { svg, width, height }
  let failed = $state(false)
  let downloading = $state(false)

  $effect(() => {
    let alive = true
    failed = false
    renderSvg(grid, { ...options, style: 'preview', id_prefix: uid })
      .then((out) => alive && (preview = out))
      .catch(() => alive && (failed = true))
    return () => (alive = false)
  })

  const cm = (mm) => (mm / 10).toLocaleString('fr-FR', { maximumFractionDigits: 1 })

  async function download() {
    downloading = true
    try {
      const out = await renderSvg(grid, { ...options, style: 'laser' })
      const name = grid.cells.length ? `gridlet-${rank}-${Math.round(out.width)}x${Math.round(out.height)}mm.svg` : 'gridlet.svg'
      downloadSvg(out.svg, name)
    } finally {
      downloading = false
    }
  }
</script>

<div class="card">
  <div class="rank">#{rank}</div>
  <div class="preview">
    {#if preview}
      <div class="plate">{@html preview.svg}</div>
    {:else if failed}
      <span class="muted">Aperçu indisponible</span>
    {:else}
      <span class="muted">…</span>
    {/if}
  </div>
  <div class="stats">
    <span title="Mots placés">{grid.words} mots</span>
    <span title="Croisements">⛓ {grid.crossings}</span>
    {#if preview}
      <span title="Dimensions de la plaque">{cm(preview.width)} × {cm(preview.height)} cm</span>
    {/if}
  </div>
  <button class="dl" onclick={download} disabled={downloading} title="Fichier SVG en millimètres : rouge = découpe, bleu = cases, noir = lettres">
    {downloading ? '…' : 'Télécharger le SVG laser'}
  </button>
</div>

<style>
  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 12px;
    padding: 18px 16px 14px;
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 14px;
    box-shadow: var(--shadow);
    transition: transform 0.12s, box-shadow 0.12s;
  }
  .card:hover {
    transform: translateY(-2px);
    box-shadow: 0 4px 10px rgba(44, 42, 38, 0.08), 0 12px 28px rgba(44, 42, 38, 0.1);
  }
  .rank {
    position: absolute;
    top: 10px;
    left: 12px;
    font-size: 12px;
    font-weight: 700;
    color: var(--muted);
  }
  .preview {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 100%;
    min-height: 160px;
  }
  .plate {
    width: 100%;
    display: flex;
    justify-content: center;
  }
  .plate :global(svg) {
    width: 100%;
    height: auto;
    max-height: 260px;
  }
  .muted {
    color: var(--muted);
    font-size: 13px;
  }
  .stats {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    gap: 6px 12px;
    font-size: 12.5px;
    color: var(--muted);
  }
  .stats span {
    white-space: nowrap;
  }
  .dl {
    width: 100%;
    padding: 8px 10px;
    border: 1px solid var(--line);
    border-radius: 9px;
    background: var(--surface);
    color: var(--ink);
    font-size: 13px;
    font-weight: 600;
    transition: background 0.12s, border-color 0.12s;
  }
  .dl:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--accent);
  }
  .dl:disabled {
    opacity: 0.6;
  }
</style>
