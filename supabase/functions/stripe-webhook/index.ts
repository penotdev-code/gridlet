// POST /functions/v1/stripe-webhook (called by Stripe only, signature checked).
// Events to send from the Stripe dashboard:
//   checkout.session.completed, checkout.session.async_payment_succeeded,
//   checkout.session.expired
// A paid session turns its pending order into a row of `orders`
// (status « à produire »), once: payment_ref is unique.
import { db, need, Stripe, stripe } from '../_shared/env.ts'

const crypto = Stripe.createSubtleCryptoProvider()

Deno.serve(async (req) => {
  if (req.method !== 'POST') return new Response('Méthode non autorisée', { status: 405 })
  const signature = req.headers.get('stripe-signature')
  if (!signature) return new Response('Signature manquante', { status: 400 })

  const body = await req.text()
  let event: Stripe.Event
  try {
    event = await stripe().webhooks.constructEventAsync(body, signature, need('STRIPE_WEBHOOK_SECRET'), undefined, crypto)
  } catch (e) {
    console.error('Signature Stripe refusée :', (e as Error).message)
    return new Response('Signature invalide', { status: 400 })
  }

  try {
    const sb = db()
    const session = event.data.object as Stripe.Checkout.Session
    const pendingId = session.client_reference_id ?? session.metadata?.pending_order

    if (event.type === 'checkout.session.expired') {
      if (pendingId) await sb.from('pending_orders').delete().eq('id', pendingId)
      return new Response('ok')
    }
    if (event.type !== 'checkout.session.completed' && event.type !== 'checkout.session.async_payment_succeeded') {
      return new Response('ignoré')
    }
    // Card payments are paid at once; SEPA & co. arrive later as async_payment_succeeded.
    if (session.payment_status !== 'paid') return new Response('en attente du paiement')
    if (!pendingId) throw new Error(`Session ${session.id} sans commande associée`)

    const { data: pending, error } = await sb.from('pending_orders').select('data').eq('id', pendingId).maybeSingle()
    if (error) throw error
    if (!pending) {
      // Already recorded (Stripe may send an event twice), or unknown.
      const { data: done } = await sb.from('orders').select('id').eq('payment_ref', session.id).maybeSingle()
      if (done) return new Response('déjà enregistrée')
      throw new Error(`Commande en attente ${pendingId} introuvable (session ${session.id})`)
    }

    const cd = session.customer_details
    // Recent API versions put the shipping address under collected_information.
    const ship = (session as any).collected_information?.shipping_details ?? (session as any).shipping_details
    const a = ship?.address ?? cd?.address ?? {}
    const relay = session.custom_fields?.find((f) => f.key === 'point_relais')?.text?.value ?? null
    const total = (session.amount_total ?? 0) / 100
    if (Math.abs(total - Number(pending.data.total)) > 0.005) {
      console.warn(`Montant payé ${total} € différent du total calculé ${pending.data.total} € (session ${session.id})`)
    }

    const { error: insErr } = await sb.from('orders').insert({
      ...pending.data,
      status: 'a_produire',
      paid_at: new Date((event.created ?? Date.now() / 1000) * 1000).toISOString(),
      payment_ref: session.id,
      customer: { name: ship?.name ?? cd?.name ?? '', email: cd?.email ?? '', phone: cd?.phone ?? '' },
      shipping_address: {
        name: ship?.name ?? cd?.name ?? '',
        relay,
        line1: a.line1 ?? '',
        line2: a.line2 ?? '',
        postal_code: a.postal_code ?? '',
        city: a.city ?? '',
        country: a.country ?? 'FR',
      },
      admin_note: session.livemode ? '' : 'PAIEMENT DE TEST (Stripe mode test)',
    })
    // 23505 = unique violation: this session is already an order.
    if (insErr && insErr.code !== '23505') throw insErr
    await sb.from('pending_orders').delete().eq('id', pendingId)
    return new Response('ok')
  } catch (e) {
    console.error(e)
    // 500: Stripe retries the event for up to 3 days.
    return new Response('Erreur', { status: 500 })
  }
})
