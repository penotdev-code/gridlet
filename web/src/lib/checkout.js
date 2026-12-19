// Payment: the configuration goes to the Supabase function `checkout`, which
// recomputes the price from the catalogue and answers the address of a Stripe
// Checkout page. No price and no secret ever leave the browser for Stripe.

const url = import.meta.env.VITE_SUPABASE_URL
const key = import.meta.env.VITE_SUPABASE_PUBLISHABLE_KEY

export const PAYMENT_READY = !!(url && key)

/** Opens Stripe Checkout for `order`; throws an Error with a message for the customer. */
export async function startCheckout(order) {
  if (!PAYMENT_READY) throw new Error('Le paiement en ligne n’est pas encore configuré.')
  let r
  try {
    r = await fetch(`${url}/functions/v1/checkout`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', apikey: key },
      body: JSON.stringify({ ...order, return_path: location.pathname }),
    })
  } catch {
    throw new Error('Connexion impossible au service de paiement. Vérifiez votre connexion et réessayez.')
  }
  const body = await r.json().catch(() => ({}))
  if (!r.ok || !body.url) throw new Error(body.error ?? 'Le paiement est momentanément indisponible.')
  location.assign(body.url)
}

/** Return from Stripe: 'merci', 'annulee' or null. Cleans the address bar. */
export function checkoutReturn() {
  const q = new URLSearchParams(location.search)
  const v = q.get('commande')
  if (v) {
    q.delete('commande')
    q.delete('session')
    const rest = q.toString()
    history.replaceState(null, '', location.pathname + (rest ? `?${rest}` : '') + location.hash)
  }
  return v === 'merci' || v === 'annulee' ? v : null
}
