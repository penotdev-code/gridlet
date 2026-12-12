<script>
  // Step 1: the customer's words, as chips. Each chip can force its direction
  // (both → horizontal → vertical) and be removed. Typing Enter or a comma adds
  // the word; pasting a list adds every word in it.
  import { scale, fly } from 'svelte/transition'
  import { flip } from 'svelte/animate'

  let { words, onadd, onremove, oncycle } = $props()

  let draft = $state('')

  const ORIENT = {
    both: { icon: '✛', label: 'Les deux sens' },
    horizontal: { icon: '→', label: 'Horizontal uniquement' },
    vertical: { icon: '↓', label: 'Vertical uniquement' },
  }

  const parseList = (text) =>
    text
      .split(/[\n,;]+/)
      .map((t) => t.replace(/^["'«»\s]+|["'«»\s]+$/g, ''))
      .filter(Boolean)

  function commit() {
    const list = parseList(draft)
    if (list.length) onadd(list)
    draft = ''
  }

  function onKeydown(e) {
    if (e.key === 'Enter' || e.key === ',') {
      e.preventDefault()
      commit()
    } else if (e.key === 'Backspace' && draft === '' && words.length) {
      onremove(words[words.length - 1].id)
    }
  }

  function onPaste(e) {
    const list = parseList(e.clipboardData?.getData('text') ?? '')
    if (list.length > 1) {
      e.preventDefault()
      onadd(list)
      draft = ''
    }
  }
</script>

<div class="card">
  <div>
    <h2>Vos mots</h2>
    <p class="lead">
      Écrivez les mots qui comptent pour vous : ils se croisent tout seuls. Touchez la flèche d'un mot
      pour imposer son sens.
    </p>
  </div>

  {#if words.length}
    <ul class="chips" aria-label="Mots de la grille">
      {#each words as w (w.id)}
        <li class="chip" in:scale={{ duration: 220, start: 0.6 }} out:scale={{ duration: 150, start: 0.6 }} animate:flip={{ duration: 220 }}>
          <span class="text">{w.text}</span>
          <button
            class="icon dir"
            title={ORIENT[w.orientation].label}
            aria-label={`Sens de ${w.text} : ${ORIENT[w.orientation].label}`}
            onclick={() => oncycle(w.id)}
          >
            {#key w.orientation}<span in:fly={{ y: -6, duration: 180 }}>{ORIENT[w.orientation].icon}</span>{/key}
          </button>
          <button class="icon x" aria-label={`Retirer ${w.text}`} onclick={() => onremove(w.id)}>×</button>
        </li>
      {/each}
    </ul>
  {/if}

  <div class="add">
    <label class="sr-only" for="nouveau-mot">Ajouter un mot</label>
    <input
      id="nouveau-mot"
      type="text"
      bind:value={draft}
      onkeydown={onKeydown}
      onpaste={onPaste}
      onblur={() => draft.trim() && commit()}
      placeholder={words.length ? 'Un autre mot…' : 'Votre premier mot…'}
      maxlength="24"
      autocomplete="off"
      enterkeyhint="done"
    />
    <button class="primary" onclick={commit} disabled={!draft.trim()}>Ajouter</button>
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
    gap: 16px;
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
  .chips {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    padding: 4px 4px 4px 12px;
    border-radius: 999px;
    background: var(--accent-soft);
    color: var(--accent-dark);
    font-weight: 600;
    font-size: 15px;
  }
  .icon {
    width: 32px;
    height: 32px;
    border: none;
    border-radius: 50%;
    background: transparent;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    transition: background 0.15s;
  }
  .icon:hover {
    background: rgba(31, 94, 75, 0.12);
  }
  .dir {
    color: var(--accent);
    font-size: 15px;
  }
  .x {
    color: var(--muted);
    font-size: 19px;
  }
  .add {
    display: flex;
    gap: 8px;
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 12px 14px;
    border: 1px solid var(--line-strong);
    border-radius: 10px;
    font-size: 15px;
    background: #fafbf9;
    color: var(--ink);
  }
  input:focus {
    outline: none;
    border-color: var(--accent);
    box-shadow: 0 0 0 3px rgba(31, 94, 75, 0.15);
  }
  .primary {
    padding: 0 16px;
    min-height: 44px;
    border: none;
    border-radius: 10px;
    background: var(--accent);
    color: #fff;
    font-weight: 600;
    transition: opacity 0.15s;
  }
  .primary:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .sr-only {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
  }
</style>
