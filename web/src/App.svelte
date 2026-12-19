<script>
  // Gridlet configurator: words → style → engraving, with a live wooden
  // preview. The grid search runs in the Rust/WASM engine (Web Worker) and
  // re-runs automatically whenever the words change.
  import { fade, fly } from 'svelte/transition'
  import { generateGrid } from './engine/index.js'
  import { annotate, SORTERS } from './lib/metrics.js'
  import { MODES, FONTS, MATERIAL, SIZES, sizeRange, ASSEMBLY_GAP_MM, OFFERS, FRAMES, BACKGROUNDS, fitFrame, suggestFrame, SHIPPING, quote, euros } from './lib/config.js'
  import WordsStep from './lib/WordsStep.svelte'
  import StyleStep from './lib/StyleStep.svelte'
  import FormatStep from './lib/FormatStep.svelte'
  import TilePreview from './lib/TilePreview.svelte'
  import Thumbs from './lib/Thumbs.svelte'
  import { SELLER, DELAYS } from './lib/legal.js'
  import { startCheckout, checkoutReturn } from './lib/checkout.js'

  let nextId = 0
  const makeWord = (text, orientation = 'both') => ({ id: nextId++, text, orientation })

  // --- Customer choices ---------------------------------------------------
  let words = $state([makeWord('Marie'), makeWord('Thomas'), makeWord('Léa'), makeWord('Hugo'), makeWord('Emma'), makeWord('Noé')])
  let step = $state(0)
  // Step-by-step wizard (default), or the three blocks on one page with
  // ?une-page in the address (variant kept for comparison).
  const onePage = new URLSearchParams(location.search).has('une-page')
  let controlsEl = $state()
  function goTo(i) {
    if (!onePage) return (step = i)
    controlsEl?.querySelector(`#bloc-${i}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' })
  }
  let mode = $state('simple')
  let fontKey = $state('moderne')
  let letterPct = $state(56)
  let tileMm = $state(20)
  // Frame offer: tile size chosen by the customer (default: middle of the M
  // range, capped by the frame), null = as big as the frame allows.
  let frameTile = $state(SIZES.find((s) => s.value === 'M').mm)
  let bg = $state((BACKGROUNDS.find((b) => b.value === 'ivoire') ?? BACKGROUNDS[0]).value)
  // Space between glued tiles (mm): fixed for loose letters, chosen for frames.
  let frameGap = $state(ASSEMBLY_GAP_MM)
  let offer = $state('lettres')
  // Frame picked by the customer; null = the suggested one for the layout.
  let frameKey = $state(null)
  let shipping = $state((SHIPPING.find((s) => s.value === 'relais') ?? SHIPPING[0]).value)

  const font = $derived(FONTS.find((f) => f.value === fontKey))

  // --- Grid search ----------------------------------------------------------
  let grids = $state([])
  let index = $state(0)
  let busy = $state(false)
  let error = $state('')
  let request = 0

  const grid = $derived(grids.length ? grids[index % grids.length] : null)

  $effect(() => {
    const input = {
      words: words.map((w) => ({ text: w.text, direction: w.orientation })),
      gap: 1,
    }
    const id = ++request
    if (input.words.length === 0) {
      grids = []
      return
    }
    busy = true
    const t = setTimeout(async () => {
      try {
        const out = await generateGrid(input)
        if (id !== request) return
        grids = annotate(out.grids).sort(SORTERS.esthetique).slice(0, 24)
        index = 0
        error = ''
      } catch (e) {
        if (id === request) error = 'Le calcul a échoué : ' + e.message
      } finally {
        if (id === request) busy = false
      }
    }, 120)
    return () => clearTimeout(t)
  })

  function addWords(list) {
    const have = new Set(words.map((w) => w.text.toLowerCase()))
    const fresh = []
    for (const t of list) {
      const k = t.toLowerCase()
      if (!have.has(k)) {
        have.add(k)
        fresh.push(makeWord(t))
      }
    }
    if (fresh.length) words = [...words, ...fresh]
  }
  const removeWord = (id) => (words = words.filter((w) => w.id !== id))
  const ORDER = ['both', 'horizontal', 'vertical']
  const cycleWord = (id) =>
    (words = words.map((w) =>
      w.id === id ? { ...w, orientation: ORDER[(ORDER.indexOf(w.orientation) + 1) % 3] } : w
    ))

  // --- Derived display --------------------------------------------------------
  const STEPS = ['Mots', 'Personnalisation']
  const cm = (mm) => (mm / 10).toLocaleString('fr-FR', { minimumFractionDigits: 1, maximumFractionDigits: 1 })
  const dims = $derived.by(() => {
    if (!grid) return null
    const p = cellMm + gapMm
    return { w: grid.cols * p - gapMm, h: grid.rows * p - gapMm }
  })
  // Frame offer: which sizes fit this layout, and the tile size in each.
  const fits = $derived(
    Object.fromEntries(FRAMES.map((f) => [f.value, grid ? fitFrame(f, grid.cols, grid.rows, frameGap) : null]))
  )
  const suggested = $derived(grid ? suggestFrame(grid.cols, grid.rows, frameGap) : null)
  const frame = $derived(frameKey && fits[frameKey] ? frameKey : suggested)
  const frameFit = $derived(offer === 'cadre' && frame ? fits[frame] : null)
  const cellMm = $derived(frameFit ? Math.min(frameTile ?? frameFit.cell, frameFit.cell) : tileMm)
  const price = $derived(
    grid
      ? quote({
          tiles: grid.cells.length,
          tileMm: cellMm,
          frame: frameFit ? FRAMES.find((f) => f.value === frame) : null,
          shipping,
        })
      : null
  )
  const gapMm = $derived(offer === 'cadre' ? frameGap : ASSEMBLY_GAP_MM)
  const bgColor = $derived(BACKGROUNDS.find((b) => b.value === bg).color)
  const noFrame = $derived(offer === 'cadre' && !!grid && !frame)
  const placed = $derived(grid?.words ?? 0)
  const incomplete = $derived(!!grid && placed < words.length)

  let toast = $state('')
  // The customer must accept the CGV (and see that the item is made to order)
  // before the payment button does anything.
  let accepted = $state(false)
  const infos = (hash) => `${import.meta.env.BASE_URL}infos/#${hash}`
  // Back from the Stripe page: thank the customer, or say nothing was charged.
  let returned = $state(checkoutReturn())
  let paying = $state(false)
  function flash(msg, ms = 4000) {
    toast = msg
    setTimeout(() => (toast = ''), ms)
  }
  async function order() {
    if (!accepted) {
      flash('Cochez l’acceptation des conditions générales de vente pour commander.', 3500)
      document.getElementById('cgv-ok')?.focus()
      return
    }
    if (!grid) return flash('Ajoutez des mots qui se croisent pour obtenir une grille.')
    if (noFrame) return flash('Cette grille ne tient dans aucun cadre : choisissez les lettres seules ou retirez un mot.')
    if (paying) return
    paying = true
    try {
      await startCheckout({
        offer,
        words: words.map((w) => ({ text: w.text, direction: w.orientation })),
        grid: { rows: grid.rows, cols: grid.cols, crossings: grid.crossings, letters: grid.letters, words: grid.words, islands: grid.islands, cells: grid.cells },
        tile: { cell_size: cellMm, letter_ratio: letterPct / 100, font: fontKey, mode, assembly_gap: gapMm },
        board: frameFit ? [frameFit.w, frameFit.h] : null,
        frame: frameFit ? frame : null,
        background: offer === 'cadre' ? bg : null,
        shipping,
      })
      // The page is leaving for Stripe: keep the button busy.
    } catch (e) {
      paying = false
      flash(e.message, 6000)
    }
  }
</script>

<div class="app">
  <header>
    <div class="brand">
      <svg width="30" height="30" viewBox="0 0 30 30" aria-hidden="true">
        <rect x="1" y="1" width="12" height="12" rx="3" fill="#1F5E4B" />
        <rect x="17" y="1" width="12" height="12" rx="3" fill="none" stroke="#1F5E4B" stroke-width="2" />
        <rect x="1" y="17" width="12" height="12" rx="3" fill="none" stroke="#1F5E4B" stroke-width="2" />
        <rect x="17" y="17" width="12" height="12" rx="3" fill="#C9A06A" />
      </svg>
      <span>Gridlet</span>
    </div>
    <nav aria-label="Étapes">
      {#each STEPS as label, i}
        <button class="step" class:on={!onePage && step === i} class:done={!onePage && step > i} aria-current={!onePage && step === i ? 'step' : undefined} onclick={() => goTo(i)}>
          <span class="dot">{!onePage && step > i ? '✓' : i + 1}</span>{label}
        </button>
      {/each}
    </nav>
    <button class="cta" onclick={order}>Commander ma grille</button>
  </header>

  <main>
    <section class="controls" class:one={onePage} class:scroll={!onePage} aria-label="Personnalisation" bind:this={controlsEl}>
      {#if onePage}
        <div id="bloc-0" class="bloc"><WordsStep {words} onadd={addWords} onremove={removeWord} oncycle={cycleWord} /></div>
        <div id="bloc-1" class="bloc"><StyleStep {mode} font={fontKey} onmode={(v) => (mode = v)} onfont={(v) => (fontKey = v)} /></div>
        <div id="bloc-2" class="bloc"><FormatStep
              {offer}
              {tileMm}
              {frame}
              {fits}
              {suggested}
              {frameTile}
              maxTile={frameFit?.cell}
              {bg}
              {letterPct}
              onoffer={(v) => (offer = v)}
              ontile={(v) => (tileMm = v)}
              onframe={(v) => (frameKey = v)}
              onframetile={(v) => (frameTile = v)}
              onbg={(v) => (bg = v)}
              {frameGap}
              ongap={(v) => (frameGap = v)}
              onletter={(v) => (letterPct = v)}
            /></div>
      {:else}
      {#key step}
        <div class="pane" in:fly={{ x: 24, duration: 250 }}>
          {#if step === 0}
            <WordsStep {words} onadd={addWords} onremove={removeWord} oncycle={cycleWord} />
          {:else}
            <div class="stack">
              <StyleStep {mode} font={fontKey} onmode={(v) => (mode = v)} onfont={(v) => (fontKey = v)} />
            <FormatStep
              {offer}
              {tileMm}
              {frame}
              {fits}
              {suggested}
              {frameTile}
              maxTile={frameFit?.cell}
              {bg}
              {letterPct}
              onoffer={(v) => (offer = v)}
              ontile={(v) => (tileMm = v)}
              onframe={(v) => (frameKey = v)}
              onframetile={(v) => (frameTile = v)}
              onbg={(v) => (bg = v)}
              {frameGap}
              ongap={(v) => (frameGap = v)}
              onletter={(v) => (letterPct = v)}
            />
            </div>
          {/if}
        </div>
      {/key}
      <div class="nav">
        <button class="ghost" onclick={() => (step = Math.max(0, step - 1))} disabled={step === 0}>← Retour</button>
        {#if step < STEPS.length - 1}
          <button class="next" onclick={() => (step += 1)}>Étape suivante →</button>
        {:else}
          <button class="next" onclick={order}>Valider ma grille</button>
        {/if}
      </div>
      {/if}
    </section>

    <section class="preview" aria-label="Aperçu">
      <div class="panel">
        <div class="bar">
          <div class="pills">
            {#if frameFit}<span class="pill wood">Cadre {frameFit.w / 10} × {frameFit.h / 10} cm</span>
            {:else if dims}<span class="pill wood">{cm(dims.w)} × {cm(dims.h)} cm</span>{/if}
            <span class="pill">{grid ? `${placed}/${words.length} mots placés` : `${words.length} mot${words.length > 1 ? 's' : ''}`}</span>
            {#if grid?.islands > 1}<span class="pill" title="Certains mots n'ont aucune lettre en commun : ils forment des blocs posés côte à côte.">En {grid.islands} blocs</span>{/if}
            {#if busy}<span class="pill busy" transition:fade={{ duration: 120 }}>Calcul…</span>{/if}
          </div>
          <button class="shuffle" onclick={() => (index = (index + 1) % Math.max(1, grids.length))} disabled={grids.length < 2}>
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M16 3h5v5" /><path d="M4 20 21 3" /><path d="M21 16v5h-5" /><path d="M15 15l6 6" /><path d="M4 4l5 5" /></svg>
            Une autre disposition
          </button>
        </div>
        <TilePreview {grid} {mode} {font} {letterPct} {cellMm} board={frameFit} {bgColor} {gapMm}>
          <p class="empty">
            {#if error}{error}
            {:else if words.length === 0}Ajoutez vos premiers mots pour voir la grille apparaître.
            {:else if !busy}Ces mots ne partagent aucune lettre : ajoutez un mot qui fait le pont.
            {/if}
          </p>
        </TilePreview>
        {#if noFrame}
          <p class="warn" transition:fade>
            Cette grille est trop grande pour nos cadres : retirez un mot, essayez une autre disposition
            ou choisissez les lettres seules.
          </p>
        {/if}
        {#if incomplete}
          <p class="warn" transition:fade>
            {words.length - placed} mot{words.length - placed > 1 ? 's' : ''} ne trouve{words.length - placed > 1 ? 'nt' : ''} pas de place.
            Autorisez les deux sens ou ajoutez un mot qui partage des lettres.
          </p>
        {/if}
      </div>
      {#if grids.length > 1}
        <div>
          <h2 class="sub">Autres dispositions ({grids.length})</h2>
          <Thumbs {grids} index={index % grids.length} onpick={(i) => (index = i)} />
        </div>
      {/if}
    </section>

    <aside class="summary" aria-label="Récapitulatif">
      <h2>Votre grille</h2>
      <dl>
        <dt>Offre</dt><dd>{OFFERS.find((o) => o.value === offer).label}</dd>
        {#if offer === 'cadre'}
          <dt>Cadre</dt><dd>{frameFit ? `${frameFit.w / 10} × ${frameFit.h / 10} cm` : '—'}</dd>
        {/if}
        <dt>Grille</dt><dd>{dims ? `${cm(dims.w)} × ${cm(dims.h)} cm` : '—'}</dd>
        {#if offer === 'cadre'}<dt>Fond</dt><dd>{BACKGROUNDS.find((b) => b.value === bg).label}</dd>{/if}
        {#if offer === 'cadre'}<dt>Espacement</dt><dd>{String(frameGap).replace('.', ',')} mm</dd>{/if}
        <dt>Tuiles</dt><dd>{String(cellMm).replace('.', ',')} mm · gamme {sizeRange(cellMm).value}</dd>
        <dt>Matière</dt><dd>{MATERIAL}</dd>
        <dt>Mode</dt><dd>{MODES.find((m) => m.value === mode).label}</dd>
        <dt>Police</dt><dd>{font.label}</dd>
        <dt>Pièces</dt><dd>{grid ? `${grid.cells.length} lettres découpées` : '—'}</dd>
      </dl>
      <div class="ship" role="radiogroup" aria-label="Livraison">
        {#each SHIPPING as s (s.value)}
          <button role="radio" aria-checked={shipping === s.value} class:on={shipping === s.value}
            onclick={() => (shipping = s.value)}>
            <strong>{s.label}</strong><small>{s.hint}</small>
          </button>
        {/each}
      </div>
      {#if price}
        <dl class="bill">
          <dt>{grid.cells.length} tuiles × {euros(price.unit)}</dt><dd>{euros(price.tiles)}</dd>
          {#if price.frame}<dt>Cadre {frame.replace('x', ' × ')} cm</dt><dd>{euros(price.frame)}</dd>{/if}
          <dt>Livraison</dt><dd>{euros(price.shipping)}</dd>
        </dl>
      {/if}
      <div class="price"><span>Total TTC</span><strong>{price ? euros(price.total) : '—'}</strong></div>
      <p class="note">
        {offer === 'cadre'
          ? 'Chaque lettre est découpée, gravée et collée dans notre atelier, puis le cadre vous est expédié.'
          : 'Chaque lettre est découpée et gravée dans notre atelier, puis expédiée avec le gabarit de collage.'}
        Délai de fabrication : {DELAYS.making}, puis expédition.
      </p>
      <label class="accept">
        <input id="cgv-ok" type="checkbox" bind:checked={accepted} />
        <span>
          J'ai vérifié l'orthographe et l'aperçu, et j'accepte les
          <a href={infos('cgv')} target="_blank" rel="noopener">conditions générales de vente</a>.
          Produit fabriqué selon mes choix : je renonce au droit de rétractation
          (article L. 221-28, 3° du Code de la consommation).
        </span>
      </label>
      <button class="buy" onclick={order} disabled={paying} aria-busy={paying}>
        {paying ? 'Ouverture du paiement sécurisé…' : 'Commander avec obligation de paiement'}
      </button>
      <p class="secure">Paiement sécurisé par carte via Stripe.</p>
    </aside>
  </main>

  <footer>
    <span>© {new Date().getFullYear()} {SELLER.brand}</span>
    <nav aria-label="Informations légales">
      <a href={infos('mentions')}>Mentions légales</a>
      <a href={infos('cgv')}>CGV</a>
      <a href={infos('confidentialite')}>Confidentialité</a>
      <a href={`mailto:${SELLER.email}`}>Contact</a>
    </nav>
  </footer>

  {#if returned}
    <div class="backdrop" transition:fade={{ duration: 150 }}>
      <div class="thanks" role="dialog" aria-modal="true" aria-labelledby="thanks-title">
        {#if returned === 'merci'}
          <h2 id="thanks-title">Merci pour votre commande !</h2>
          <p>
            Votre paiement est confirmé. Vous allez recevoir un e-mail récapitulatif.
            Nous fabriquons votre grille sous {DELAYS.making}, puis nous l'expédions
            ({DELAYS.delivery}).
          </p>
        {:else}
          <h2 id="thanks-title">Paiement annulé</h2>
          <p>Rien n'a été débité. Votre grille est toujours là : vous pouvez la modifier ou réessayer.</p>
        {/if}
        <button class="next" onclick={() => (returned = null)}>
          {returned === 'merci' ? 'Créer une autre grille' : 'Revenir à ma grille'}
        </button>
      </div>
    </div>
  {/if}

  {#if toast}
    <div class="toast" role="status" transition:fly={{ y: 20, duration: 200 }}>{toast}</div>
  {/if}
</div>

<style>
  .app {
    min-height: 100vh;
    display: flex;
    flex-direction: column;
  }
  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 14px 32px;
    background: var(--surface);
    border-bottom: 1px solid var(--line);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    font-family: var(--display);
    font-weight: 700;
    font-size: 22px;
    letter-spacing: -0.02em;
  }
  nav {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .step {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 40px;
    padding: 6px 14px 6px 8px;
    border-radius: 999px;
    border: 1px solid var(--line);
    background: var(--surface);
    color: var(--ink);
    font-size: 14px;
    font-weight: 600;
    transition: background 0.2s, color 0.2s, border-color 0.2s;
  }
  .step .dot {
    width: 24px;
    height: 24px;
    border-radius: 50%;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 12px;
    background: var(--bg);
    color: #3f4741;
    transition: background 0.2s, color 0.2s;
  }
  .step.done .dot {
    background: var(--accent);
    color: #fff;
  }
  .step.on {
    background: var(--ink);
    border-color: var(--ink);
    color: #fff;
  }
  .step.on .dot {
    background: var(--gold);
    color: var(--ink);
  }
  .cta {
    padding: 11px 20px;
    border: none;
    border-radius: 10px;
    background: var(--ink);
    color: #fff;
    font-weight: 600;
    font-size: 15px;
  }

  main {
    flex: 1;
    display: flex;
    flex-wrap: wrap;
    gap: 24px;
    padding: 24px 32px 32px;
    align-items: flex-start;
  }
  .controls {
    flex: 1 1 340px;
    max-width: 400px;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .controls.one {
    position: sticky;
    top: 16px;
    max-height: calc(100vh - 110px);
    overflow-y: auto;
    padding-right: 6px;
    scroll-behavior: smooth;
    scrollbar-width: thin;
  }
  .bloc {
    scroll-margin-top: 4px;
  }
  /* Sur ordinateur, la colonne garde la hauteur de l'écran, seul son
     contenu défile, les boutons Retour / Suivant restent visibles. */
  .controls.scroll {
    position: sticky;
    top: 16px;
    max-height: calc(100vh - 110px);
  }
  .controls.scroll .pane {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding-right: 6px;
    scrollbar-width: thin;
  }
  .stack {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .nav {
    display: flex;
    gap: 8px;
  }
  .nav button {
    min-height: 48px;
    border-radius: 12px;
    font-weight: 600;
  }
  .ghost {
    flex: 1;
    border: 1px solid var(--line-strong);
    background: var(--surface);
    color: var(--ink);
  }
  .ghost:disabled {
    opacity: 0.45;
    cursor: default;
  }
  .next {
    flex: 2;
    border: none;
    background: var(--accent);
    color: #fff;
    transition: background 0.15s;
  }
  .next:hover {
    background: var(--accent-dark);
  }

  .preview {
    position: sticky;
    top: 16px;
    flex: 999 1 520px;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .panel {
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: 20px;
    min-height: 560px;
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .bar {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    align-items: center;
    gap: 12px;
    padding: 14px 20px;
    border-bottom: 1px solid var(--bg);
  }
  .pills {
    display: flex;
    flex-wrap: wrap;
    gap: 8px;
  }
  .pill {
    padding: 6px 12px;
    border-radius: 999px;
    background: var(--bg);
    color: #3f4741;
    font-size: 13px;
    font-weight: 600;
  }
  .pill.wood {
    background: #f3ebdd;
    color: #6b4a22;
  }
  .pill.busy {
    background: var(--accent-soft);
    color: var(--accent);
  }
  .shuffle {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 40px;
    padding: 0 16px;
    border-radius: 999px;
    border: 1px solid var(--accent);
    background: var(--surface);
    color: var(--accent);
    font-weight: 600;
    transition: background 0.15s;
  }
  .shuffle:hover:not(:disabled) {
    background: var(--accent-soft);
  }
  .shuffle:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .shuffle:active:not(:disabled) svg {
    transform: rotate(180deg);
  }
  .shuffle svg {
    transition: transform 0.3s;
  }
  .empty {
    margin: 0;
    max-width: 340px;
    text-align: center;
    color: var(--muted);
    font-size: 16px;
    line-height: 1.5;
  }
  .warn {
    margin: 0;
    padding: 12px 20px;
    font-size: 14px;
    color: #7a5520;
    background: #fbf1de;
    border-top: 1px solid #f0dcae;
  }
  .sub {
    margin: 0 0 10px;
    font-size: 13px;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--muted);
  }

  .summary {
    position: sticky;
    top: 16px;
    flex: 1 1 260px;
    max-width: 320px;
    min-width: 0;
    background: var(--ink);
    color: #f4f5f2;
    border-radius: 20px;
    padding: 24px;
    display: flex;
    flex-direction: column;
    gap: 14px;
    max-height: calc(100vh - 32px);
    overflow-y: auto;
  }
  .summary h2 {
    margin: 0;
    font-family: var(--display);
    font-size: 22px;
  }
  dl {
    margin: 0;
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 10px 14px;
    font-size: 14px;
  }
  dt {
    color: #a9b2ab;
  }
  dd {
    margin: 0;
    text-align: right;
    font-weight: 600;
  }
  .price {
    border-top: 1px solid #3a433d;
    padding-top: 14px;
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    color: #a9b2ab;
  }
  .price strong {
    font-family: var(--display);
    font-size: 28px;
    color: #f4f5f2;
  }
  .ship {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .ship button {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 8px 10px;
    border-radius: 10px;
    border: 1px solid #3a433d;
    background: transparent;
    color: #f4f5f2;
    text-align: left;
    cursor: pointer;
    font: inherit;
    font-size: 13px;
  }
  .ship button small {
    color: #a9b2ab;
    font-size: 11px;
  }
  .ship button.on {
    border-color: var(--gold);
    box-shadow: inset 0 0 0 1px var(--gold);
  }
  .bill {
    font-size: 13px;
  }
  .bill dd {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .note {
    margin: 0;
    font-size: 13px;
    line-height: 1.5;
    color: #a9b2ab;
  }
  .accept {
    display: flex;
    gap: 8px;
    align-items: flex-start;
    font-size: 0.8rem;
    line-height: 1.4;
  }
  .accept input {
    margin-top: 3px;
    accent-color: var(--gold);
  }
  .accept a {
    color: inherit;
  }
  footer {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: 8px 24px;
    padding: 16px 32px 24px;
    font-size: 0.82rem;
    opacity: 0.75;
  }
  footer nav {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
  }
  footer a {
    color: inherit;
  }
  .buy {
    margin-top: auto;
    padding: 14px;
    border: none;
    border-radius: 12px;
    background: var(--gold);
    color: var(--ink);
    font-weight: 700;
  }

  .buy:disabled {
    opacity: 0.7;
    cursor: progress;
  }
  .secure {
    margin: 6px 0 0;
    text-align: center;
    font-size: 12px;
    color: #a9b2ab;
  }
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: 20px;
    background: rgba(20, 28, 24, 0.45);
  }
  .thanks {
    max-width: 420px;
    padding: 28px;
    border-radius: 20px;
    background: #fffdf8;
    color: var(--ink);
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.25);
  }
  .thanks h2 {
    margin: 0 0 10px;
  }
  .thanks p {
    margin: 0 0 20px;
    line-height: 1.5;
  }
  .thanks .next {
    width: 100%;
    padding: 12px 16px;
    border-radius: 12px;
    font-weight: 600;
  }
  .toast {
    position: fixed;
    left: 50%;
    bottom: 24px;
    transform: translateX(-50%);
    max-width: calc(100% - 32px);
    padding: 14px 20px;
    border-radius: 12px;
    background: var(--ink);
    color: #fff;
    font-size: 14px;
    box-shadow: 0 10px 30px rgba(0, 0, 0, 0.2);
  }

  @media (max-width: 1100px) {
    .summary {
      max-width: none;
    }
  }
  @media (max-width: 760px) {
    header {
      padding: 12px 16px;
    }
    main {
      padding: 16px;
      gap: 16px;
    }
    .controls {
      max-width: none;
    }
    .preview,
    .summary {
      position: static;
    }
    /* On a phone, the preview comes first, then the three blocks under it. */
    main:has(.controls.one) .preview {
      order: -1;
    }
    .controls.scroll {
      position: static;
      max-height: none;
    }
    .controls.one {
      position: static;
      max-height: none;
      overflow: visible;
      padding-right: 0;
    }
    .panel {
      min-height: 420px;
    }
  }
</style>
