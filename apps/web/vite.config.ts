import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

// Relative base so the build works from any path: https://mazsola739.github.io/wicked-plan/ on GitHub Pages.
// The tunnel (bun run tunnel) serves the dev server on a trycloudflare.com address.
// The games run on the server (crates/server, port 8787): its API and WebSocket are passed through,
// so the page, the phone and the tunnel all reach it at the page's own address.
const server = {
  '/api': 'http://127.0.0.1:8787',
  '/ws': { target: 'ws://127.0.0.1:8787', ws: true },
};

export default defineConfig({
  base: './',
  plugins: [react()],
  server: {
    port: 5173,
    allowedHosts: ['.trycloudflare.com'],
    proxy: server,
  },
  preview: { proxy: server },
});
