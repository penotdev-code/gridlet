<script>
  // Every change to the catalogue and to orders, newest first.
  import { onMount } from 'svelte'
  import { sb, must } from './client.js'

  let rows = $state([])
  let error = $state('')
  const TABLE = { tile_ranges: 'Prix lettres', frames: 'Cadre', backgrounds: 'Fond', shipping_methods: 'Livraison', orders: 'Commande' }
  const ACTION = { insert: 'ajout', update: 'modification', delete: 'suppression' }
  const SKIP = new Set(['updated_at'])

  onMount(async () => {
    try {
      rows = must(await sb.rpc('admin_audit_log', { max_rows: 300 }))
    } catch (e) {
      error = e.message
    }
  })

  function changes(r) {
    if (!r.old_row || !r.new_row) return ''
    return Object.keys(r.new_row)
      .filter((k) => !SKIP.has(k) && JSON.stringify(r.old_row[k]) !== JSON.stringify(r.new_row[k]))
      .map((k) => `${k} : ${fmt(r.old_row[k])} → ${fmt(r.new_row[k])}`)
      .join(' · ')
  }
  const fmt = (v) => (v === null || v === undefined ? '∅' : typeof v === 'object' ? '…' : String(v))
  const when = (d) => new Date(d).toLocaleString('fr-FR', { dateStyle: 'short', timeStyle: 'short' })
</script>

<section class="panel">
  <h2>Journal des modifications</h2>
  {#if error}<p class="error">{error}</p>{/if}
  <table>
    <thead><tr><th>Date</th><th>Élément</th><th>Action</th><th>Détail</th></tr></thead>
    <tbody>
      {#each rows as r (r.id)}
        <tr>
          <td class="nowrap">{when(r.at)}</td>
          <td>{TABLE[r.table_name] ?? r.table_name} <strong>{r.table_name === 'orders' ? '#' : ''}{r.row_key}</strong></td>
          <td>{ACTION[r.action] ?? r.action}{r.actor ? '' : ' (système)'}</td>
          <td class="muted small">{changes(r)}</td>
        </tr>
      {:else}
        <tr><td colspan="4" class="muted">Rien pour l'instant.</td></tr>
      {/each}
    </tbody>
  </table>
</section>
