// POST /functions/v1/checkout
// Body: the configuration chosen on the site (see priceOrder). Answers
// { url } of a Stripe Checkout page. The price is recomputed here from the
// catalogue; the order is kept in `pending_orders` until Stripe confirms the
// payment (stripe-webhook).
import { db, siteOrigins, stripe } from '../_shared/env.ts'
import { OrderError, priceOrder } from '../_shared/pricing.ts'

const MAX_BODY = 200_000

function cors(origin: string | null, allowed: string[]) {
  const h: Record<string, string> = {
    'Access-Control-Allow-Methods': 'POST, OPTIONS',
    'Access-Control-Allow-Headers': 'content-type, apikey, authorization, x-client-info',
    Vary: 'Origin',
  }
  if (origin && allowed.includes(origin)) h['Access-Control-Allow-Origin'] = origin
  return h
}

Deno.serve(async (req) => {
  let allowed: string[] = []
  try {
    allowed = siteOrigins()
  } catch (e) {
    console.error(e)
  }
  const origin = req.headers.get('origin')
  const headers = { ...cors(origin, allowed), 'Content-Type': 'application/json' }
  const reply = (status: number, body: unknown) => new Response(JSON.stringify(body), { status, headers })

  if (req.method === 'OPTIONS') return new Response(null, { status: 204, headers })
  if (req.method !== 'POST') return reply(405, { error: 'Méthode non autorisée.' })
  if (!origin || !allowed.includes(origin)) return reply(403, { error: 'Origine non autorisée.' })

  try {
    const text = await req.text()
    if (text.length > MAX_BODY) return reply(413, { error: 'Commande trop volumineuse.' })
    const input = JSON.parse(text)

    const sb = db()
    const [tiles, frames, backgrounds, shipping] = await Promise.all(
      ['tile_ranges', 'frames', 'backgrounds', 'shipping_methods'].map(async (t) => {
        const { data, error } = await sb.from(t).select('*')
        if (error) throw error
        return data
      }),
    )
    const priced = priceOrder(input, { tiles, frames, backgrounds, shipping } as any)

    // Old checkouts never paid (Stripe sessions expire after 24 h).
    await sb.from('pending_orders').delete().lt('created_at', new Date(Date.now() - 3 * 86400_000).toISOString())

    const { data: pending, error } = await sb.from('pending_orders').insert({ data: priced.order }).select('id').single()
    if (error) throw error

    // Back to the page the customer came from (same site only).
    const path = typeof input.return_path === 'string' && /^\/[\w\-/.]*$/.test(input.return_path) ? input.return_path : '/'
    const back = origin + path

    const s = stripe()
    const session = await s.checkout.sessions.create({
      mode: 'payment',
      locale: 'fr',
      client_reference_id: pending.id,
      metadata: { pending_order: pending.id, offer: priced.order.offer },
      payment_intent_data: { metadata: { pending_order: pending.id } },
      line_items: priced.lineItems,
      shipping_address_collection: { allowed_countries: ['FR'] },
      shipping_options: [
        {
          shipping_rate_data: {
            type: 'fixed_amount',
            display_name: `${priced.shipping.label} (${priced.shipping.hint})`.slice(0, 100),
            fixed_amount: { amount: priced.shipping.amount, currency: 'eur' },
          },
        },
      ],
      phone_number_collection: { enabled: true },
      custom_fields: priced.shipping.relay
        ? [
            {
              key: 'point_relais',
              label: { type: 'custom', custom: 'Point relais souhaité (facultatif)' },
              type: 'text',
              optional: true,
              text: { maximum_length: 120 },
            },
          ]
        : [],
      custom_text: {
        submit: {
          message:
            'Produit personnalisé fabriqué à la commande : pas de droit de rétractation (art. L. 221-28, 3° du Code de la consommation).' +
            (priced.shipping.relay ? ' Sans point relais indiqué, nous choisissons le plus proche de votre adresse.' : ''),
        },
      },
      success_url: `${back}?commande=merci&session={CHECKOUT_SESSION_ID}`,
      cancel_url: `${back}?commande=annulee`,
    })

    await sb.from('pending_orders').update({ stripe_session_id: session.id }).eq('id', pending.id)
    return reply(200, { url: session.url })
  } catch (e) {
    if (e instanceof OrderError) return reply(400, { error: e.message })
    if (e instanceof SyntaxError) return reply(400, { error: 'Requête illisible.' })
    console.error(e)
    return reply(500, { error: 'Le paiement est momentanément indisponible. Réessayez dans un instant.' })
  }
})
