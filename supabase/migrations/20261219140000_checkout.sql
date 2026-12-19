-- Paiement Stripe Checkout.
--
-- Le navigateur envoie sa configuration à la fonction `checkout`, qui recalcule
-- le prix depuis le catalogue, range la commande ici (pas encore payée) puis
-- ouvre une session Stripe. Le webhook `stripe-webhook` la recopie dans
-- `orders` une fois le paiement confirmé par Stripe, puis l'efface d'ici.
-- `orders` ne contient donc que des commandes payées.

create table public.pending_orders (
  id uuid primary key default gen_random_uuid(),
  created_at timestamptz not null default now(),
  stripe_session_id text unique,
  -- Ligne prête à insérer dans `orders` (offer, config, totaux, livraison).
  data jsonb not null
);
create index pending_orders_created on public.pending_orders (created_at);

-- Réservé au serveur (service_role) : aucune politique, aucun droit pour le
-- navigateur, même admin.
alter table public.pending_orders enable row level security;
revoke all on public.pending_orders from public, anon, authenticated;
