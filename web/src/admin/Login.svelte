<script>
  import { sb } from './client.js'
  let { ondone } = $props()

  let email = $state('')
  let password = $state('')
  let busy = $state(false)
  let error = $state('')

  async function submit(e) {
    e.preventDefault()
    busy = true
    error = ''
    const { error: err } = await sb.auth.signInWithPassword({ email: email.trim(), password })
    busy = false
    password = ''
    // Same message whatever went wrong: nothing to learn for a guesser.
    if (err) error = err.status === 429 ? 'Trop de tentatives : réessayez plus tard.' : 'Identifiants incorrects.'
    else ondone()
  }
</script>

<form class="panel narrow" onsubmit={submit}>
  <h1>Connexion</h1>
  <label>E-mail <input type="email" autocomplete="username" required bind:value={email} /></label>
  <label>Mot de passe <input type="password" autocomplete="current-password" required bind:value={password} /></label>
  {#if error}<p class="error">{error}</p>{/if}
  <button class="primary" disabled={busy}>{busy ? 'Connexion…' : 'Continuer'}</button>
</form>
