<script>
  // Step 3: what the customer receives. Loose letters (glued at home, sized
  // S/M/L) or a ready-to-hang standard frame, where the tile size is computed
  // so the grid fills the backing board. Plus the letter height.
  import Choice from './Choice.svelte'
  import { SIZES, sizeRange, OFFERS, FRAMES, MATERIAL, TILE_MIN, TILE_MAX, BACKGROUNDS, GAP_MIN, GAP_MAX, euros } from './config.js'

  let {
    offer, tileMm, frame, fits, suggested, frameTile, maxTile, bg, letterPct,
    onoffer, ontile, onframe, onframetile, onbg, onletter, frameGap, ongap,
  } = $props()

  const range = $derived(sizeRange(tileMm))
  const frameMm = $derived(maxTile ? Math.min(frameTile ?? maxTile, maxTile) : null)
  const frameRange = $derived(frameMm ? sizeRange(frameMm) : null)
  // S/M/L ranges this frame can reach, cut to the slider's span.
  const frameRanges = $derived(
    maxTile ? SIZES.filter((r) => r.min <= maxTile).map((r) => ({ ...r, top: Math.min(r.max, Math.floor(maxTile)) })) : []
  )
  function pickFrameRange(r) {
    const v = Math.min(r.mm, maxTile)
    onframetile(v >= maxTile ? null : v)
  }
  const span = TILE_MAX - TILE_MIN + 1
  const mm = (v) => String(v).replace('.', ',') + ' mm'

  const frameOptions = $derived(
    FRAMES.map((f) => ({ ...f, fit: fits[f.value], disabled: !fits[f.value] }))
  )
  const cm = (v) => v / 10
</script>

<div class="card">
  <div>
    <h2>Le format</h2>
    <p class="lead">
      Chaque lettre est découpée à part dans du {MATERIAL}. Recevez-les à coller vous-même, ou
      directement collées dans un cadre.
    </p>
  </div>

  <Choice label="Vous recevez" options={OFFERS} value={offer} onchange={onoffer}>
    {#snippet children(o)}
      <span class="offer">
        <span class="icon" aria-hidden="true">
          {#if o.value === 'lettres'}
            <svg width="30" height="30" viewBox="0 0 30 30"><rect x="2" y="9" width="11" height="11" rx="2" fill="var(--wood)" transform="rotate(-8 7 14)" /><rect x="15" y="5" width="11" height="11" rx="2" fill="var(--wood)" transform="rotate(10 20 10)" /><rect x="10" y="17" width="11" height="11" rx="2" fill="var(--wood)" /></svg>
          {:else}
            <svg width="30" height="30" viewBox="0 0 30 30"><rect x="2" y="2" width="26" height="26" rx="2" fill="#f7f3ea" stroke="var(--wood-ink)" stroke-width="3" /><rect x="8" y="12" width="6" height="6" rx="1" fill="var(--wood)" /><rect x="15" y="12" width="6" height="6" rx="1" fill="var(--wood)" /><rect x="15" y="19" width="6" height="6" rx="1" fill="var(--wood)" /></svg>
          {/if}
        </span>
        <strong>{o.label}</strong>
        <small>{o.hint}</small>
      </span>
    {/snippet}
  </Choice>

  {#if offer === 'lettres'}
    <div class="slider">
      <div class="row">
        <label for="taille-tuiles">Taille des tuiles</label>
        <output for="taille-tuiles">{mm(tileMm)} · gamme {range.value}</output>
      </div>
      <input id="taille-tuiles" type="range" min={TILE_MIN} max={TILE_MAX} step="1" value={tileMm}
        oninput={(e) => ontile(Number(e.currentTarget.value))} />
      <div class="ranges" role="radiogroup" aria-label="Gamme de taille">
        {#each SIZES as r (r.value)}
          <button
            role="radio"
            aria-checked={range.value === r.value}
            class:on={range.value === r.value}
            style="flex: {r.max - r.min + 1}"
            title={`${r.label} lettres`}
            onclick={() => ontile(r.mm)}
          >
            <strong>{r.value}</strong>
            <small>{r.min}–{r.max} mm</small>
            <small class="each">{euros(r.price)} / tuile</small>
          </button>
        {/each}
      </div>
      <p class="hint">Prix par tuile découpée : une lettre partagée par deux mots compte une seule fois.</p>
    </div>
  {:else}
    <Choice label="Taille du cadre" options={frameOptions} value={frame} onchange={onframe} columns={3}>
      {#snippet children(o)}
        <span class="size">
          {#if o.value === suggested}<em>Conseillé</em>{/if}
          <strong>{cm(o.w)} × {cm(o.h)}</strong>
          <small>{o.fit ? `${String(o.fit.cell).replace('.', ',')} mm` : 'trop petit'}</small>
          <small>{euros(o.price)}</small>
        </span>
      {/snippet}
    </Choice>
    <p class="hint">Formats standards en cm, avec la plus grande taille de tuile possible. Prix du cadre seul, tuiles en plus.</p>
    {#if maxTile}
      <div class="slider">
        <div class="row">
          <label for="taille-tuiles-cadre">Taille des tuiles</label>
          <output for="taille-tuiles-cadre">{mm(frameMm)}{frameTile == null ? ' · max' : ''} · gamme {frameRange.value}</output>
        </div>
        <input id="taille-tuiles-cadre" type="range" min={TILE_MIN} max={maxTile} step="0.5"
          value={Math.min(frameTile ?? maxTile, maxTile)}
          oninput={(e) => { const v = Number(e.currentTarget.value); onframetile(v >= maxTile ? null : v) }} />
        <div class="ranges" role="radiogroup" aria-label="Gamme de taille">
          {#each frameRanges as r (r.value)}
            <button
              role="radio"
              aria-checked={frameRange.value === r.value}
              class:on={frameRange.value === r.value}
              style="flex: 1"
              title={`${r.label} lettres`}
              onclick={() => pickFrameRange(r)}
            >
              <strong>{r.value}</strong>
              <small>{r.min}–{r.top} mm</small>
              <small class="each">{euros(r.price)} / tuile</small>
            </button>
          {/each}
        </div>
        <p class="hint">Prix par tuile découpée, en plus du cadre. La taille maximale dépend du cadre choisi.</p>
      </div>
    {/if}
    <div class="slider">
      <div class="row">
        <label for="espace-lettres">Espace entre les lettres</label>
        <output for="espace-lettres">{mm(frameGap)}</output>
      </div>
      <input id="espace-lettres" type="range" min={GAP_MIN} max={GAP_MAX} step="0.5" value={frameGap}
        oninput={(e) => ongap(Number(e.currentTarget.value))} />
    </div>
    <fieldset class="colors">
      <legend>Couleur du fond <span>(papier dessin)</span></legend>
      <div class="swatches" role="radiogroup" aria-label="Couleur du fond">
        {#each BACKGROUNDS as b (b.value)}
          <button role="radio" aria-checked={bg === b.value} aria-label={b.label} title={b.label}
            class:on={bg === b.value} style="--c: {b.color}" onclick={() => onbg(b.value)}></button>
        {/each}
      </div>
      <p class="hint">{BACKGROUNDS.find((b) => b.value === bg)?.label}</p>
    </fieldset>
  {/if}

  <div>
    <div class="row">
      <label for="taille-lettres">Taille des lettres</label>
      <output for="taille-lettres">{letterPct} %</output>
    </div>
    <input
      id="taille-lettres"
      type="range"
      min="35"
      max="80"
      step="1"
      value={letterPct}
      oninput={(e) => onletter(Number(e.currentTarget.value))}
    />
  </div>
</div>

<style>
  .card {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 16px;
    padding: 22px;
    display: flex;
    flex-direction: column;
    gap: 20px;
  }
  h2 {
    margin: 0;
    font-family: var(--display);
    font-size: 22px;
  }
  .lead {
    margin: 6px 0 0;
    font-size: 14px;
    line-height: 1.5;
    color: var(--muted);
  }
  .hint {
    margin: -10px 0 0;
    font-size: 12px;
    color: var(--muted);
  }
  .slider {
    margin-top: -6px;
  }
  .ranges {
    display: flex;
    gap: 3px;
    margin-top: 6px;
  }
  .ranges button {
    min-width: 0;
    padding: 6px 4px;
    border: none;
    border-radius: 8px;
    background: var(--bg);
    color: var(--muted);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1px;
    transition: background 0.2s, color 0.2s;
  }
  .ranges button strong {
    font-size: 15px;
  }
  .ranges button small.each {
    font-weight: 600;
  }
  .ranges button small {
    font-size: 10.5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 100%;
  }
  .ranges button.on {
    background: var(--accent);
    color: #fff;
  }
  .slider .hint {
    margin: 8px 0 0;
  }
  .colors {
    border: none;
    margin: 0;
    padding: 0;
  }
  .colors legend {
    padding: 0;
    margin-bottom: 10px;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  .colors legend span {
    text-transform: none;
    letter-spacing: 0;
    font-weight: 400;
  }
  .swatches {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .swatches button {
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: 2px solid var(--surface);
    background: var(--c);
    box-shadow: 0 0 0 1px var(--line-strong);
    transition: transform 0.12s, box-shadow 0.15s;
  }
  .swatches button:hover {
    transform: scale(1.08);
  }
  .swatches button.on {
    box-shadow: 0 0 0 2px var(--accent);
  }
  .colors .hint {
    margin: 8px 0 0;
  }
  .row {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  label {
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  output {
    font-weight: 700;
    color: var(--accent);
  }
  input[type='range'] {
    width: 100%;
    margin-top: 12px;
    accent-color: var(--accent);
  }
  .offer {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    padding: 4px 0;
  }
  .offer strong {
    font-size: 14px;
  }
  .offer small,
  .size small {
    font-size: 12px;
    color: var(--muted);
  }
  .size {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
  }
  .size strong {
    font-size: 16px;
  }
  em {
    position: absolute;
    top: -20px;
    padding: 1px 7px;
    border-radius: 999px;
    background: var(--accent);
    color: #fff;
    font-size: 10px;
    font-style: normal;
    font-weight: 600;
  }
</style>
