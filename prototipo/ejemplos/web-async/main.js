import { montarApp, obtenerJson } from './framework.js';

const state = { datos: null, mensaje: '' };
let app;

app = await montarApp({
  sourceUrl: './app.bsk',
  root: '#app',
  state,
  render: 'render_app',
  afterMount: ({ root, state }) => {
    root.querySelector('#resultado').textContent = state.mensaje || '';
  },
  actions: {
    cargar: async ({ invocar }) => {
      try {
        const datos = await obtenerJson('./datos.json');
        const msg = (await invocar('formatear', [JSON.stringify(datos)])).resultado;
        return { datos, mensaje: msg };
      } catch (e) {
        return { mensaje: 'Error: ' + e.message };
      }
    },
  },
});
