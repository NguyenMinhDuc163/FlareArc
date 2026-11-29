// Copies build-time npm assets (fonts, xterm stylesheet) into public/. Run by `npm run build:assets`.
import { copyFileSync, mkdirSync } from 'node:fs';
const copy = (from, to) => { mkdirSync(to.slice(0, to.lastIndexOf('/')), { recursive: true }); copyFileSync(from, to); };
copy('node_modules/@xterm/xterm/css/xterm.css', 'public/vendor/xterm.css');
copy('node_modules/@fontsource-variable/host-grotesk/files/host-grotesk-latin-wght-normal.woff2', 'public/fonts/host-grotesk-latin-wght-normal.woff2');
copy('node_modules/@fontsource-variable/jetbrains-mono/files/jetbrains-mono-latin-wght-normal.woff2', 'public/fonts/jetbrains-mono-latin-wght-normal.woff2');
// Vietnamese needs more than the Latin subset: Host Grotesk ships no Vietnamese glyphs, so Inter
// (Latin, Latin Extended, Vietnamese) is the Vietnamese UI face and the glyph fallback for English.
// JetBrains Mono gets its Latin Extended and Vietnamese subsets for the same reason.
for (const s of ['latin', 'latin-ext', 'vietnamese']) {
  copy(`node_modules/@fontsource-variable/inter/files/inter-${s}-wght-normal.woff2`, `public/fonts/inter-${s}-wght-normal.woff2`);
}
for (const s of ['latin-ext', 'vietnamese']) {
  copy(`node_modules/@fontsource-variable/jetbrains-mono/files/jetbrains-mono-${s}-wght-normal.woff2`, `public/fonts/jetbrains-mono-${s}-wght-normal.woff2`);
}
