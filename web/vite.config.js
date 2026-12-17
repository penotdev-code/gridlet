import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import { resolve } from 'node:path'

// Served at https://<user>.github.io/gridlet/ in production, root in dev.
export default defineConfig(({ command }) => ({
  base: command === 'build' ? '/gridlet/' : '/',
  plugins: [svelte()],
  build: {
    // Three pages: the configurator, the legal pages (infos/) and the admin page (admin/).
    rollupOptions: {
      input: {
        main: resolve(import.meta.dirname, 'index.html'),
        admin: resolve(import.meta.dirname, 'admin/index.html'),
        infos: resolve(import.meta.dirname, 'infos/index.html'),
      },
    },
  },
  // The engine runs in a module Web Worker (src/engine/worker.js).
  worker: { format: 'es' },
  server: {
    port: 5173,
    fs: {
      // Allow importing the wasm-pack output that lives under src/engine/pkg.
      allow: ['..'],
    },
  },
}))
