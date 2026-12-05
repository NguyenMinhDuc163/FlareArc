// Build-time packaging only; the owner runs this through build:assets.
import { build } from 'esbuild';
await build({ entryPoints: ['js/onboarding.js'], bundle: true, format: 'esm', target: 'es2022', minify: true, sourcemap: true, outfile: 'public/js/onboarding.js', logLevel: 'info' });
