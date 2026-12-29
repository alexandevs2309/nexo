import { montarApp, obtenerJson, accionAsync } from './framework.js';

const state = { datos: { estado: 'idle', error: '', dato: null }, mensaje: '' };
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
      await accionAsync(app, 'datos', async () => {
        const datos = await obtenerJson('./datos.json');
        return datos;
      });
      const dato = app.state.datos?.dato;
      if (dato) {
        const msg = (await invocar('formatear', [JSON.stringify(dato)])).resultado;
        return { mensaje: msg };
      }
      return { mensaje: app.state.datos?.error || 'Error' };
    },
  },
});
