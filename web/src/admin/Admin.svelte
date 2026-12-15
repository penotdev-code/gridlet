<script>
  // Admin page: sign-in (password + TOTP code), then orders and catalogue.
  import { onMount } from 'svelte'
  import { sb, accessLevel } from './client.js'
  import Login from './Login.svelte'
  import Mfa from './Mfa.svelte'
  import Orders from './Orders.svelte'
  import Catalog from './Catalog.svelte'
  import Journal from './Journal.svelte'

  // Signed out after this long without any activity.
  const IDLE_MS = 30 * 60 * 1000

  let level = $state('loading')
  let tab = $state('commandes')
  let email = $state('')

  async function refresh() {
    level = sb ? await accessLevel() : 'noconfig'
    if (level === 'ok') {
      const { data } = await sb.auth.getUser()
      email = data.user?.email ?? ''
    }
  }

  async function signOut() {
    await sb.auth.signOut()
    level = 'out'
  }

  onMount(() => {
    refresh()
    if (!sb) return
    const { data } = sb.auth.onAuthStateChange((event) => {
      if (event === 'SIGNED_OUT') level = 'out'
    })
    let timer
    const bump = () => {
      clearTimeout(timer)
      timer = setTimeout(() => level === 'ok' && signOut(), IDLE_MS)
    }
    const events = ['pointerdown', 'keydown', 'scroll']
    events.forEach((e) => addEventListener(e, bump, { passive: true }))
    bump()
    return () => {
      data.subscription.unsubscribe()
      clearTimeout(timer)
      events.forEach((e) => removeEventListener(e, bump))
    }
  })

  const TABS = [
    ['commandes', 'Commandes'],
    ['catalogue', 'Prix et catalogue'],
    ['journal', 'Journal'],
  ]
</script>

<div class="admin">
  <header class="top">
    <div class="brand">Gridlet <span>atelier</span></div>
    {#if level === 'ok'}
      <nav>
        {#each TABS as [k, label] (k)}
          <button class:on={tab === k} onclick={() => (tab = k)}>{label}</button>
        {/each}
      </nav>
      <div class="who">
        <span>{email}</span>
        <button class="ghost" onclick={signOut}>Se déconnecter</button>
      </div>
    {/if}
  </header>

  <main>
    {#if level === 'loading'}
      <p class="muted center">Chargement…</p>
    {:else if level === 'noconfig'}
      <div class="panel narrow"><p>Supabase n'est pas configuré (VITE_SUPABASE_URL, VITE_SUPABASE_PUBLISHABLE_KEY).</p></div>
    {:else if level === 'out'}
      <Login ondone={refresh} />
    {:else if level === 'mfa'}
      <Mfa ondone={refresh} oncancel={signOut} />
    {:else if level === 'denied'}
      <div class="panel narrow">
        <h1>Accès refusé</h1>
        <p>Ce compte n'est pas administrateur.</p>
        <button class="primary" onclick={signOut}>Se déconnecter</button>
      </div>
    {:else if tab === 'commandes'}
      <Orders />
    {:else if tab === 'catalogue'}
      <Catalog />
    {:else}
      <Journal />
    {/if}
  </main>
</div>
