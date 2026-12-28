import { crearRuntime, crearApp } from './framework.js';

const source = await (await fetch('./app.bsk')).text();
const mod = await crearRuntime({ pkgUrl: './pkg/basilisco.js' });
const root = document.getElementById('app');
const state = { count: 0, greeting: '' };

const app = crearApp({
  mod,
  root,
  source,
  state,
  render: 'render_app',
  afterMount: ({ root: appRoot, state: appState }) => {
    const saludo = appRoot.querySelector('#saludo');
    if (saludo) saludo.textContent = appState.greeting || '';
  },
  actions: {
    inc: async ({ state: s, invocar }) => ({ count: Number((await invocar('inc', [s.count])).resultado) }),
    dec: async ({ state: s, invocar }) => ({ count: Number((await invocar('dec', [s.count])).resultado) }),
    saludar: async ({ invocar }) => {
      const nombre = root.querySelector('#nombre')?.value || '';
      return { greeting: (await invocar('saludar', [nombre])).resultado };
    },
  },
});

await app.mount();
