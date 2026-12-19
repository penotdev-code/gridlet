#!/usr/bin/env bash
# Préparation, une seule fois, du VPS de production (Ubuntu 24.04 neuf).
#
# À lancer en root sur le VPS, depuis une copie du dépôt :
#   sudo bash deploy/vps/setup.sh "ssh-ed25519 AAAA... gridlet-deploy" vous@exemple.fr
#
#   1er argument : clé PUBLIQUE de déploiement (celle dont la clé privée ira
#                  dans le secret GitHub VPS_SSH_KEY).
#   2e argument  : e-mail pour Let's Encrypt (facultatif).
#
# Ce que fait le script (relançable sans risque) :
#   - mises à jour de sécurité automatiques, pare-feu (22, 80, 443) ;
#   - Docker Engine + plugin compose depuis le dépôt officiel Docker ;
#   - utilisateur « deploy » (sans mot de passe, connexion par clé uniquement)
#     autorisé à piloter Docker ;
#   - /srv/proxy (Traefik + certificats HTTPS) démarré, /srv/gridlet prêt.
# Il ne touche pas à la configuration SSH existante (pas de risque de se
# fermer la porte) : voir deploy/vps/README.md pour la durcir ensuite.
set -euo pipefail

DEPLOY_KEY="${1:-}"
ACME_EMAIL="${2:-}"
DEPLOY_USER=deploy
HERE="$(cd "$(dirname "$0")" && pwd)"

if [[ $EUID -ne 0 ]]; then echo "À lancer en root (sudo)." >&2; exit 1; fi
if [[ -z "$DEPLOY_KEY" ]]; then echo "Donner la clé publique de déploiement en 1er argument." >&2; exit 1; fi
case "$DEPLOY_KEY" in ssh-ed25519\ *|ssh-rsa\ *|ecdsa-sha2-*) ;; *) echo "Ce n'est pas une clé publique SSH." >&2; exit 1;; esac

export DEBIAN_FRONTEND=noninteractive

echo "==> Paquets de base et mises à jour automatiques"
apt-get update -q
apt-get install -y -q ca-certificates curl ufw unattended-upgrades
dpkg-reconfigure -f noninteractive unattended-upgrades

echo "==> Docker"
if ! command -v docker >/dev/null; then
  install -m 0755 -d /etc/apt/keyrings
  curl -fsSL https://download.docker.com/linux/ubuntu/gpg -o /etc/apt/keyrings/docker.asc
  chmod a+r /etc/apt/keyrings/docker.asc
  . /etc/os-release
  echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/docker.asc] https://download.docker.com/linux/ubuntu ${VERSION_CODENAME} stable" \
    > /etc/apt/sources.list.d/docker.list
  apt-get update -q
  apt-get install -y -q docker-ce docker-ce-cli containerd.io docker-buildx-plugin docker-compose-plugin
fi
systemctl enable --now docker
# Logs Docker bornés pour ne pas remplir le disque.
if [[ ! -f /etc/docker/daemon.json ]]; then
  echo '{ "log-driver": "json-file", "log-opts": { "max-size": "10m", "max-file": "3" } }' > /etc/docker/daemon.json
  systemctl restart docker
fi

echo "==> Pare-feu"
ufw allow OpenSSH
ufw allow 80/tcp
ufw allow 443/tcp
ufw --force enable

echo "==> Utilisateur $DEPLOY_USER"
if ! id "$DEPLOY_USER" >/dev/null 2>&1; then
  adduser --disabled-password --gecos "" "$DEPLOY_USER"
fi
usermod -aG docker "$DEPLOY_USER"
install -d -m 700 -o "$DEPLOY_USER" -g "$DEPLOY_USER" "/home/$DEPLOY_USER/.ssh"
AUTH="/home/$DEPLOY_USER/.ssh/authorized_keys"
touch "$AUTH"
grep -qxF "$DEPLOY_KEY" "$AUTH" || echo "$DEPLOY_KEY" >> "$AUTH"
chown "$DEPLOY_USER:$DEPLOY_USER" "$AUTH"; chmod 600 "$AUTH"

echo "==> Proxy HTTPS (/srv/proxy)"
install -d -m 755 -o "$DEPLOY_USER" -g "$DEPLOY_USER" /srv/proxy /srv/gridlet
install -d -m 700 /srv/proxy/letsencrypt
install -m 644 "$HERE/proxy/compose.yml" /srv/proxy/compose.yml
if [[ -n "$ACME_EMAIL" ]]; then
  echo "ACME_EMAIL=$ACME_EMAIL" > /srv/proxy/.env
  chmod 600 /srv/proxy/.env
fi
(cd /srv/proxy && docker compose up -d)

echo
echo "Terminé. Empreinte du serveur à mettre dans le secret GitHub VPS_SSH_KNOWN_HOSTS :"
echo "  (sur votre PC) ssh-keyscan -t ed25519 <IP_DU_VPS>"
echo "Le premier déploiement depuis GitHub Actions remplira /srv/gridlet."
