<script>
  // Step 3: what the customer receives. Loose letters (glued at home, sized
  // S/M/L) or a ready-to-hang standard frame, where the tile size is computed
  // so the grid fills the backing board. Plus the letter height.
  import Choice from './Choice.svelte'
  import { SIZES, OFFERS, FRAMES, MATERIAL } from './config.js'

  let { offer, size, frame, fits, suggested, letterPct, onoffer, onsize, onframe, onletter } = $props()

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
    <Choice label="Taille des cases" options={SIZES} value={size} onchange={onsize} columns={3}>
      {#snippet children(o)}
        <span class="size">
          <strong>{o.value}</strong>
          <small>{o.hint}</small>
        </span>
      {/snippet}
    </Choice>
  {:else}
    <Choice label="Taille du cadre" options={frameOptions} value={frame} onchange={onframe} columns={3}>
      {#snippet children(o)}
        <span class="size">
          {#if o.value === suggested}<em>Conseillé</em>{/if}
          <strong>{cm(o.w)} × {cm(o.h)}</strong>
          <small>{o.fit ? `${String(o.fit.cell).replace('.', ',')} mm` : 'trop petit'}</small>
        </span>
      {/snippet}
    </Choice>
    <p class="hint">Formats standards en cm, avec la taille des cases. Les lettres sont agrandies pour remplir le cadre.</p>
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
