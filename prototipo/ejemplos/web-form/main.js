import { montarApp } from './framework.js';

await montarApp({
  sourceUrl: './app.bsk',
  root: '#app',
  state: { nombre: '', correo: '', mensaje: '' },
  render: 'render_app',
  actions: {
    enviar: async ({ state, invocar }) => {
      const r = await invocar('validar', [state.nombre || '', state.correo || '']);
      return { mensaje: r.resultado };
    },
  },
});
