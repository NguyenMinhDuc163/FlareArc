import * as monaco from 'monaco-editor/esm/vs/editor/editor.api.js';
import { javascriptDefaults } from 'monaco-editor/esm/vs/language/typescript/monaco.contribution.js';
import 'monaco-editor/esm/vs/language/json/monaco.contribution.js';

const ownedWorkers = new Set();
let workspaceId = 0;
javascriptDefaults.setEagerModelSync(true);
self.MonacoEnvironment = {
  getWorker(_id, label) {
    const file = label === 'typescript' || label === 'javascript' ? 'ts.worker.js' : label === 'json' ? 'json.worker.js' : 'editor.worker.js';
    const version = document.querySelector('meta[name="asset-ver"]')?.content || '';
    const worker = new Worker(`/js/monaco/${file}?v=${encodeURIComponent(version)}`, { type: 'module' });
    ownedWorkers.add(worker);
    return worker;
  },
};
export function openEditor(host, files, selected, readOnly, changed, save) {
  const models = new Map();
  const namespace = `inmemory://studio-${++workspaceId}/`;
  for (const file of files.filter(file => typeof file.text === 'string')) {
    const language = /\.m?js$/.test(file.path) ? 'javascript' : file.path.endsWith('.json') ? 'json' : 'plaintext';
    models.set(file.path, monaco.editor.createModel(file.text, language, monaco.Uri.parse(namespace + file.path)));
  }
  const editor = monaco.editor.create(host, {
    model: models.get(selected) || models.values().next().value,
    automaticLayout: true, readOnly, minimap: { enabled: false }, fontFamily: 'JetBrains Mono, monospace',
    fontSize: 14, lineHeight: 24, padding: { top: 16 }, scrollBeyondLastLine: false,
    tabSize: 2, wordWrap: 'on', accessibilitySupport: 'auto', fixedOverflowWidgets: true,
  });
  const theme = () => monaco.editor.setTheme(document.documentElement.dataset.theme === 'light' ? 'vs' : 'vs-dark');
  theme();
  const observer = new MutationObserver(theme);
  observer.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  const listeners = [...models].map(([path, model]) => model.onDidChangeContent(() => changed(path, model.getValue())));
  editor.addCommand(monaco.KeyMod.CtrlCmd | monaco.KeyCode.KeyS, save);
  return {
    select(path) { const model = models.get(path); if (model) { editor.setModel(model); editor.focus(); } },
    action(id) { editor.getAction(id)?.run(); },
    dispose() { observer.disconnect(); listeners.forEach(listener => listener.dispose()); editor.dispose(); models.forEach(model => model.dispose()); ownedWorkers.forEach(worker => worker.terminate()); ownedWorkers.clear(); },
  };
}
