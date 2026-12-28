import { crearRuntime, crearApp, crearRouter } from './framework.js';

const source = await (await fetch('./app.bsk')).text();
const mod = await crearRuntime({ pkgUrl: './pkg/basilisco.js' });
const root = document.getElementById('app');
const state = { draft: '', items: [], resumen: 'No hay tareas.', ruta: '/' };

function escapar(s) {
  return String(s).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
}

const app = crearApp({
  mod,
  root,
  source,
  state,
  render: async ({ invocar }) => {
    const ruta = router.actual();
    state.ruta = ruta;
    const contenido = ruta === '/acerca'
      ? (await invocar('render_acerca', [JSON.stringify(state)])).resultado
      : (await invocar('render_inicio', [JSON.stringify(state)])).resultado;
    return (await invocar('render_shell', [ruta, contenido])).resultado;
  },
  afterMount: ({ root, state }) => {
    const ul = root.querySelector('#lista');
    if (!ul) return;
    ul.innerHTML = state.items.map((t, i) =>
      `<li style="display:flex;justify-content:space-between;gap:8px;padding:8px 0;border-bottom:1px solid #243041">
        <span>${escapar(t)}</span>
        <button data-bsk-action="borrar" data-index="${i}">Borrar</button>
      </li>`
    ).join('');
  },
  actions: {
    agregar: async ({ state, invocar }) => {
      const texto = (state.draft || '').trim();
      if (!texto) return { draft: '' };
      const limpio = (await invocar('normalizar', [texto])).resultado;
      const items = [...state.items, limpio];
      return { items, draft: '', resumen: (await invocar('resumen', [items.length])).resultado };
    },
    borrar: async ({ state, el, invocar }) => {
      const i = Number(el.getAttribute('data-index'));
      const items = state.items.filter((_, idx) => idx !== i);
      return { items, resumen: (await invocar('resumen', [items.length])).resultado };
    },
    limpiar: async ({ invocar }) => ({
      items: [], draft: '', resumen: (await invocar('resumen', [0])).resultado,
    }),
  },
});

const router = crearRouter({
  rutas: { '/': () => app.mount(), '/acerca': () => app.mount() },
  defecto: '/',
});
await router.despachar();
