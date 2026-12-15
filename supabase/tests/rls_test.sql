-- Vérifie les règles d'accès (à lancer sur une base de test, pas en prod).
-- Paul = 1111…, intrus connecté = 2222…
\set ON_ERROR_STOP 0
insert into auth.users values ('11111111-1111-1111-1111-111111111111', 'admin@test'), ('22222222-2222-2222-2222-222222222222', 'intrus@test');
insert into private.admins (user_id) values ('11111111-1111-1111-1111-111111111111');
insert into public.orders (offer, config, total) values ('lettres', '{"words":["PAUL"]}', 12.5);
insert into storage.objects (bucket_id, name) values ('orders', 'x/plaque-1.svg');

create function pg_temp.as_user(r text, claims text) returns void language plpgsql as $$
begin
  perform set_config('request.jwt.claims', claims, false);
  execute format('set role %I', r);
end $$;

\echo '== anonyme : lit le catalogue, rien d''autre'
select pg_temp.as_user('anon', '{}');
select count(*) as frames_visibles from public.frames;
update public.frames set price = 0;          -- doit échouer (droit refusé)
select count(*) as commandes_visibles from public.orders;  -- doit échouer
select count(*) as fichiers_visibles from storage.objects;  -- 0
reset role;

\echo '== intrus connecté (aal2) : catalogue en lecture seule, pas de commandes'
select pg_temp.as_user('authenticated', '{"sub":"22222222-2222-2222-2222-222222222222","aal":"aal2","role":"authenticated"}');
update public.frames set price = 0 returning code;           -- 0 ligne
insert into public.backgrounds (code,label,color) values ('rose','Rose','#ff00aa'); -- refusé
select count(*) as commandes_visibles from public.orders;      -- 0
select count(*) as fichiers_visibles from storage.objects;      -- 0
select count(*) as journal from public.admin_audit_log();       -- 0
select public.admin_status();
reset role;

\echo '== admin SANS double authentification (aal1) : rien'
select pg_temp.as_user('authenticated', '{"sub":"11111111-1111-1111-1111-111111111111","aal":"aal1","role":"authenticated"}');
update public.frames set price = 0 returning code;           -- 0 ligne
select count(*) as commandes_visibles from public.orders;      -- 0
select public.admin_status();
reset role;

\echo '== admin avec double authentification (aal2) : tout'
select pg_temp.as_user('authenticated', '{"sub":"11111111-1111-1111-1111-111111111111","aal":"aal2","role":"authenticated"}');
update public.frames set available = false where code = '50x70' returning code, available;
update public.tile_ranges set price = 2.00 where code = 'S' returning code, price;
insert into public.backgrounds (code,label,color) values ('rose','Rose','#ff00aa') returning code;
update public.backgrounds set color = 'red' where code = 'rose';   -- refusé (contrôle de format)
update public.tile_ranges set price = -1 where code = 'S';         -- refusé (prix négatif)
select count(*) as commandes_visibles from public.orders;      -- 1
update public.orders set status = 'en_production' returning number, status;
update public.orders set status = 'nimporte';                   -- refusé
insert into public.orders (offer, config) values ('lettres', '{}');  -- refusé : seul le serveur crée
delete from public.orders;                                      -- refusé
select count(*) as fichiers_visibles from storage.objects;      -- 1
select table_name, action, row_key from public.admin_audit_log() order by id;
select * from private.admins;                                   -- refusé : table hors API
reset role;
