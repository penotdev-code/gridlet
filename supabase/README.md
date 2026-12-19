# Supabase : catalogue, commandes et accès administrateur

Projet Supabase : **gridlet** (`apmbevxzomxnvnxfcbjp`, région Paris).

## Ce que contient la base

| Table | Contenu | Public (clé publishable) | Admin (aal2) | Serveur (service_role) |
| --- | --- | --- | --- | --- |
| `tile_ranges` | prix par tuile des paliers S / M / L | lecture | lecture, écriture | tout |
| `frames` | formats de cadre, prix, colis, disponible | lecture | lecture, écriture | tout |
| `backgrounds` | couleurs de fond, disponible | lecture | lecture, écriture | tout |
| `shipping_methods` | modes de livraison et tarifs | lecture | lecture, écriture | tout |
| `orders` | commandes payées | **rien** | lecture, statut / suivi / note | création |
| bucket Storage `orders` (privé) | fichiers rangés par commande : `<id>/…` | **rien** | tout | tout |
| `private.admins`, `private.audit_log` | admins, journal | **rien** (schéma hors API) | journal via `admin_audit_log()` | tout |

## Comment l'accès admin est verrouillé

1. **La base décide, pas la page.** Toutes les règles sont des politiques RLS
   dans `migrations/` : même avec la clé publique et un compte valide, une
   requête qui n'est pas celle d'un admin ne voit aucune commande et ne peut
   rien modifier. La page `/admin/` ne contient aucun secret.
2. **Liste blanche.** `private.is_admin()` exige que l'utilisateur soit dans
   `private.admins`, table hors de l'API : personne ne peut s'y ajouter depuis
   le navigateur.
3. **Double authentification obligatoire.** La même fonction exige `aal2`
   (mot de passe + code TOTP d'une appli d'authentification). Un mot de passe
   volé ne suffit pas.
4. **Inscriptions fermées** côté Supabase (Authentication → Sign In / Providers
   → « Allow new users to sign up » désactivé).
5. **Session courte côté navigateur** : stockée dans l'onglet (fermer
   l'onglet = déconnexion) et déconnexion après 30 min d'inactivité.
6. **Journal** : toute modification du catalogue ou d'une commande est
   enregistrée (qui, quand, avant / après), onglet « Journal ».
7. **En-têtes HTTP** sur `/admin/` (deploy/nginx.conf) : pas de cache, pas
   d'indexation, pas d'affichage dans un cadre, CSP stricte.

Tests des règles : `tests/rls_test.sql` (sur une base de test).

## Mise en place (déjà faite le 15/12/2026, sauf le compte)

1. Migration `migrations/20261215190000_admin.sql` appliquée.
2. Compte admin : Authentication → Users → *Add user* → *Create new user*
   (e-mail + mot de passe long, « Auto Confirm User » coché), puis en SQL :

   ```sql
   insert into private.admins (user_id)
   select id from auth.users where email = '<e-mail du compte>';
   ```
3. Première connexion sur `/admin/` : scanner le QR code avec l'appli
   d'authentification, puis saisir le code.

## Format d'une commande (pour le serveur de paiement)

Le serveur (Stripe → webhook) insère dans `orders` avec la clé service_role,
**après avoir recalculé le prix à partir des tables du catalogue** (ne jamais
faire confiance au prix envoyé par le navigateur).

```jsonc
{
  "status": "a_produire",
  "paid_at": "…", "payment_ref": "cs_…",
  "customer": { "name": "…", "email": "…", "phone": "…" },
  "shipping_address": { "relay": "…", "line1": "…", "line2": "…", "postal_code": "…", "city": "…", "country": "FR" },
  "shipping_method": "relais",
  "offer": "cadre",                     // ou "lettres"
  "config": {
    "words": [{ "text": "Paul", "direction": "both" }],
    "grid": { /* GridOut du moteur, exactement la grille choisie */ },
    "tile": { "cell_size": 32, "letter_ratio": 0.56, "font": "elegante", "mode": "scrabble", "assembly_gap": 2 },
    "board": [300, 400],                // fond du cadre tel qu'accroché (mm), null pour les lettres seules
    "frame": "30x40", "background": "ivoire", "range": "L"
  },
  "tiles_total": 54.0, "frame_total": 25.98, "shipping_total": 7.99, "total": 87.97
}
```

Avec `config.grid` et `config.tile`, la page admin régénère à tout moment les
fichiers d'atelier (plaques SVG / G-code, gabarit PDF, grille.json), identiques
à ceux de l'outil `gridlet` en ligne de commande. Des fichiers déposés dans le
bucket `orders/<id>/` sont ajoutés au zip de la commande.

## Paiement (Stripe Checkout)

```
site ──POST config──▶ fonction checkout ──▶ pending_orders (non payée)
                         │ recalcule le prix depuis le catalogue
                         └──▶ Stripe Checkout (page de paiement hébergée par Stripe)
Stripe ──webhook signé──▶ fonction stripe-webhook ──▶ orders (« à produire »)
```

- `functions/checkout` : vérifie la configuration (grille, tuiles, cadre,
  fond, livraison), recalcule le prix à partir des tables, range la commande
  dans `pending_orders` et renvoie l'adresse de la page Stripe. N'accepte que
  les origines listées dans le secret `SITE_URL`.
- `functions/stripe-webhook` : vérifie la signature Stripe, puis à la
  confirmation du paiement recopie la commande dans `orders` avec le client,
  l'adresse et l'identifiant de session (`payment_ref`, unique : un événement
  reçu deux fois ne crée pas deux commandes). Un paiement en mode test est
  marqué « PAIEMENT DE TEST » dans la note admin.
- `pending_orders` n'est lisible que par le serveur ; les commandes jamais
  payées sont effacées à l'expiration de la session ou après 3 jours.

### Secrets des fonctions (Supabase → Edge Functions → Secrets)

| Secret | Valeur |
| --- | --- |
| `STRIPE_SECRET_KEY` | clé secrète Stripe (`sk_test_…` en test, puis `sk_live_…` ou une clé restreinte `rk_…`) |
| `STRIPE_WEBHOOK_SECRET` | secret de signature du webhook (`whsec_…`), affiché par Stripe à la création du webhook |
| `SITE_URL` | adresses du site autorisées, séparées par des virgules, ex. `https://gridlet.fr,http://192.168.0.41:8081` |

`SUPABASE_URL` et la clé service_role sont fournies automatiquement aux fonctions.
Aucune de ces clés ne va dans le dépôt ni dans le site.

### Webhook côté Stripe

Destination : `https://apmbevxzomxnvnxfcbjp.supabase.co/functions/v1/stripe-webhook`,
événements `checkout.session.completed`, `checkout.session.async_payment_succeeded`,
`checkout.session.expired`.

### Déploiement des fonctions

```sh
supabase functions deploy checkout stripe-webhook --project-ref apmbevxzomxnvnxfcbjp
```

(`supabase/config.toml` désactive la vérification JWT de ces deux fonctions :
le site les appelle avec la clé publishable et Stripe sans clé du tout ; elles
font leurs propres contrôles.)

Carte de test : `4242 4242 4242 4242`, date future, CVC quelconque.
