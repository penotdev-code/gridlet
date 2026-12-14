<script>
  // Mini maps of the other layouts; click one to switch.
  let { grids, index, onpick } = $props()

  const shape = (g) => {
    const u = Math.min(76 / Math.max(g.cols, g.rows), 14)
    return {
      w: g.cols * u,
      h: g.rows * u,
      s: Math.max(3, u - 1),
      cells: g.cells.map((c) => ({ x: c.col * u, y: c.row * u })),
    }
  }
</script>

<div class="row">
  {#each grids as g, i}
    {@const sh = shape(g)}
    <button class:on={i === index} onclick={() => onpick(i)} aria-label={`Disposition ${i + 1}`} aria-pressed={i === index}>
      <span class="map" style="width: {sh.w}px; height: {sh.h}px">
        {#each sh.cells as c}
          <span class="sq" style="left: {c.x}px; top: {c.y}px; width: {sh.s}px; height: {sh.s}px"></span>
        {/each}
      </span>
    </button>
  {/each}
</div>

<style>
  .row {
    display: flex;
    gap: 10px;
    overflow-x: auto;
    padding: 2px 2px 8px;
    scroll-snap-type: x proximity;
  }
  button {
    flex: none;
    width: 96px;
    height: 96px;
    padding: 8px;
    border-radius: 12px;
    border: 2px solid var(--line);
    background: var(--surface);
    display: flex;
    align-items: center;
    justify-content: center;
    scroll-snap-align: start;
    transition: transform 0.15s, border-color 0.15s;
  }
  button:hover {
    transform: translateY(-2px);
  }
  button.on {
    border-color: var(--accent);
  }
  .map {
    position: relative;
    display: block;
  }
  .sq {
    position: absolute;
    border-radius: 2px;
    background: var(--gold);
  }
</style>
