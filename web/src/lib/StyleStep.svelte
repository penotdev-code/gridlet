<script>
  // Step 2: tile style (letter alone or Scrabble) and engraving font.
  import Choice from './Choice.svelte'
  import { MODES, FONTS } from './config.js'

  let { mode, font, onmode, onfont } = $props()
</script>

<div class="card">
  <h2>Le style</h2>
  <Choice label="Mode" options={MODES} value={mode} onchange={onmode}>
    {#snippet children(o)}
      <span class="mode">
        <span class="glyph">{o.icon}</span>
        <span class="name">{o.label}</span>
      </span>
    {/snippet}
  </Choice>
  <Choice label="Police" options={FONTS} value={font} onchange={onfont}>
    {#snippet children(o)}
      <span class="font">
        <span class="aa" style="font-family: {o.family}; font-weight: {o.weight}; font-size: {26 * o.boost}px">Aa</span>
        <span class="name">{o.label}</span>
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
  .mode {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
  }
  .glyph {
    font-family: var(--display);
    font-weight: 700;
    font-size: 20px;
  }
  .name {
    font-size: 13px;
    font-weight: 600;
  }
  .font {
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
  }
  .aa {
    width: 44px;
    flex: none;
    line-height: 1;
  }
</style>
