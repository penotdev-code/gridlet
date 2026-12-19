// Shared set-up of the payment functions.
import Stripe from 'npm:stripe@23.4.0'
import { createClient } from 'npm:@supabase/supabase-js@2'

export function need(name: string): string {
  const v = Deno.env.get(name)
  if (!v) throw new Error(`Secret ${name} manquant (Supabase → Edge Functions → Secrets).`)
  return v
}

export function stripe() {
  return new Stripe(need('STRIPE_SECRET_KEY'), { httpClient: Stripe.createFetchHttpClient() })
}

/** Server client (service_role): bypasses RLS, never sent to a browser. */
export function db() {
  const key = Deno.env.get('SUPABASE_SERVICE_ROLE_KEY') ?? need('SUPABASE_SECRET_KEY')
  return createClient(need('SUPABASE_URL'), key, { auth: { persistSession: false } })
}

/** Site addresses allowed to open a checkout, e.g. "https://gridlet.fr,http://localhost:5173". */
export function siteOrigins(): string[] {
  return need('SITE_URL').split(',').map((s) => s.trim().replace(/\/+$/, '')).filter(Boolean)
}

export { Stripe }
