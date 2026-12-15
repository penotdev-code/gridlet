<script>
  // Orders: list by status, details, status / tracking / note, and the
  // workshop files (zip per order, or every order to produce at once).
  import { onMount } from 'svelte'
  import { sb, must } from './client.js'
  import {
    STATUSES, statusLabel, OFFER_LABEL, FONT_LABEL, MODE_LABEL, euros, wordsOf, letterCounts, orderName,
    generateFiles, storedFiles, storedFileBytes, orderSheet, download, downloadOrderZip, downloadBatchZip,
  } from './files.js'

  const FILTERS = [
    { value: 'courantes', label: 'En cours', statuses: ['a_produire', 'en_production'] },
    { value: 'a_produire', label: 'À produire', statuses: ['a_produire'] },
    { value: 'expediee', label: 'Expédiées', statuses: ['expediee', 'livree'] },
    { value: 'annulee', label: 'Annulées', statuses: ['annulee'] },
    { value: 'toutes', label: 'Toutes', statuses: null },
  ]

  let filter = $state('courantes')
  let orders = $state([])
  let loading = $state(true)
  let error = $state('')
  let selectedId = $state(null)
  let busy = $state('')
  let msg = $state('')

  const selected = $derived(orders.find((o) => o.id === selectedId) ?? null)
  let edit = $state({ status: '', tracking_number: '', admin_note: '' })
  let files = $state(null) // generated files of the selected order
  let stored = $state([])
  let filesError = $state('')

  async function load() {
    loading = true
    try {
      const f = FILTERS.find((x) => x.value === filter)
      let q = sb.from('orders').select('*').order('created_at', { ascending: false }).limit(500)
      if (f.statuses) q = q.in('status', f.statuses)
      orders = must(await q)
      error = ''
    } catch (e) {
      error = e.message
    }
    loading = false
  }
  onMount(load)

  async function open(o) {
    selectedId = o.id
    edit = { status: o.status, tracking_number: o.tracking_number ?? '', admin_note: o.admin_note ?? '' }
    msg = ''
    files = null
    filesError = ''
    stored = []
    try {
      files = await generateFiles(o)
    } catch (e) {
      filesError = String(e.message ?? e)
    }
    stored = await storedFiles(o).catch(() => [])
  }

  async function saveOrder() {
    busy = 'save'
    try {
      const res = must(
        await sb.from('orders')
          .update({ status: edit.status, tracking_number: edit.tracking_number.trim() || null, admin_note: edit.admin_note })
          .eq('id', selected.id).select()
      )
      if (!res.length) throw new Error('Modification refusée par la base : reconnectez-vous.')
      const i = orders.findIndex((o) => o.id === res[0].id)
      orders[i] = res[0]
      msg = 'Enregistré'
    } catch (e) {
      msg = e.message
    }
    busy = ''
  }

  async function run(key, fn) {
    busy = key
    msg = ''
    try {
      await fn()
    } catch (e) {
      msg = String(e.message ?? e)
    }
    busy = ''
  }

  const dirty = $derived(
    selected && (edit.status !== selected.status || edit.tracking_number !== (selected.tracking_number ?? '') || edit.admin_note !== (selected.admin_note ?? ''))
  )
  const toProduce = $derived(orders.filter((o) => o.status === 'a_produire'))
  const day = (d) => new Date(d).toLocaleString('fr-FR', { day: '2-digit', month: '2-digit', hour: '2-digit', minute: '2-digit' })
  const tiles = (o) => o.config?.grid?.cells?.length ?? '–'
  const today = () => new Date().toISOString().slice(0, 10)

  // Small preview of the grid.
  function cellsOf(grid) {
    return grid?.cells ?? []
  }
</script>

<div class="orders" class:with-detail={selected}>
  <section class="panel list">
    <div class="list-head">
      <div class="filters">
        {#each FILTERS as f (f.value)}
          <button class="chip" class:on={filter === f.value} onclick={() => { filter = f.value; selectedId = null; load() }}>{f.label}</button>
        {/each}
      </div>
      <div class="row">
        <button class="ghost" onclick={load} disabled={loading}>Actualiser</button>
        <button class="primary" disabled={!toProduce.length || !!busy}
          onclick={() => run('batch', () => downloadBatchZip(toProduce, `gridlet-a-produire-${today()}.zip`))}>
          {busy === 'batch' ? 'Préparation…' : `Lot du jour (${toProduce.length})`}
        </button>
      </div>
    </div>
    {#if error}<p class="error">{error}</p>{/if}
    {#if loading}
      <p class="muted">Chargement…</p>
    {:else}
      <table class="clickable">
        <thead><tr><th>N°</th><th>Date</th><th>Client</th><th>Mots</th><th>Offre</th><th class="num">Tuiles</th><th class="num">Total</th><th>Statut</th></tr></thead>
        <tbody>
          {#each orders as o (o.id)}
            <tr class:sel={o.id === selectedId} onclick={() => open(o)}>
              <td><strong>#{o.number}</strong></td>
              <td class="nowrap">{day(o.created_at)}</td>
              <td>{o.customer?.name ?? '–'}</td>
              <td class="ellipsis">{wordsOf(o)}</td>
              <td>{o.offer === 'cadre' ? `Cadre ${o.config?.frame ?? ''}` : 'Lettres'}</td>
              <td class="num">{tiles(o)}</td>
              <td class="num">{euros(o.total)}</td>
              <td><span class="badge {o.status}">{statusLabel(o.status)}</span></td>
            </tr>
          {:else}
            <tr><td colspan="8" class="muted">Aucune commande.</td></tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </section>

  {#if selected}
    {@const c = selected.config ?? {}}
    {@const t = c.tile ?? {}}
    <section class="panel detail">
      <div class="detail-head">
        <h2>Commande #{selected.number}</h2>
        <button class="ghost" onclick={() => (selectedId = null)} aria-label="Fermer">✕</button>
      </div>

      {#if c.grid}
        <svg class="grid-preview" viewBox="-0.1 -0.1 {c.grid.cols + 0.2} {c.grid.rows + 0.2}" role="img" aria-label="Aperçu de la grille">
          {#each cellsOf(c.grid) as cell (cell.row + ':' + cell.col)}
            <rect x={cell.col + 0.05} y={cell.row + 0.05} width="0.9" height="0.9" rx="0.08" class="tile" />
            <text x={cell.col + 0.5} y={cell.row + 0.68} text-anchor="middle" font-size="0.55">{cell.ch}</text>
          {/each}
        </svg>
      {/if}

      <dl class="facts">
        <dt>Mots</dt><dd>{wordsOf(selected)}</dd>
        <dt>Offre</dt><dd>{OFFER_LABEL[selected.offer] ?? selected.offer}{c.frame ? ` · cadre ${c.frame}` : ''}{c.background ? ` · fond ${c.background}` : ''}</dd>
        <dt>Style</dt><dd>{MODE_LABEL[t.mode] ?? 'Lettre seule'} · {FONT_LABEL[t.font] ?? 'Moderne'}</dd>
        <dt>Tuiles</dt><dd>{tiles(selected)} × {t.cell_size ?? 20} mm{c.range ? ` (palier ${c.range})` : ''}</dd>
        {#if c.grid}<dt>Lettres</dt><dd class="small">{letterCounts(c.grid)}</dd>{/if}
        <dt>Client</dt>
        <dd>
          {selected.customer?.name ?? '–'}
          {#if selected.customer?.email}<br /><a href="mailto:{selected.customer.email}">{selected.customer.email}</a>{/if}
          {#if selected.customer?.phone}<br />{selected.customer.phone}{/if}
        </dd>
        <dt>Livraison</dt>
        <dd>
          {selected.shipping_method ?? '–'}
          {#each [selected.shipping_address?.relay, selected.shipping_address?.line1, selected.shipping_address?.line2, [selected.shipping_address?.postal_code, selected.shipping_address?.city].filter(Boolean).join(' '), selected.shipping_address?.country].filter(Boolean) as l}<br />{l}{/each}
        </dd>
        <dt>Montant</dt><dd>{euros(selected.total)} <span class="muted small">(lettres {euros(selected.tiles_total)}, cadre {euros(selected.frame_total)}, port {euros(selected.shipping_total)})</span></dd>
        <dt>Paiement</dt><dd class="small">{selected.paid_at ? new Date(selected.paid_at).toLocaleString('fr-FR') : 'non payé'}{selected.payment_ref ? ` · ${selected.payment_ref}` : ''}</dd>
      </dl>

      <h3>Fichiers d'atelier</h3>
      {#if filesError}
        <p class="error">{filesError}</p>
      {:else if !files}
        <p class="muted">Génération…</p>
      {:else}
        <p class="muted small">{files.sheets} plaque(s) · grille assemblée {(files.grid_width / 10).toFixed(1)} × {(files.grid_height / 10).toFixed(1)} cm</p>
        <div class="files">
          {#each files.files as f (f.name)}
            <button class="file" onclick={() => download(`${orderName(selected)}-${f.name}`, f.bytes ? new Uint8Array(f.bytes) : f.text, f.mime)}>{f.name}</button>
          {/each}
          <button class="file" onclick={() => download(`${orderName(selected)}-fiche.txt`, orderSheet(selected, files), 'text/plain')}>fiche-commande.txt</button>
        </div>
      {/if}
      {#if stored.length}
        <p class="muted small">Enregistrés avec la commande :</p>
        <div class="files">
          {#each stored as f (f.name)}
            <button class="file" onclick={() => run('dl', async () => download(f.name, await storedFileBytes(selected, f.name)))}>{f.name}</button>
          {/each}
        </div>
      {/if}
      <button class="primary wide" disabled={!!busy} onclick={() => run('zip', () => downloadOrderZip(selected))}>
        {busy === 'zip' ? 'Préparation…' : 'Tout télécharger (.zip)'}
      </button>

      <h3>Suivi</h3>
      <label>Statut
        <select bind:value={edit.status}>
          {#each STATUSES as s (s.value)}<option value={s.value}>{s.label}</option>{/each}
        </select>
      </label>
      <label>N° de suivi <input bind:value={edit.tracking_number} maxlength="80" /></label>
      <label>Note interne <textarea rows="3" bind:value={edit.admin_note} maxlength="2000"></textarea></label>
      <div class="row end">
        {#if msg}<span class={msg === 'Enregistré' ? 'ok' : 'error'}>{msg}</span>{/if}
        <button class="primary" disabled={!dirty || busy === 'save'} onclick={saveOrder}>Enregistrer</button>
      </div>
    </section>
  {/if}
</div>
