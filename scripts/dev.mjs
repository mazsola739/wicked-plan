// `bun run dev`: the game server (crates/server, port 8787) and the page (Vite, port 5173) together.
// The page passes /api and /ws through to the server (apps/web/vite.config.ts). Ctrl+C stops both.

const server = Bun.spawn(['cargo', 'run', '--release', '--manifest-path', 'crates/Cargo.toml', '-p', 'wp-server'], {
  stdio: ['inherit', 'inherit', 'inherit'],
});
const page = Bun.spawn(['bun', 'run', '--filter', '@wicked-plan/web', 'dev'], { stdio: ['inherit', 'inherit', 'inherit'] });

const stop = () => {
  server.kill();
  page.kill();
};
process.on('SIGINT', stop);
process.on('SIGTERM', stop);
// When one of them stops, the other goes too.
await Promise.race([server.exited, page.exited]);
stop();
