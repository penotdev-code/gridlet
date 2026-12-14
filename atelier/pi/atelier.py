#!/usr/bin/env python3
"""Gridlet atelier : petite page web pour envoyer un G-code a la laser (GRBL)
depuis le Raspberry Pi, en mettant VirtualHere de cote le temps du travail.

Bibliotheque standard + python3-serial uniquement.
"""
import getpass
import hashlib
import hmac
import json
import os
import re
import secrets
import subprocess
import sys
import threading
import time
from collections import deque
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import unquote

import serial  # python3-serial

BASE = os.path.dirname(os.path.abspath(__file__))
INBOX = os.path.join(BASE, "inbox")
PORT_HTTP = 8080
SERIAL_DEV = "/dev/ttyUSB0"
BAUD = 115200
RX_BUFFER = 127            # taille du buffer de reception GRBL
EXTS = (".gcode", ".nc", ".gc")
MAX_UPLOAD = 50 * 1024 * 1024
NAME_RE = re.compile(r"^[A-Za-z0-9._ -]{1,120}$")

# Commande exacte de /etc/rc.local (lancee depuis /)
VH_START = ["sudo", "-n", "/home/pi/Downloads/vhusbdarm", "-b"]
VH_START_CWD = "/"
VH_STOP = ["sudo", "-n", "pkill", "-x", "vhusbdarm"]
VH_PORT = 7575

CODE_FILE = os.path.join(BASE, "code.json")
CODE_ITER = 200000
MAX_FAILS = 5
LOCK_SECONDS = 300
SET_CODE_CMD = "python3 /home/pi/gridlet-atelier/atelier.py --definir-code"

log = deque(maxlen=50)
lock = threading.Lock()
job = None  # instance de Job en cours (ou terminee)


def journal(msg):
    line = "%s  %s" % (datetime.now().strftime("%H:%M:%S"), msg)
    with lock:
        log.append(line)
    print(line, flush=True)


# ---------------------------------------------------------------- code d'acces
auth = {"fails": 0, "until": 0.0}
auth_lock = threading.Lock()


def _hash(code, salt):
    return hashlib.pbkdf2_hmac("sha256", code.encode("utf-8"), salt, CODE_ITER)


def load_code():
    try:
        with open(CODE_FILE) as f:
            d = json.load(f)
        return bytes.fromhex(d["salt"]), bytes.fromhex(d["hash"])
    except (OSError, ValueError, KeyError):
        return None


def code_defined():
    return load_code() is not None


def check_code(code):
    """Renvoie None si le code est bon, sinon un message d'erreur."""
    stored = load_code()
    if not stored:
        return "Aucun code d'acces defini (" + SET_CODE_CMD + ")"
    with auth_lock:
        now = time.time()
        if now < auth["until"]:
            return "Trop d'erreurs : reessaie dans %d s" % int(auth["until"] - now)
        ok = isinstance(code, str) and code != "" and \
            hmac.compare_digest(_hash(code, stored[0]), stored[1])
        if ok:
            auth["fails"] = 0
            return None
        auth["fails"] += 1
        if auth["fails"] >= MAX_FAILS:
            auth["fails"] = 0
            auth["until"] = now + LOCK_SECONDS
            journal("Code faux %d fois : blocage %d min" % (MAX_FAILS, LOCK_SECONDS // 60))
            return "Code faux : bloque pendant %d minutes" % (LOCK_SECONDS // 60)
        return "Code faux"


def set_code_cli():
    c1 = getpass.getpass("Nouveau code d'acces : ")
    if len(c1) < 4:
        print("Code trop court (4 caracteres minimum).")
        return 1
    c2 = getpass.getpass("Confirme le code : ")
    if c1 != c2:
        print("Les deux codes sont differents, rien n'a change.")
        return 1
    salt = secrets.token_bytes(16)
    tmp = CODE_FILE + ".tmp"
    fd = os.open(tmp, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "w") as f:
        json.dump({"salt": salt.hex(), "hash": _hash(c1, salt).hex(),
                   "iter": CODE_ITER}, f)
    os.chmod(tmp, 0o600)
    os.replace(tmp, CODE_FILE)
    print("Code enregistre (hash sale) dans " + CODE_FILE)
    return 0


# ---------------------------------------------------------------- VirtualHere
def vh_running():
    return subprocess.run(["pgrep", "-x", "vhusbdarm"],
                          stdout=subprocess.DEVNULL).returncode == 0


def vh_clients():
    """Connexions TCP etablies sur le port VirtualHere."""
    out = subprocess.run(
        ["ss", "-Htn", "state", "established", "( sport = :%d )" % VH_PORT],
        stdout=subprocess.PIPE, universal_newlines=True).stdout
    clients = []
    for ln in out.splitlines():
        parts = ln.split()
        if len(parts) >= 4:
            clients.append(parts[-1])
    return clients


def vh_stop():
    journal("Arret de VirtualHere")
    subprocess.run(VH_STOP)
    for _ in range(50):
        if not vh_running():
            return
        time.sleep(0.1)
    raise RuntimeError("VirtualHere ne s'arrete pas")


# Le convertisseur USB-serie de la laser (CH340). VirtualHere detache le pilote
# ch341 de son interface au demarrage et le noyau ne le rattache pas quand
# VirtualHere s'arrete : on le fait a la main via sysfs.
USB_IDS = {("1a86", "7523")}
USB_DEVICES = "/sys/bus/usb/devices"
CH341_DRIVER = "/sys/bus/usb/drivers/ch341"


def serial_ifaces():
    """Interfaces USB (ex. 1-1.3:1.0) du convertisseur de la laser."""
    found = []
    try:
        names = sorted(os.listdir(USB_DEVICES))
    except OSError:
        return found
    for name in names:
        if ":" not in name:
            continue
        dev = os.path.join(USB_DEVICES, name.split(":", 1)[0])
        try:
            with open(os.path.join(dev, "idVendor")) as f:
                vid = f.read().strip()
            with open(os.path.join(dev, "idProduct")) as f:
                pid = f.read().strip()
        except OSError:
            continue
        if (vid, pid) in USB_IDS:
            found.append(name)
    return found


def sysfs_write(path, value):
    subprocess.run(["sudo", "-n", "tee", path], input=value.encode(),
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def bind_serial():
    for iface in serial_ifaces():
        if not os.path.exists(os.path.join(USB_DEVICES, iface, "driver")):
            journal("Rattachement du pilote ch341 a " + iface)
            sysfs_write(os.path.join(CH341_DRIVER, "bind"), iface)


def vh_start():
    if vh_running():
        journal("VirtualHere tourne deja")
        return
    journal("Relance de VirtualHere : " + " ".join(VH_START[2:]))
    subprocess.run(VH_START, cwd=VH_START_CWD)
    for _ in range(50):
        if vh_running():
            journal("VirtualHere relance")
            return
        time.sleep(0.1)
    journal("ATTENTION : VirtualHere ne semble pas relance")


# ---------------------------------------------------------------- G-code
def clean(line):
    line = re.sub(r"\(.*?\)", "", line)
    line = line.split(";", 1)[0]
    return re.sub(r"\s+", "", line).upper()


def load_gcode(path):
    lines = []
    with open(path, "r", errors="replace") as f:
        for raw in f:
            c = clean(raw)
            if not c:
                continue
            if len(c) + 1 > RX_BUFFER:
                raise ValueError("ligne trop longue : " + c[:40])
            lines.append(c)
    return lines


class Abort(Exception):
    pass


class Job(threading.Thread):
    def __init__(self, name):
        super().__init__(daemon=True)
        self.name_file = name
        self.total = 0
        self.sent = 0
        self.acked = 0
        self.state = "preparation"
        self.grbl = ""
        self.done = False
        self.error = None
        self.abort = threading.Event()
        self.ser = None
        self.wlock = threading.Lock()
        self.pending = deque()      # longueurs des lignes en attente d'un ok
        self.cond = threading.Condition()

    # -- serie
    def write(self, data):
        with self.wlock:
            if self.ser:
                self.ser.write(data)

    def realtime(self, b):
        self.write(b)

    def reader(self):
        while self.ser and not self.done:
            try:
                raw = self.ser.readline()
            except Exception:
                break
            if not raw:
                continue
            txt = raw.decode("ascii", "replace").strip()
            if not txt:
                continue
            if txt.startswith("<"):
                self.grbl = txt
            elif txt == "ok" or txt.startswith("error:"):
                with self.cond:
                    if self.pending:
                        self.pending.popleft()
                    self.acked += 1
                    self.cond.notify_all()
                if txt.startswith("error:"):
                    journal("GRBL " + txt)
                    self.fail("GRBL a repondu " + txt)
            elif txt.startswith("ALARM:"):
                journal("GRBL " + txt)
                self.fail("GRBL " + txt)
            else:
                journal("GRBL : " + txt)

    def poller(self):
        while not self.done:
            self.realtime(b"?")
            time.sleep(0.5)

    def fail(self, msg):
        if not self.error:
            self.error = msg
        self.abort.set()
        with self.cond:
            self.cond.notify_all()

    # -- etapes
    def wait_port(self):
        for i in range(150):
            if os.path.exists(SERIAL_DEV):
                return
            if i == 5:
                subprocess.run(["sudo", "-n", "modprobe", "ch341"])
                bind_serial()
            if i == 50:
                bind_serial()
            time.sleep(0.1)
        raise RuntimeError(SERIAL_DEV + " n'apparait pas")

    def send_line(self, line):
        data = (line + "\n").encode("ascii", "replace")
        with self.cond:
            while sum(self.pending) + len(data) > RX_BUFFER:
                if self.abort.is_set():
                    raise Abort()
                self.cond.wait(0.5)
            if self.abort.is_set():
                raise Abort()
            self.pending.append(len(data))
        self.write(data)
        self.sent += 1

    def drain(self, timeout=None):
        t0 = time.time()
        with self.cond:
            while self.pending:
                if self.abort.is_set():
                    raise Abort()
                if timeout and time.time() - t0 > timeout:
                    raise RuntimeError("pas de reponse de GRBL")
                self.cond.wait(0.5)

    def run(self):
        stopped_vh = False
        try:
            lines = load_gcode(os.path.join(INBOX, self.name_file))
            self.total = len(lines)
            journal("Travail %s : %d lignes" % (self.name_file, self.total))
            vh_stop()
            stopped_vh = True
            self.state = "attente du port"
            self.wait_port()
            self.ser = serial.Serial(SERIAL_DEV, BAUD, timeout=0.2)
            self.state = "reveil GRBL"
            self.ser.write(b"\r\n\r\n")
            time.sleep(2)
            self.ser.reset_input_buffer()
            threading.Thread(target=self.reader, daemon=True).start()
            threading.Thread(target=self.poller, daemon=True).start()
            time.sleep(1.0)
            if not self.grbl:
                raise RuntimeError("GRBL ne repond pas a '?'")
            journal("Etat GRBL : " + self.grbl)
            if self.grbl.startswith("<Alarm"):
                journal("GRBL en alarme : deverrouillage $X")
                self.send_line("$X")
                self.drain(timeout=5)
            self.state = "en cours"
            for line in lines:
                self.send_line(line)
            self.drain()
            # attendre la fin reelle des mouvements
            while not self.grbl.startswith("<Idle"):
                if self.abort.is_set():
                    raise Abort()
                time.sleep(0.3)
            self.state = "termine"
            journal("Travail termine")
        except Abort:
            self.state = "interrompu"
            journal("Travail interrompu : %s" % (self.error or "arret"))
        except Exception as e:
            self.error = self.error or str(e)
            self.state = "erreur"
            journal("ERREUR : " + self.error)
        finally:
            try:
                if self.ser:
                    self.write(b"M5\n")
                    time.sleep(0.3)
            except Exception:
                pass
            self.done = True
            try:
                if self.ser:
                    self.ser.close()
            except Exception:
                pass
            self.ser = None
            if stopped_vh or not vh_running():
                vh_start()

    def estop(self):
        journal("ARRET D'URGENCE")
        self.error = self.error or "arret d'urgence"
        self.abort.set()
        try:
            self.realtime(b"!")
            time.sleep(0.1)
            self.realtime(b"\x18")
            time.sleep(0.5)
            self.write(b"M5\n")
        except Exception:
            pass
        with self.cond:
            self.pending.clear()
            self.cond.notify_all()

    def info(self):
        pct = round(100.0 * self.acked / self.total, 1) if self.total else 0
        return {"file": self.name_file, "state": self.state, "sent": self.sent,
                "acked": self.acked, "total": self.total,
                "pct": min(pct, 100), "grbl": self.grbl,
                "error": self.error, "done": self.done}


# ---------------------------------------------------------------- web
def list_files():
    out = []
    for n in sorted(os.listdir(INBOX)):
        p = os.path.join(INBOX, n)
        if os.path.isfile(p) and n.lower().endswith(EXTS):
            st = os.stat(p)
            out.append({"name": n, "size": st.st_size,
                        "date": datetime.fromtimestamp(st.st_mtime)
                        .strftime("%d/%m/%Y %H:%M")})
    return out


def valid_name(n):
    n = os.path.basename(n or "")
    if not NAME_RE.match(n) or not n.lower().endswith(EXTS) or n.startswith("."):
        return None
    return n


def running():
    return job is not None and not job.done


PAGE = r"""<!DOCTYPE html>
<html lang="fr"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Atelier laser</title>
<style>
body{font-family:system-ui,sans-serif;max-width:900px;margin:1rem auto;padding:0 1rem;color:#222}
h1{font-size:1.4rem}table{width:100%;border-collapse:collapse}
td,th{padding:.4rem;border-bottom:1px solid #ddd;text-align:left}
button{padding:.4rem .8rem;border-radius:6px;border:1px solid #888;background:#f4f4f4;cursor:pointer}
button:disabled{opacity:.4;cursor:not-allowed}
#estop{background:#c00;color:#fff;font-weight:bold;font-size:1.2rem;padding:.8rem 1.4rem;border:none}
.box{border:1px solid #ccc;border-radius:8px;padding:1rem;margin:1rem 0}
progress{width:100%;height:1.2rem}pre{background:#111;color:#ddd;padding:.6rem;font-size:.8rem;max-height:20rem;overflow:auto}
.warn{color:#b00}
</style></head><body>
<h1>Atelier laser</h1>
<div class="box warn" id="nocode" hidden>
 <b>Définissez un code d'accès</b> : sur le Pi, tapez <code id="codecmd"></code>
 (depuis le PC : <code>ssh -t pi@192.168.0.18 "python3 gridlet-atelier/atelier.py --definir-code"</code>).
 Lancer, Envoyer et Supprimer sont refusés tant qu'aucun code n'est défini.
</div>
<div class="box">
 <p><label>Code d'accès : <input type="password" id="code" autocomplete="current-password"></label>
 <small>(demandé pour Lancer, Envoyer et Supprimer — pas pour Pause / Reprendre / Arrêt d'urgence)</small></p>
 <label><input type="checkbox" id="present"> <b>Quelqu'un est présent à côté de la machine</b></label>
 <div id="vh"></div>
</div>
<div class="box" id="jobbox" hidden>
 <div><b id="jfile"></b> : <span id="jstate"></span></div>
 <progress id="jprog" max="100" value="0"></progress>
 <div id="jcount"></div><div id="jgrbl"></div><div id="jerr" class="warn"></div>
 <p><button id="pause">Pause</button> <button id="resume">Reprendre</button>
 <button id="estop">ARRÊT D'URGENCE</button></p>
</div>
<div class="box">
 <h2>Fichiers</h2>
 <p><input type="file" id="up" accept=".gcode,.nc,.gc"> <button id="upbtn">Envoyer</button></p>
 <table><thead><tr><th>Nom</th><th>Taille</th><th>Date</th><th></th></tr></thead><tbody id="files"></tbody></table>
</div>
<h2>Journal</h2><pre id="log"></pre>
<script>
const $=id=>document.getElementById(id);
let S={files:[],running:false};
async function api(p,b){const r=await fetch(p,{method:b===undefined?'GET':'POST',
 headers:{'Content-Type':'application/json'},body:b===undefined?undefined:JSON.stringify(b)});
 const j=await r.json();if(!r.ok)alert(j.error||'Erreur');return j}
function fmt(n){return n>1048576?(n/1048576).toFixed(1)+' Mo':(n/1024).toFixed(1)+' ko'}
function render(){
 const tb=$('files');tb.innerHTML='';
 for(const f of S.files){const tr=document.createElement('tr');
  tr.innerHTML='<td></td><td>'+fmt(f.size)+'</td><td>'+f.date+'</td><td></td>';
  tr.children[0].textContent=f.name;
  const go=document.createElement('button');go.textContent='Lancer';
  go.disabled=!$('present').checked||S.running||!S.code_defined;
  go.onclick=()=>{if(confirm('Lancer '+f.name+' ?'))api('/api/start',{name:f.name,present:$('present').checked,code:$('code').value}).then(refresh)};
  const del=document.createElement('button');del.textContent='Supprimer';
  del.disabled=!S.code_defined||(S.running&&S.job&&S.job.file===f.name);
  del.onclick=()=>{if(confirm('Supprimer '+f.name+' ?'))api('/api/delete',{name:f.name,code:$('code').value}).then(refresh)};
  tr.children[3].append(go,' ',del);tb.append(tr)}
 const j=S.job;$('jobbox').hidden=!j;
 if(j){$('jfile').textContent=j.file;$('jstate').textContent=j.state;$('jprog').value=j.pct;
  $('jcount').textContent=j.acked+' / '+j.total+' lignes ('+j.pct+' %)';
  $('jgrbl').textContent='GRBL : '+(j.grbl||'—');$('jerr').textContent=j.error||'';
  for(const b of ['pause','resume','estop'])$(b).disabled=!S.running}
 $('vh').textContent='VirtualHere : '+(S.vh_running?'actif':'arrêté')+
  (S.vh_clients.length?' — client connecté : '+S.vh_clients.join(', ')+' (déconnecte-le avant de lancer)':'');
 $('nocode').hidden=S.code_defined;$('codecmd').textContent=S.code_cmd;
 $('upbtn').disabled=!S.code_defined;
 $('log').textContent=S.log.join('\n');
}
async function refresh(){try{S=await api('/api/state');render()}catch(e){}}
$('present').onchange=render;
$('pause').onclick=()=>api('/api/pause',{});$('resume').onclick=()=>api('/api/resume',{});
$('estop').onclick=()=>api('/api/estop',{});
$('upbtn').onclick=async()=>{const f=$('up').files[0];if(!f)return;
 const r=await fetch('/api/upload',{method:'POST',headers:{'X-Filename':encodeURIComponent(f.name),'X-Code':encodeURIComponent($('code').value)},body:f});
 const j=await r.json();if(!r.ok)alert(j.error);$('up').value='';refresh()};
refresh();setInterval(refresh,500);
</script></body></html>"""


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def reply(self, code, obj=None, html=None):
        body = html.encode() if html is not None else json.dumps(obj).encode()
        self.send_response(code)
        self.send_header("Content-Type", "text/html; charset=utf-8" if html is not None
                         else "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path == "/":
            return self.reply(200, html=PAGE)
        if self.path == "/api/state":
            with lock:
                lg = list(log)
            return self.reply(200, {
                "files": list_files(), "running": running(),
                "code_defined": code_defined(), "code_cmd": SET_CODE_CMD,
                "job": job.info() if job else None,
                "vh_running": vh_running(), "vh_clients": vh_clients(), "log": lg})
        self.reply(404, {"error": "introuvable"})

    def body_json(self):
        n = int(self.headers.get("Content-Length") or 0)
        try:
            return json.loads(self.rfile.read(n) or b"{}")
        except ValueError:
            return {}

    def do_POST(self):
        global job
        p = self.path
        if p == "/api/upload":
            err = check_code(unquote(self.headers.get("X-Code", "")))
            if err:
                self.close_connection = True
                return self.reply(403, {"error": err})
            name = valid_name(unquote(self.headers.get("X-Filename", "")))
            n = int(self.headers.get("Content-Length") or 0)
            if not name:
                return self.reply(400, {"error": "Nom invalide (.gcode, .nc ou .gc)"})
            if n <= 0 or n > MAX_UPLOAD:
                return self.reply(400, {"error": "Taille invalide"})
            if running() and job.name_file == name:
                return self.reply(409, {"error": "Fichier en cours d'utilisation"})
            data = self.rfile.read(n)
            tmp = os.path.join(INBOX, "." + name + ".part")
            with open(tmp, "wb") as f:
                f.write(data)
            os.replace(tmp, os.path.join(INBOX, name))
            journal("Fichier recu : %s (%d octets)" % (name, n))
            return self.reply(200, {"ok": True})
        d = self.body_json()
        if p in ("/api/delete", "/api/start"):
            err = check_code(d.get("code"))
            if err:
                return self.reply(403, {"error": err})
        if p == "/api/delete":
            name = valid_name(d.get("name"))
            if not name or not os.path.isfile(os.path.join(INBOX, name)):
                return self.reply(404, {"error": "Fichier introuvable"})
            if running() and job.name_file == name:
                return self.reply(409, {"error": "Fichier en cours d'utilisation"})
            os.remove(os.path.join(INBOX, name))
            journal("Fichier supprime : " + name)
            return self.reply(200, {"ok": True})
        if p == "/api/start":
            if d.get("present") is not True:
                return self.reply(400, {"error": "Coche la case de presence"})
            name = valid_name(d.get("name"))
            if not name or not os.path.isfile(os.path.join(INBOX, name)):
                return self.reply(404, {"error": "Fichier introuvable"})
            with lock:
                if running():
                    return self.reply(409, {"error": "Un travail est deja en cours"})
                cl = vh_clients()
                if cl:
                    return self.reply(409, {"error": "Client VirtualHere connecte (%s) : "
                                            "deconnecte-le d'abord" % ", ".join(cl)})
                job = Job(name)
                job.start()
            return self.reply(200, {"ok": True})
        if p in ("/api/pause", "/api/resume", "/api/estop"):
            if not running():
                return self.reply(409, {"error": "Aucun travail en cours"})
            if p == "/api/pause":
                job.realtime(b"!")
                journal("Pause")
            elif p == "/api/resume":
                job.realtime(b"~")
                journal("Reprise")
            else:
                job.estop()
            return self.reply(200, {"ok": True})
        self.reply(404, {"error": "introuvable"})


def main():
    if "--definir-code" in sys.argv[1:]:
        sys.exit(set_code_cli())
    os.makedirs(INBOX, exist_ok=True)
    journal("Atelier demarre sur le port %d" % PORT_HTTP)
    ThreadingHTTPServer(("0.0.0.0", PORT_HTTP), H).serve_forever()


if __name__ == "__main__":
    main()
