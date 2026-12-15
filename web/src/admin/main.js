import { mount } from 'svelte'
import '@fontsource/inter/400.css'
import '@fontsource/inter/500.css'
import '@fontsource/inter/600.css'
import '@fontsource/space-grotesk/600.css'
import '../app.css'
import './admin.css'
import Admin from './Admin.svelte'

export default mount(Admin, { target: document.getElementById('admin') })
