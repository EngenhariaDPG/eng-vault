import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { fileURLToPath } from 'node:url';

// As telas do EngVault: mesmo conjunto do Eng CRM/ERP (Svelte 5 + Tailwind 4 + IBM Plex).
// Porta 5174 para não brigar com o Eng CRM (5173) se os dois estiverem em desenvolvimento.
export default defineConfig({
  plugins: [svelte(), tailwindcss()],
  // `$lib/...` = o que é comum às telas (api, tipos, formato, componentes de ui)
  resolve: { alias: { $lib: fileURLToPath(new URL('./src/lib', import.meta.url)) } },
  clearScreen: false,
  server: { port: 5174, strictPort: true },
  build: { target: 'es2021', outDir: 'dist', emptyOutDir: true },
});
