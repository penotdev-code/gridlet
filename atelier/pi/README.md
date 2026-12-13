# Lanceur de découpe sur le Raspberry Pi

Page web (port 8080) pour envoyer un G-code à la laser GRBL depuis le Pi qui
lui est branché, sans casser VirtualHere (utilisé avec LightBurn depuis le PC).

- Pendant un travail, VirtualHere est arrêté puis toujours relancé à la fin
  (même commande que `/etc/rc.local`). Le lancement est refusé si un client
  VirtualHere est connecté.
- Code d'accès (hash PBKDF2 dans `code.json`) pour Lancer, Envoyer, Supprimer.
  Pause, Reprendre et Arrêt d'urgence restent sans code.
- Case « Quelqu'un est présent à côté de la machine » obligatoire pour lancer.

## Installation (déjà faite sur le Pi de l'atelier)

```bash
mkdir -p ~/gridlet-atelier/inbox
cp atelier.py ~/gridlet-atelier/
sudo cp gridlet-atelier.service /etc/systemd/system/
sudo systemctl daemon-reload && sudo systemctl enable --now gridlet-atelier
ssh -t pi@<ip> "python3 gridlet-atelier/atelier.py --definir-code"   # choisir le code
```

Envoyer un fichier sans la page : `scp fichier.gcode pi@<ip>:gridlet-atelier/inbox/`

## Désinstaller

```bash
sudo systemctl disable --now gridlet-atelier
sudo rm /etc/systemd/system/gridlet-atelier.service && sudo systemctl daemon-reload
rm -rf ~/gridlet-atelier
```
