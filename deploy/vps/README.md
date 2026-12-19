# Mise en production sur le VPS OVH (gridlet.fr)

Chaîne de déploiement : **push sur `main` → GitHub Actions → VPS**.

```
GitHub (main) ──► Actions : tests Rust ─► image Docker ─► ghcr.io/penotdev-code/gridlet:<commit>
                                                              │
                                                      SSH (utilisateur deploy)
                                                              ▼
VPS OVH : Traefik (/srv/proxy, HTTPS Let's Encrypt) ──► conteneur gridlet (/srv/gridlet)
```

- Workflow : [`.github/workflows/production.yml`](../../.github/workflows/production.yml)
- Proxy HTTPS partagé : [`proxy/compose.yml`](proxy/compose.yml) (servira aussi aux
  futurs sites, ex. sanabah.com, sans y toucher)
- Site : [`gridlet/compose.yml`](gridlet/compose.yml) (recopié à chaque déploiement)
- Préparation du serveur : [`setup.sh`](setup.sh)

Tant que la variable `PRODUCTION_ENABLED` n'est pas à `true`, le workflow teste
et construit l'image **sans rien déployer**.

## 1. DNS (chez le registrar de gridlet.fr)

| Type | Nom | Valeur |
| ---- | --- | ------ |
| A    | `gridlet.fr` (`@`) | IPv4 du VPS |
| A    | `www` | IPv4 du VPS |
| AAAA | `@` et `www` | IPv6 du VPS (facultatif) |

Supprimer les éventuels enregistrements A/AAAA « parking » existants. Let's
Encrypt ne délivre le certificat qu'une fois le DNS pointé sur le VPS.

## 2. Clé SSH de déploiement (sur le PC)

Une clé dédiée, utilisée uniquement par GitHub :

```powershell
ssh-keygen -t ed25519 -C gridlet-deploy -f $HOME\.ssh\gridlet_deploy -N '""'
```

- `gridlet_deploy.pub` (publique) → donnée à `setup.sh` sur le VPS ;
- `gridlet_deploy` (privée) → secret GitHub `VPS_SSH_KEY`, puis on peut la
  garder en lieu sûr.

## 3. Préparer le VPS (une seule fois)

Connecté au VPS avec l'utilisateur fourni par OVH (`ubuntu`) :

```bash
git clone https://github.com/penotdev-code/gridlet.git
cd gridlet
sudo bash deploy/vps/setup.sh "$(cat gridlet_deploy.pub)" votre@email.fr
```

(ou coller directement le contenu de la clé publique entre guillemets.)

Le script installe Docker, active le pare-feu (22/80/443) et les mises à jour
de sécurité automatiques, crée l'utilisateur `deploy`, puis démarre Traefik.

Empreinte du serveur, à lancer **depuis le PC** :

```bash
ssh-keyscan -t ed25519 <IP_DU_VPS>          # port 22
ssh-keyscan -t ed25519 -p <PORT> <IP_DU_VPS> # autre port
```

## 4. Secrets et variable GitHub

Dans le dépôt : **Settings → Environments → New environment** `production`,
puis dans cet environnement :

| Secret | Contenu |
| ------ | ------- |
| `VPS_HOST` | IP (ou nom) du VPS |
| `VPS_USER` | `deploy` |
| `VPS_SSH_KEY` | contenu complet de la clé **privée** `gridlet_deploy` (lignes BEGIN/END comprises) |
| `VPS_SSH_KNOWN_HOSTS` | ligne(s) renvoyée(s) par `ssh-keyscan` |
| `VPS_PORT` | facultatif, si SSH n'écoute pas sur 22 |

Puis **Settings → Secrets and variables → Actions → Variables** :
`PRODUCTION_ENABLED` = `true`.

Conseillé : dans l'environnement `production`, « Deployment branches » limité
à `main` (et « Required reviewers » si l'on veut valider chaque mise en ligne).

Aucun autre secret n'est nécessaire : la publication et le téléchargement de
l'image utilisent le jeton temporaire `GITHUB_TOKEN` du workflow. Les clés
Supabase du site sont publiques (`web/.env`). La clé secrète Stripe, quand
elle arrivera, ne devra **jamais** être dans le front ni dans ce dépôt.

## 5. Déployer

- Automatique : chaque push / fusion sur `main`.
- Manuel : onglet **Actions → Production (gridlet.fr) → Run workflow**.
- Retour arrière : même bouton, en donnant dans « image_tag » le SHA complet
  d'un commit déjà déployé (liste des images :
  `https://github.com/penotdev-code/gridlet/pkgs/container/gridlet`).

Le workflow vérifie à la fin que `https://gridlet.fr/` répond.

## Sur le serveur

```bash
cd /srv/gridlet && docker compose ps          # état du site
docker compose logs -f                         # journaux nginx
cd /srv/proxy && docker compose logs traefik   # certificats, routage
```

## Durcissement SSH (après un premier déploiement réussi)

Une fois la connexion par clé vérifiée pour `ubuntu` **et** `deploy`, dans
`/etc/ssh/sshd_config.d/90-gridlet.conf` :

```
PasswordAuthentication no
PermitRootLogin no
```

puis `sudo systemctl reload ssh`. Garder une session ouverte pendant le test.

> L'utilisateur `deploy` fait partie du groupe `docker`, ce qui équivaut à un
> accès administrateur : sa clé privée ne doit exister que dans les secrets
> GitHub (et éventuellement une copie de secours hors ligne).
