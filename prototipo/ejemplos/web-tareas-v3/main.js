import { montarApp, escaparHtml, renderLista } from './framework.js';

const state = { draft: '', items: [], resumen: 'No hay tareas.' };
await montarApp({
  sourceUrl: './app.bsk',
  root: '#app',
  state,
  render: 'render_app',
  afterMount: ({ root, state }) => {
    renderLista(root, '#lista', state.items, (t, i) =>
      `<li style="display:flex;justify-content:space-between;gap:8px;padding:8px 0;border-bottom:1px solid #243041">
        <span>${escaparHtml(t)}</span>
        <button data-bsk-action="borrar" data-index="${i}">Borrar</button>
      </li>`
    );
  },
  actions: {
    agregar: async ({ state, invocar }) => {
      const texto = (state.draft || '').trim();
      if (!texto) return { draft: '' };
      const items = [...state.items, texto];
      return { items, draft: '', resumen: (await invocar('resumen', [items.length])).resultado };
    },
    borrar: async ({ state, el, invocar }) => {
      const i = Number(el.getAttribute('data-index'));
      const items = state.items.filter((_, idx) => idx !== i);
      return { items, resumen: (await invocar('resumen', [items.length])).resultado };
    },
  },
});
