import { mount } from 'svelte'
// Self-hosted fonts (no request to Google): interface + the four engraving fonts.
import '@fontsource/inter/400.css'
import '@fontsource/inter/500.css'
import '@fontsource/inter/600.css'
import '@fontsource/space-grotesk/600.css'
import '@fontsource/space-grotesk/700.css'
import '@fontsource/poppins/600.css'
import '@fontsource/fraunces/600.css'
import '@fontsource/space-mono/700.css'
import '@fontsource/caveat/700.css'
import './app.css'
import App from './App.svelte'
import { loadCatalog } from './lib/catalog.js'

// Prices and availability come from the admin page (Supabase); built-in
// values are used if it cannot be reached within a few seconds.
loadCatalog().then(() => mount(App, { target: document.getElementById('app') }))
