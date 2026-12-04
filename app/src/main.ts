// Ponto de entrada das telas: fontes da suíte Eng, estilos e o tema salvo.
import '@fontsource/ibm-plex-sans/latin-400.css';
import '@fontsource/ibm-plex-sans/latin-500.css';
import '@fontsource/ibm-plex-sans/latin-600.css';
import '@fontsource/ibm-plex-mono/latin-400.css';
import '@fontsource/ibm-plex-mono/latin-500.css';
import './app.css';
import './tema.css';
import { mount } from 'svelte';
import App from './App.svelte';
import { temaEscuroSalvo } from '$lib/preferencias';

// Tema: o salvo; sem preferência, o grafite (como no Eng CRM)
document.documentElement.classList.toggle('dark', temaEscuroSalvo());

const app = mount(App, { target: document.getElementById('app')! });
// a tela estática do index.html (enquanto o JavaScript carrega) sai quando o app monta
document.getElementById('abertura')?.remove();
export default app;
