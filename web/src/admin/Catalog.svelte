<script>
  // Prices and availability shown on the site. Each section is saved on its
  // own; the site reads the new values on its next page load.
  import { onMount } from 'svelte'
  import { sb, must } from './client.js'

  const TABLES = {
    tile_ranges: { key: 'code', fields: ['label', 'price'] },
    frames: { key: 'code', fields: ['price', 'parcel', 'available', 'width_mm', 'height_mm', 'sort'] },
    backgrounds: { key: 'code', fields: ['label', 'color', 'available', 'sort'] },
    shipping_methods: { key: 'code', fields: ['label', 'hint', 'price_lettres', 'price_petit', 'price_grand', 'available'] },
  }

  let data = $state({ tile_ranges: [], frames: [], backgrounds: [], shipping_methods: [] })
  let saved = $state({})
  let status = $state({})
  let loading = $state(true)
  let loadError = $state('')

  const snap = (rows) => JSON.stringify(rows)

  async function load() {
    loading = true
    try {
      for (const t of Object.keys(TABLES)) {
        const rows = must(await sb.from(t).select('*').order('sort'))
        data[t] = rows.map((r) => ({ ...r, _new: false }))
        saved[t] = snap(data[t])
      }
      loadError = ''
    } catch (e) {
      loadError = e.message
    }
    loading = false
  }
  onMount(load)

  const dirty = (t) => snap(data[t]) !== saved[t]

  function validate(t, r) {
    const price = (v) => Number.isFinite(Number(v)) && Number(v) >= 0
    if (t === 'tile_ranges' && !price(r.price)) return `Prix invalide (${r.code})`
    if (t === 'frames') {
      if (!/^[0-9]{2,3}x[0-9]{2,3}$/.test(r.code)) return `Format invalide : « ${r.code} » (ex. 30x40)`
      if (!price(r.price)) return `Prix invalide (${r.code})`
    }
    if (t === 'backgrounds') {
      if (!/^[a-z0-9-]{1,30}$/.test(r.code)) return `Identifiant invalide : « ${r.code} » (minuscules, chiffres, tirets)`
      if (!r.label?.trim()) return 'Nom manquant'
    }
    if (t === 'shipping_methods' && ![r.price_lettres, r.price_petit, r.price_grand].every(price)) return `Prix invalide (${r.code})`
    return null
  }

  async function save(t) {
    const { key, fields } = TABLES[t]
    const before = new Map(JSON.parse(saved[t]).map((r) => [r[key], JSON.stringify(r)]))
    const changed = data[t].filter((r) => r._new || before.get(r[key]) !== JSON.stringify(r))
    for (const r of changed) {
      const err = validate(t, r)
      if (err) return (status[t] = { error: err })
    }
    if ((t === 'backgrounds' || t === 'shipping_methods') && !data[t].some((r) => r.available))
      return (status[t] = { error: 'Gardez au moins une option disponible.' })
    status[t] = { busy: true }
    try {
      for (const r of changed) {
        const row = Object.fromEntries(fields.filter((f) => f in r).map((f) => [f, r[f]]))
        if (r._new) {
          must(await sb.from(t).insert({ [key]: r[key], ...row }).select())
        } else {
          const res = must(await sb.from(t).update(row).eq(key, r[key]).select())
          // No row back = the database refused (session no longer admin).
          if (!res.length) throw new Error('Modification refusée par la base : reconnectez-vous.')
        }
      }
      await load()
      status[t] = { ok: `Enregistré (${changed.length} ligne${changed.length > 1 ? 's' : ''})` }
    } catch (e) {
      status[t] = { error: e.message }
    }
  }

  async function remove(t, r) {
    if (r._new) return (data[t] = data[t].filter((x) => x !== r))
    if (!confirm(`Supprimer « ${r.label ?? r.code} » ? Préférez « disponible » décoché pour le masquer.`)) return
    try {
      must(await sb.from(t).delete().eq('code', r.code))
      await load()
    } catch (e) {
      status[t] = { error: e.message }
    }
  }

  function addFrame() {
    const sort = Math.max(0, ...data.frames.map((f) => f.sort)) + 1
    data.frames.push({ code: '', width_mm: 300, height_mm: 400, price: 0, parcel: 'grand', available: false, sort, _new: true })
  }
  function addBackground() {
    const sort = Math.max(0, ...data.backgrounds.map((b) => b.sort)) + 1
    data.backgrounds.push({ code: '', label: '', color: '#ffffff', available: false, sort, _new: true })
  }
  // "40x50" → 400 × 500 mm
  function frameCode(r, v) {
    r.code = v.trim().toLowerCase().replace(/\s|cm/g, '').replace('×', 'x')
    const m = r.code.match(/^(\d+)x(\d+)$/)
    if (m) [r.width_mm, r.height_mm] = [Number(m[1]) * 10, Number(m[2]) * 10]
  }
</script>

{#snippet saveBar(t)}
  <div class="savebar">
    {#if status[t]?.error}<span class="error">{status[t].error}</span>{/if}
    {#if status[t]?.ok && !dirty(t)}<span class="ok">{status[t].ok}</span>{/if}
    <button class="ghost" disabled={!dirty(t)} onclick={load}>Annuler</button>
    <button class="primary" disabled={!dirty(t) || status[t]?.busy} onclick={() => save(t)}>Enregistrer</button>
  </div>
{/snippet}

{#if loading}
  <p class="muted center">Chargement…</p>
{:else if loadError}
  <div class="panel"><p class="error">{loadError}</p></div>
{:else}
  <div class="stack">
    <section class="panel">
      <h2>Prix des lettres</h2>
      <p class="muted">Prix TTC par tuile découpée, selon le palier de taille choisi par le client.</p>
      <table>
        <thead><tr><th>Palier</th><th>Nom</th><th>Tailles</th><th class="num">Prix / tuile</th></tr></thead>
        <tbody>
          {#each data.tile_ranges as r (r.code)}
            <tr>
              <td><strong>{r.code}</strong></td>
              <td><input bind:value={r.label} maxlength="40" /></td>
              <td class="muted">{r.min_mm} à {r.max_mm} mm</td>
              <td class="num"><input class="money" type="number" min="0" step="0.01" bind:value={r.price} /> €</td>
            </tr>
          {/each}
        </tbody>
      </table>
      {@render saveBar('tile_ranges')}
    </section>

    <section class="panel">
      <h2>Cadres</h2>
      <p class="muted">Un cadre décoché n'est plus proposé sur le site. Le colis détermine le tarif d'envoi.</p>
      <table>
        <thead><tr><th>Format (cm)</th><th>Fond (mm)</th><th class="num">Prix</th><th>Colis</th><th>Disponible</th><th></th></tr></thead>
        <tbody>
          {#each data.frames as r, i (r._new ? 'new' + i : r.code)}
            <tr class:off={!r.available}>
              <td>
                {#if r._new}<input placeholder="ex. 40x60" value={r.code} oninput={(e) => frameCode(r, e.currentTarget.value)} />
                {:else}<strong>{r.code}</strong>{/if}
              </td>
              <td class="muted">{r.width_mm} × {r.height_mm}</td>
              <td class="num"><input class="money" type="number" min="0" step="0.01" bind:value={r.price} /> €</td>
              <td>
                <select bind:value={r.parcel}><option value="petit">petit</option><option value="grand">grand</option></select>
              </td>
              <td><label class="switch"><input type="checkbox" bind:checked={r.available} /><span></span></label></td>
              <td>{#if r._new}<button class="link" onclick={() => remove('frames', r)}>Retirer</button>{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <button class="link" onclick={addFrame}>+ Ajouter un format</button>
      {@render saveBar('frames')}
    </section>

    <section class="panel">
      <h2>Couleurs de fond</h2>
      <p class="muted">Papier collé au fond du cadre. Seules les couleurs disponibles sont proposées.</p>
      <table>
        <thead><tr><th>Couleur</th><th>Nom</th><th>Identifiant</th><th>Disponible</th><th></th></tr></thead>
        <tbody>
          {#each data.backgrounds as r, i (r._new ? 'new' + i : r.code)}
            <tr class:off={!r.available}>
              <td><input type="color" bind:value={r.color} /></td>
              <td><input bind:value={r.label} maxlength="40" placeholder="ex. Rose poudré" /></td>
              <td>
                {#if r._new}<input bind:value={r.code} maxlength="30" placeholder="rose-poudre" />
                {:else}<code>{r.code}</code>{/if}
              </td>
              <td><label class="switch"><input type="checkbox" bind:checked={r.available} /><span></span></label></td>
              <td><button class="link" onclick={() => remove('backgrounds', r)}>{r._new ? 'Retirer' : 'Supprimer'}</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
      <button class="link" onclick={addBackground}>+ Ajouter une couleur</button>
      {@render saveBar('backgrounds')}
    </section>

    <section class="panel">
      <h2>Livraison</h2>
      <p class="muted">Tarif TTC selon le colis : lettres seules, petit cadre (jusqu'à 30×40), grand cadre.</p>
      <table>
        <thead><tr><th>Mode</th><th>Précision</th><th class="num">Lettres</th><th class="num">Petit cadre</th><th class="num">Grand cadre</th><th>Disponible</th></tr></thead>
        <tbody>
          {#each data.shipping_methods as r (r.code)}
            <tr class:off={!r.available}>
              <td><input bind:value={r.label} maxlength="40" /></td>
              <td><input bind:value={r.hint} maxlength="80" /></td>
              <td class="num"><input class="money" type="number" min="0" step="0.01" bind:value={r.price_lettres} /> €</td>
              <td class="num"><input class="money" type="number" min="0" step="0.01" bind:value={r.price_petit} /> €</td>
              <td class="num"><input class="money" type="number" min="0" step="0.01" bind:value={r.price_grand} /> €</td>
              <td><label class="switch"><input type="checkbox" bind:checked={r.available} /><span></span></label></td>
            </tr>
          {/each}
        </tbody>
      </table>
      {@render saveBar('shipping_methods')}
    </section>
  </div>
{/if}
