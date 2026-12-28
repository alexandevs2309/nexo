import { montarApp } from './framework.js';

const KEY = 'bsk_notas_v1';
function cargar() {
  try { return JSON.parse(localStorage.getItem(KEY) || '[]'); } catch { return []; }
}
function guardar(items) { localStorage.setItem(KEY, JSON.stringify(items)); }
function escapar(s) { return String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;'); }

const state = { draft: '', items: cargar(), resumen: '', error: '', ruta: '/' };

await montarApp({
  sourceUrl: './app.bsk',
  root: '#app',
  state,
  router: { defecto: '/' },
  afterMount: async ({ root, state, invocar }) => {
    if (!state.resumen) state.resumen = (await invocar('resumen', [state.items.length])).resultado;
    const resumenEl = root.querySelector('[data-bsk-text="resumen"]');
    if (resumenEl) resumenEl.textContent = state.resumen;
    const ul = root.querySelector('#lista');
    if (!ul) return;
    ul.innerHTML = state.items.map((t, i) => `<li style="display:flex;justify-content:space-between;gap:8px;padding:8px 0;border-bottom:1px solid #243041"><span>${escapar(t)}</span><button data-bsk-action="borrar" data-index="${i}">Borrar</button></li>`).join('');
  },
  render: async ({ invocar }) => {
    const ruta = state.ruta || '/';
    const contenido = ruta === '/acerca'
      ? (await invocar('render_acerca', [JSON.stringify(state)])).resultado
      : (await invocar('render_notas', [JSON.stringify(state)])).resultado;
    return (await invocar('render_shell', [ruta, contenido])).resultado;
  },
  actions: {
    agregar: async ({ state, invocar }) => {
      const texto = (state.draft || '').trim();
      const valido = (await invocar('validar_nota', [texto])).resultado;
      if (valido !== 'ok') return { error: valido, draft: '' };
      const items = [...state.items, texto];
      guardar(items);
      return { items, draft: '', error: '', resumen: (await invocar('resumen', [items.length])).resultado };
    },
    borrar: async ({ state, el, invocar }) => {
      const i = Number(el.getAttribute('data-index'));
      const items = state.items.filter((_, idx) => idx !== i);
      guardar(items);
      return { items, error: '', resumen: (await invocar('resumen', [items.length])).resultado };
    },
    limpiar: async ({ invocar }) => { guardar([]); return { items: [], draft: '', error: '', resumen: (await invocar('resumen', [0])).resultado }; },
  },
});
