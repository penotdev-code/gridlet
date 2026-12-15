// Supabase client of the admin page.
//
// The session lives in sessionStorage: closing the tab signs out. Every right
// is enforced by the database itself (row-level security, see
// supabase/migrations): this page only shows what the database allows, and
// the database only allows an account listed as admin that has passed the
// TOTP second factor (aal2).
import { createClient } from '@supabase/supabase-js'

const url = import.meta.env.VITE_SUPABASE_URL
const key = import.meta.env.VITE_SUPABASE_PUBLISHABLE_KEY

export const sb = url && key
  ? createClient(url, key, {
      auth: { storage: window.sessionStorage, persistSession: true, autoRefreshToken: true, detectSessionInUrl: false },
    })
  : null

/** Throw the Supabase error of a response, return its data otherwise. */
export function must({ data, error }) {
  if (error) throw new Error(error.message)
  return data
}

/** Where the session stands: 'out' | 'mfa' | 'denied' | 'ok'. */
export async function accessLevel() {
  const { data: { session } } = await sb.auth.getSession()
  if (!session) return 'out'
  const { data: aal } = await sb.auth.mfa.getAuthenticatorAssuranceLevel()
  if (aal?.currentLevel !== 'aal2') return 'mfa'
  const { data: st, error } = await sb.rpc('admin_status')
  if (error || !st?.admin) return 'denied'
  return 'ok'
}
