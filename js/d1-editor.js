import { EditorState, Compartment } from '@codemirror/state';
import { EditorView, keymap, lineNumbers, highlightActiveLineGutter, drawSelection, dropCursor, rectangularSelection, crosshairCursor, highlightActiveLine } from '@codemirror/view';
import { defaultKeymap, history, historyKeymap, indentWithTab } from '@codemirror/commands';
import { sql, SQLite } from '@codemirror/lang-sql';
import { autocompletion, completionKeymap } from '@codemirror/autocomplete';

const editors = new WeakMap();

function schemaSpec(raw) {
  try {
    const schema = JSON.parse(raw || '{}');
    const out = {};
    for (const table of schema.tables || []) out[table.name] = (table.columns || []).map(column => column.name);
    return out;
  } catch (_) {
    return {};
  }
}

export function mountSqlEditor(host, hidden, schemaJson, runButtonId) {
  if (!host || !hidden || editors.has(host)) return;
  const language = new Compartment();
  const view = new EditorView({
    parent: host,
    state: EditorState.create({
      doc: hidden.value || '',
      extensions: [
        lineNumbers(), highlightActiveLineGutter(), history(), drawSelection(), dropCursor(),
        rectangularSelection(), crosshairCursor(), highlightActiveLine(),
        language.of(sql({ dialect: SQLite, schema: schemaSpec(schemaJson), upperCaseKeywords: true })),
        autocompletion({ activateOnTyping: true }),
        keymap.of([
          { key: 'Mod-Enter', run: () => { document.getElementById(runButtonId)?.click(); return true; } },
          indentWithTab, ...defaultKeymap, ...historyKeymap, ...completionKeymap,
        ]),
        EditorView.updateListener.of(update => {
          if (!update.docChanged) return;
          hidden.value = update.state.doc.toString();
          hidden.dispatchEvent(new Event('input', { bubbles: true }));
        }),
        EditorView.theme({
          '&': { minHeight: '310px', color: 'var(--ink)', backgroundColor: 'transparent' },
          '.cm-content': { fontFamily: 'var(--font-mono)', fontSize: '14px', lineHeight: '1.65', padding: '16px 0' },
          '.cm-gutters': { backgroundColor: 'transparent', color: 'var(--muted)', border: '0', paddingLeft: '8px' },
          '.cm-activeLine, .cm-activeLineGutter': { backgroundColor: 'color-mix(in srgb, var(--ink) 5%, transparent)' },
          '.cm-cursor': { borderLeftColor: 'var(--accent)' },
          '.cm-selectionBackground': { backgroundColor: 'color-mix(in srgb, var(--accent) 25%, transparent) !important' },
          '&.cm-focused': { outline: 'none' },
        }),
      ],
    }),
  });
  editors.set(host, { view, language });
}

export function updateSqlSchema(host, schemaJson) {
  const editor = editors.get(host);
  if (!editor) return;
  editor.view.dispatch({ effects: editor.language.reconfigure(sql({ dialect: SQLite, schema: schemaSpec(schemaJson), upperCaseKeywords: true })) });
}

export function sqlSelection(host) {
  const editor = editors.get(host);
  if (!editor) return '';
  const { from, to } = editor.view.state.selection.main;
  return from === to ? '' : editor.view.state.sliceDoc(from, to);
}

export function focusSqlEditor(host) {
  editors.get(host)?.view.focus();
}

export function downloadBase64(filename, contentBase64, mime = 'application/zip') {
  const binary = atob(contentBase64);
  const bytes = new Uint8Array(binary.length);
  for (let index = 0; index < binary.length; index++) bytes[index] = binary.charCodeAt(index);
  const url = URL.createObjectURL(new Blob([bytes], { type: mime }));
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  link.rel = 'noopener';
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function downloadText(filename, content, mime = 'text/plain;charset=utf-8') {
  const url = URL.createObjectURL(new Blob([content], { type: mime }));
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  link.rel = 'noopener';
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 1000);
}

export function readFileBase64(file, maxBytes) {
  if (!file) return Promise.reject(new Error('Choose a file first.'));
  if (file.size < 1 || file.size > maxBytes) {
    return Promise.reject(new Error(`File must be between 1 byte and ${Math.floor(maxBytes / 1024 / 1024)} MiB.`));
  }
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error('The file could not be read.'));
    reader.onload = () => {
      const value = String(reader.result || '');
      const comma = value.indexOf(',');
      if (comma < 0) reject(new Error('The file could not be encoded.'));
      else resolve(value.slice(comma + 1));
    };
    reader.readAsDataURL(file);
  });
}
