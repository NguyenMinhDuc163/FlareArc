// Copies build-time npm assets (fonts, xterm stylesheet) into public/. Run by `npm run build:assets`.
import { copyFileSync, mkdirSync } from 'node:fs';
const copy = (from, to) => { mkdirSync(to.slice(0, to.lastIndexOf('/')), { recursive: true }); copyFileSync(from, to); };
copy('node_modules/@xterm/xterm/css/xterm.css', 'public/vendor/xterm.css');
copy('node_modules/@fontsource-variable/host-grotesk/files/host-grotesk-latin-wght-normal.woff2', 'public/fonts/host-grotesk-latin-wght-normal.woff2');
copy('node_modules/@fontsource-variable/jetbrains-mono/files/jetbrains-mono-latin-wght-normal.woff2', 'public/fonts/jetbrains-mono-latin-wght-normal.woff2');
