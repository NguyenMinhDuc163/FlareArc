// Build-time only; invoked by the owner's existing build:assets pipeline.
import { build } from 'esbuild';
const common = { bundle: true, format: 'esm', target: 'es2022', minify: true, sourcemap: true, define: { 'process.env.NODE_ENV': '"production"' }, logLevel: 'info' };
await build({ ...common, entryPoints: { 'workers-studio': 'js/workers-studio.js', 'workers-editor': 'js/workers-editor.js' }, outdir: 'public/js', splitting: true, chunkNames: 'workers-chunks/[name]-[hash]', assetNames: 'monaco/[name]-[hash]', loader: { '.ttf': 'file' } });
await build({ ...common, entryPoints: {
  'editor.worker': 'node_modules/monaco-editor/esm/vs/editor/editor.worker.js',
  'ts.worker': 'node_modules/monaco-editor/esm/vs/language/typescript/ts.worker.js',
  'json.worker': 'node_modules/monaco-editor/esm/vs/language/json/json.worker.js',
}, outdir: 'public/js/monaco' });
