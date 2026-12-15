# Gridlet : image du site (configurateur) pour un serveur maison (ex. Dokploy
# sur Raspberry Pi 5, arm64) ou n'importe quel hôte Docker.
#
#   docker build -t gridlet .
#   docker run -p 8081:80 gridlet      → http://localhost:8081

# 1. Moteur Rust → WebAssembly
FROM rust:1-slim AS engine
# binaryen (wasm-opt) vient de Debian : wasm-pack le prend dans le PATH au lieu
# de le télécharger, et il existe pour arm64 comme pour x86_64.
RUN apt-get update && apt-get install -y --no-install-recommends binaryen \
 && rm -rf /var/lib/apt/lists/* \
 && rustup target add wasm32-unknown-unknown \
 && cargo install wasm-pack --locked
WORKDIR /src
COPY engine ./engine
RUN wasm-pack build engine --target web --out-dir /pkg --out-name gridlet_engine --release -- --no-default-features
# Page d'admin : moteur complet (fichiers d'atelier). Sans wasm-opt : la version
# de binaryen des dépôts Debian casse ce module plus gros.
RUN wasm-pack build engine --target web --out-dir /pkg-admin --out-name gridlet_atelier --release --no-opt

# 2. Front Svelte / Vite
FROM node:22-slim AS web
WORKDIR /src/web
COPY web/package.json web/package-lock.json ./
RUN npm ci
COPY web ./
COPY --from=engine /pkg ./src/engine/pkg
COPY --from=engine /pkg-admin ./src/admin/pkg
# Servi à la racine du domaine (et non sous /gridlet/ comme sur GitHub Pages).
RUN npx vite build --base /

# 3. Service statique
FROM nginx:1.27-alpine
COPY deploy/nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=web /src/web/dist /usr/share/nginx/html
EXPOSE 80
HEALTHCHECK CMD wget -q -O /dev/null http://127.0.0.1/ || exit 1
