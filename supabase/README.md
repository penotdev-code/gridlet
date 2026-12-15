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
