import { mount } from 'svelte'
import '@fontsource/inter/400.css'
import '@fontsource/inter/600.css'
import '../app.css'
import Legal from './Legal.svelte'

mount(Legal, { target: document.getElementById('app') })
// Hash links (#cgv…) target content mounted after load: scroll once mounted.
if (location.hash) document.querySelector(location.hash)?.scrollIntoView()
