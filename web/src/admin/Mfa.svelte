<script>
  // Second factor: a 6-digit code from an authenticator app (TOTP). On the
  // very first sign-in the app is paired here with a QR code.
  import { onMount } from 'svelte'
  import { sb } from './client.js'
  let { ondone, oncancel } = $props()

  let factorId = $state(null)
  let enrolling = $state(null) // { qr, secret } while pairing
  let code = $state('')
  let busy = $state(false)
  let error = $state('')

  onMount(async () => {
    const { data, error: err } = await sb.auth.mfa.listFactors()
    if (err) return (error = err.message)
    const totp = data.totp.find((f) => f.status === 'verified')
    if (totp) return (factorId = totp.id)
    // Drop half-finished pairings, then start a new one.
    for (const f of data.all.filter((f) => f.status !== 'verified')) await sb.auth.mfa.unenroll({ factorId: f.id })
    const { data: en, error: e2 } = await sb.auth.mfa.enroll({ factorType: 'totp', friendlyName: 'Gridlet admin' })
    if (e2) return (error = e2.message)
    factorId = en.id
    enrolling = { qr: en.totp.qr_code, secret: en.totp.secret }
  })

  async function verify(e) {
    e.preventDefault()
    busy = true
    error = ''
    const { error: err } = await sb.auth.mfa.challengeAndVerify({ factorId, code: code.replace(/\s/g, '') })
    busy = false
    code = ''
    if (err) error = 'Code incorrect ou expiré.'
    else ondone()
  }
</script>

<form class="panel narrow" onsubmit={verify}>
  <h1>Double authentification</h1>
  {#if enrolling}
    <p>Première connexion : scannez ce QR code avec une application d'authentification
      (Google Authenticator, Microsoft Authenticator, 1Password, Bitwarden…).</p>
    <img class="qr" src={enrolling.qr} alt="QR code à scanner" width="200" height="200" />
    <details><summary>Saisie manuelle</summary><code class="secret">{enrolling.secret}</code></details>
  {/if}
  <label>Code à 6 chiffres
    <input inputmode="numeric" autocomplete="one-time-code" pattern={'[0-9]{6}'} maxlength="6" required bind:value={code} />
  </label>
  {#if error}<p class="error">{error}</p>{/if}
  <div class="row">
    <button type="button" class="ghost" onclick={oncancel}>Annuler</button>
    <button class="primary" disabled={busy || !factorId}>{busy ? 'Vérification…' : 'Valider'}</button>
  </div>
</form>
