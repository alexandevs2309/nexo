import { crearRuntime, crearApp } from './framework.js';

const source = await (await fetch('./app.bsk')).text();
const mod = await crearRuntime({ pkgUrl: './pkg/basilisco.js' });

const app = crearApp({
  mod,
  root: document.getElementById('app'),
  source,
  state: { count: 0 },
  render: 'render',
  actions: {
    inc: async ({ state, invocar }) => {
      const r = await invocar('calcular_siguiente', [state.count, 'inc']);
      return { count: Number(r.resultado) };
    },
  }
});

await app.mount();
