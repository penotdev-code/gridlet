<script>
  // Step 3: letter height and tile size. Every tile is cut on its own from
  // 3 mm wood-coloured MDF; the workshop glues them onto a backing board.
  import Choice from './Choice.svelte'
  import { SIZES, MATERIAL } from './config.js'

  let { letterPct, size, onletter, onsize } = $props()
</script>

<div class="card">
  <div>
    <h2>La gravure</h2>
    <p class="lead">
      Chaque lettre est découpée à part dans du {MATERIAL}, puis collée une à une pour former votre
      grille.
    </p>
  </div>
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
  <Choice label="Taille des cases" options={SIZES} value={size} onchange={onsize} columns={3}>
    {#snippet children(o)}
      <span class="size">
        <strong>{o.value}</strong>
        <small>{o.hint}</small>
      </span>
    {/snippet}
  </Choice>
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
  .size {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
  }
  .size strong {
    font-size: 16px;
  }
  .size small {
    font-size: 12px;
    color: var(--muted);
  }
</style>
