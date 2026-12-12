<script>
  // Realistic preview: one wooden tile per letter, laid out as the glued grid.
  // Tiles are keyed by letter occurrence, so switching layouts makes the same
  // wooden letters slide to their new places instead of being redrawn.
  import { scale } from 'svelte/transition'
  import { scrabblePoints, ASSEMBLY_GAP_MM } from './config.js'

  let { grid, mode, font, letterPct, cellMm, children } = $props()

  let boxW = $state(600)
  let boxH = $state(460)

  const fold = (ch) => ch.normalize('NFD').replace(/[̀-ͯ]/g, '').toUpperCase()

  const layout = $derived.by(() => {
    if (!grid) return null
    const pitchMm = cellMm + ASSEMBLY_GAP_MM
    const wMm = grid.cols * pitchMm - ASSEMBLY_GAP_MM
    const hMm = grid.rows * pitchMm - ASSEMBLY_GAP_MM
    const k = Math.max(0.5, Math.min((boxW - 48) / wMm, (boxH - 48) / hMm, 4))
    const seen = new Map()
    const cells = [...grid.cells].sort((a, b) => a.row - b.row || a.col - b.col)
    const tiles = cells.map((c, i) => {
      const f = fold(c.ch)
      const n = (seen.get(f) ?? 0) + 1
      seen.set(f, n)
      return {
        key: `${f}#${n}`,
        ch: c.ch,
        x: c.col * pitchMm * k,
        y: c.row * pitchMm * k,
        pts: mode === 'scrabble' ? scrabblePoints(c.ch) : null,
        delay: i * 15,
      }
    })
    return { tiles, w: wMm * k, h: hMm * k, cell: cellMm * k }
  })
</script>

<div class="stage" bind:clientWidth={boxW} bind:clientHeight={boxH}>
  {#if layout}
    <div
      class="board"
      style="width: {layout.w}px; height: {layout.h}px; --cell: {layout.cell}px; --letter: {(layout.cell * letterPct) / 100 * font.boost}px; --family: {font.family}; --weight: {font.weight}"
      role="img"
      aria-label={`Aperçu de la grille : ${grid.cells.length} lettres en bois`}
    >
      {#each layout.tiles as t (t.key)}
        <div
          class="tile"
          class:scrabble={mode === 'scrabble'}
          style="transform: translate({t.x}px, {t.y}px)"
          in:scale={{ duration: 380, delay: t.delay, start: 0.3, opacity: 0 }}
          out:scale={{ duration: 180, start: 0.5 }}
        >
          <span class="ch">{t.ch}</span>
          {#if t.pts}<span class="pts">{t.pts}</span>{/if}
        </div>
      {/each}
    </div>
  {:else}
    {@render children?.()}
  {/if}
</div>

<style>
  .stage {
    position: relative;
    flex: 1;
    min-height: 420px;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 24px;
    background: radial-gradient(circle at 50% 45%, #ffffff 0%, #f1f2ee 72%);
    overflow: hidden;
  }
  .board {
    position: relative;
    transition: width 0.35s ease, height 0.35s ease;
  }
  .tile {
    position: absolute;
    left: 0;
    top: 0;
    width: var(--cell);
    height: var(--cell);
    border-radius: calc(var(--cell) / 10);
    background:
      linear-gradient(135deg, rgba(255, 255, 255, 0.18), rgba(0, 0, 0, 0.05)),
      var(--wood);
    box-shadow:
      inset 0 1px 0 rgba(255, 255, 255, 0.35),
      0 3px 6px rgba(60, 40, 20, 0.28),
      0 0 0 1px rgba(90, 60, 30, 0.35);
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--wood-ink);
    transition:
      transform 0.55s cubic-bezier(0.2, 0.9, 0.25, 1.12),
      width 0.35s ease,
      height 0.35s ease;
    will-change: transform;
  }
  .ch {
    font-family: var(--family);
    font-weight: var(--weight);
    font-size: var(--letter);
    line-height: 1;
    transition: font-size 0.2s ease;
  }
  .scrabble .ch {
    transform: translate(-4%, -3%);
  }
  .pts {
    position: absolute;
    right: 9%;
    bottom: 7%;
    font-family: var(--family);
    font-weight: var(--weight);
    font-size: calc(var(--cell) * 0.2);
    line-height: 1;
  }
</style>
