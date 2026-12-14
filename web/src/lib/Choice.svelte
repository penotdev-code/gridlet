<script>
  // A group of option cards (radio semantics): one choice among a few.
  let { label, options, value, onchange, columns = 2, children } = $props()
</script>

<fieldset>
  <legend>{label}</legend>
  <div class="grid" role="radiogroup" aria-label={label} style="--cols: {columns}">
    {#each options as o (o.value)}
      <button
        role="radio"
        aria-checked={value === o.value}
        class:on={value === o.value}
        disabled={o.disabled}
        onclick={() => onchange(o.value)}
      >
        {@render children(o)}
      </button>
    {/each}
  </div>
</fieldset>

<style>
  fieldset {
    border: none;
    margin: 0;
    padding: 0;
    min-width: 0;
  }
  legend {
    padding: 0;
    margin-bottom: 10px;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(var(--cols), minmax(0, 1fr));
    gap: 8px;
  }
  button {
    min-height: 52px;
    padding: 10px;
    border-radius: 12px;
    border: 2px solid var(--line);
    background: var(--surface);
    color: var(--ink);
    transition: border-color 0.15s, background 0.15s, transform 0.12s;
  }
  button:hover {
    transform: translateY(-1px);
    border-color: var(--line-strong);
  }
  button:disabled {
    opacity: 0.45;
    cursor: not-allowed;
    transform: none;
  }
  button.on {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
</style>
