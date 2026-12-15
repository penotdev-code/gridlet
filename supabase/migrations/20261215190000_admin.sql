-- Gridlet : catalogue (prix, cadres, fonds, livraison), commandes et accès
-- administrateur.
--
-- Sécurité (défense en profondeur) :
--   * l'API publique (clé « publishable/anon ») ne peut QUE lire le catalogue ;
--   * toute écriture du catalogue et toute lecture/modification des commandes
--     passe par private.is_admin(), qui exige à la fois :
--       - un utilisateur présent dans private.admins (table hors API),
--       - une session validée par double authentification (aal2 = mot de
--         passe + code TOTP) ;
--   * les commandes sont créées par le serveur de paiement (clé service_role,
--     jamais dans le navigateur) ;
--   * chaque modification du catalogue ou d'une commande est journalisée.

create schema if not exists private;
revoke all on schema private from public, anon, authenticated;
grant usage on schema private to anon, authenticated;

-- Administrateurs : ajoutés à la main en SQL (voir supabase/README.md).
create table private.admins (
  user_id uuid primary key references auth.users (id) on delete cascade,
  added_at timestamptz not null default now()
);
revoke all on private.admins from public, anon, authenticated;

create or replace function private.is_admin()
returns boolean
language sql
stable
security definer
set search_path = ''
as $$
  select coalesce(auth.jwt() ->> 'aal', '') = 'aal2'
     and exists (select 1 from private.admins a where a.user_id = auth.uid());
$$;
revoke all on function private.is_admin() from public;
grant execute on function private.is_admin() to anon, authenticated;

-- Vrai si l'utilisateur connecté est admin, quel que soit son niveau
-- d'authentification : sert seulement à l'interface pour savoir s'il faut
-- demander le code TOTP. Ne donne accès à rien.
create or replace function public.admin_status()
returns json
language sql
stable
security definer
set search_path = ''
as $$
  select json_build_object(
    'admin', exists (select 1 from private.admins a where a.user_id = auth.uid()),
    'aal', coalesce(auth.jwt() ->> 'aal', '')
  );
$$;
revoke all on function public.admin_status() from public, anon;
grant execute on function public.admin_status() to authenticated;

-- ---------------------------------------------------------------------------
-- Catalogue
-- ---------------------------------------------------------------------------

-- Paliers de prix des tuiles (S / M / L), prix par tuile découpée.
create table public.tile_ranges (
  code text primary key check (code ~ '^[A-Z]{1,3}$'),
  label text not null check (length(label) between 1 and 40),
  min_mm numeric(5,1) not null check (min_mm > 0),
  max_mm numeric(5,1) not null,
  preset_mm numeric(5,1) not null,
  price numeric(8,2) not null check (price >= 0 and price < 1000),
  sort int not null default 0,
  updated_at timestamptz not null default now(),
  check (min_mm <= preset_mm and preset_mm <= max_mm)
);

-- Cadres standards (dimensions du fond, mm, portrait).
create table public.frames (
  code text primary key check (code ~ '^[0-9]{2,3}x[0-9]{2,3}$'),
  width_mm int not null check (width_mm between 100 and 2000),
  height_mm int not null check (height_mm between 100 and 2000),
  price numeric(8,2) not null check (price >= 0 and price < 10000),
  parcel text not null check (parcel in ('petit', 'grand')),
  available boolean not null default true,
  sort int not null default 0,
  updated_at timestamptz not null default now()
);

-- Couleurs du papier de fond des cadres.
create table public.backgrounds (
  code text primary key check (code ~ '^[a-z0-9-]{1,30}$'),
  label text not null check (length(label) between 1 and 40),
  color text not null check (color ~ '^#[0-9a-fA-F]{6}$'),
  available boolean not null default true,
  sort int not null default 0,
  updated_at timestamptz not null default now()
);

-- Modes de livraison et leurs tarifs par type de colis.
create table public.shipping_methods (
  code text primary key check (code ~ '^[a-z0-9-]{1,30}$'),
  label text not null check (length(label) between 1 and 40),
  hint text not null default '' check (length(hint) <= 80),
  price_lettres numeric(8,2) not null check (price_lettres >= 0 and price_lettres < 1000),
  price_petit numeric(8,2) not null check (price_petit >= 0 and price_petit < 1000),
  price_grand numeric(8,2) not null check (price_grand >= 0 and price_grand < 1000),
  available boolean not null default true,
  sort int not null default 0,
  updated_at timestamptz not null default now()
);

-- ---------------------------------------------------------------------------
-- Commandes
-- ---------------------------------------------------------------------------

create table public.orders (
  id uuid primary key default gen_random_uuid(),
  number bigint generated always as identity unique,
  created_at timestamptz not null default now(),
  updated_at timestamptz not null default now(),
  status text not null default 'a_produire'
    check (status in ('a_produire', 'en_production', 'expediee', 'livree', 'annulee')),
  paid_at timestamptz,
  payment_ref text unique,            -- ex. identifiant de session Stripe
  customer jsonb not null default '{}'::jsonb,         -- { name, email, phone }
  shipping_address jsonb not null default '{}'::jsonb, -- { line1, line2, postal_code, city, country, relay }
  shipping_method text,
  offer text not null check (offer in ('lettres', 'cadre')),
  -- Configuration rejouable par le moteur (voir supabase/README.md) :
  -- { words, grid, tile, board, frame, background }
  config jsonb not null,
  tiles_total numeric(10,2) not null default 0,
  frame_total numeric(10,2) not null default 0,
  shipping_total numeric(10,2) not null default 0,
  total numeric(10,2) not null default 0,
  tracking_number text,
  admin_note text not null default ''
);
create index orders_status_created on public.orders (status, created_at desc);

-- ---------------------------------------------------------------------------
-- Journal des modifications (lecture admin seulement, jamais modifiable)
-- ---------------------------------------------------------------------------

create table private.audit_log (
  id bigint generated always as identity primary key,
  at timestamptz not null default now(),
  actor uuid,
  table_name text not null,
  action text not null,
  row_key text,
  old_row jsonb,
  new_row jsonb
);
revoke all on private.audit_log from public, anon, authenticated;

create or replace function private.audit()
returns trigger
language plpgsql
security definer
set search_path = ''
as $$
declare
  key text;
begin
  if tg_op in ('UPDATE', 'INSERT') then
    new.updated_at := now();
  end if;
  key := coalesce(
    case when tg_op = 'DELETE' then to_jsonb(old) else to_jsonb(new) end ->> 'code',
    case when tg_op = 'DELETE' then to_jsonb(old) else to_jsonb(new) end ->> 'number'
  );
  insert into private.audit_log (actor, table_name, action, row_key, old_row, new_row)
  values (
    auth.uid(), tg_table_name, lower(tg_op), key,
    case when tg_op <> 'INSERT' then to_jsonb(old) end,
    case when tg_op <> 'DELETE' then to_jsonb(new) end
  );
  return case when tg_op = 'DELETE' then old else new end;
end;
$$;

create trigger audit_tile_ranges before insert or update or delete on public.tile_ranges
  for each row execute function private.audit();
create trigger audit_frames before insert or update or delete on public.frames
  for each row execute function private.audit();
create trigger audit_backgrounds before insert or update or delete on public.backgrounds
  for each row execute function private.audit();
create trigger audit_shipping before insert or update or delete on public.shipping_methods
  for each row execute function private.audit();
create trigger audit_orders before update or delete on public.orders
  for each row execute function private.audit();

-- Le journal, pour l'interface d'admin (admin + aal2 seulement).
create or replace function public.admin_audit_log(max_rows int default 200)
returns setof private.audit_log
language sql
stable
security definer
set search_path = ''
as $$
  select * from private.audit_log
  where private.is_admin()
  order by at desc
  limit least(greatest(max_rows, 1), 1000);
$$;
revoke all on function public.admin_audit_log(int) from public, anon;
grant execute on function public.admin_audit_log(int) to authenticated;

-- ---------------------------------------------------------------------------
-- Droits et règles d'accès (RLS)
-- ---------------------------------------------------------------------------

alter table public.tile_ranges enable row level security;
alter table public.frames enable row level security;
alter table public.backgrounds enable row level security;
alter table public.shipping_methods enable row level security;
alter table public.orders enable row level security;
alter table public.tile_ranges force row level security;
alter table public.frames force row level security;
alter table public.backgrounds force row level security;
alter table public.shipping_methods force row level security;
alter table public.orders force row level security;

-- Catalogue : lecture pour tous, écriture admin.
revoke all on public.tile_ranges, public.frames, public.backgrounds, public.shipping_methods
  from public, anon, authenticated;
grant select on public.tile_ranges, public.frames, public.backgrounds, public.shipping_methods
  to anon, authenticated;
grant insert, update, delete on public.tile_ranges, public.frames, public.backgrounds, public.shipping_methods
  to authenticated;

do $$
declare
  t text;
begin
  foreach t in array array['tile_ranges', 'frames', 'backgrounds', 'shipping_methods'] loop
    execute format('create policy "lecture publique" on public.%I for select to anon, authenticated using (true)', t);
    execute format('create policy "ajout admin" on public.%I for insert to authenticated with check ((select private.is_admin()))', t);
    execute format('create policy "modif admin" on public.%I for update to authenticated using ((select private.is_admin())) with check ((select private.is_admin()))', t);
    execute format('create policy "suppression admin" on public.%I for delete to authenticated using ((select private.is_admin()))', t);
  end loop;
end
$$;

-- Commandes : rien pour le public ; lecture et mise à jour admin ; création et
-- suppression réservées au serveur (service_role, qui contourne la RLS).
revoke all on public.orders from public, anon, authenticated;
grant select, update on public.orders to authenticated;
create policy "lecture admin" on public.orders for select to authenticated
  using ((select private.is_admin()));
create policy "modif admin" on public.orders for update to authenticated
  using ((select private.is_admin())) with check ((select private.is_admin()));

-- Fichiers de production : bucket privé « orders », un dossier par commande
-- (<id de commande>/plaque-1.svg…). Admin seulement.
insert into storage.buckets (id, name, public, file_size_limit)
values ('orders', 'orders', false, 52428800)
on conflict (id) do update set public = false;

create policy "orders : lecture admin" on storage.objects for select to authenticated
  using (bucket_id = 'orders' and (select private.is_admin()));
create policy "orders : ajout admin" on storage.objects for insert to authenticated
  with check (bucket_id = 'orders' and (select private.is_admin()));
create policy "orders : modif admin" on storage.objects for update to authenticated
  using (bucket_id = 'orders' and (select private.is_admin()))
  with check (bucket_id = 'orders' and (select private.is_admin()));
create policy "orders : suppression admin" on storage.objects for delete to authenticated
  using (bucket_id = 'orders' and (select private.is_admin()));

-- ---------------------------------------------------------------------------
-- Valeurs de départ (barème validé par Paul le 14/12/2026)
-- ---------------------------------------------------------------------------

insert into public.tile_ranges (code, label, min_mm, max_mm, preset_mm, price, sort) values
  ('S', 'Petites', 12, 17, 15, 1.60, 1),
  ('M', 'Moyennes', 18, 24, 20, 2.40, 2),
  ('L', 'Grandes', 25, 35, 28, 3.60, 3);

insert into public.frames (code, width_mm, height_mm, price, parcel, sort) values
  ('30x30', 300, 300, 23.98, 'petit', 1),
  ('30x40', 300, 400, 25.98, 'petit', 2),
  ('40x40', 400, 400, 29.98, 'grand', 3),
  ('40x50', 400, 500, 37.98, 'grand', 4),
  ('50x50', 500, 500, 39.98, 'grand', 5),
  ('50x70', 500, 700, 47.58, 'grand', 6);

insert into public.backgrounds (code, label, color, sort) values
  ('blanc', 'Blanc', '#f7f6f2', 1),
  ('ivoire', 'Ivoire', '#efe6d2', 2),
  ('sable', 'Sable', '#dcc9a6', 3),
  ('gris-perle', 'Gris perle', '#c9cbc8', 4),
  ('ardoise', 'Ardoise', '#5b6166', 5),
  ('bleu-nuit', 'Bleu nuit', '#23324a', 6),
  ('vert-sapin', 'Vert sapin', '#2f4a3c', 7),
  ('noir', 'Noir', '#1d1d1d', 8);

insert into public.shipping_methods (code, label, hint, price_lettres, price_petit, price_grand, sort) values
  ('relais', 'Point relais', 'Mondial Relay', 4.15, 7.99, 15.99, 1),
  ('domicile', 'À domicile', 'Colissimo suivi', 5.49, 11.19, 17.39, 2);
