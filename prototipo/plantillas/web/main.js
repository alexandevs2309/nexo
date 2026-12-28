import { crearRuntime } from './framework.js';

const source = await (await fetch('./app.bsk')).text();
const mod = await crearRuntime({ pkgUrl: './pkg/basilisco.js' });
const root = document.getElementById('app');
const state = { count: 0, greeting: '' };

async function call(fn, args) {
  const raw = await mod.invocar_funcion_con_args_async(source, fn, JSON.stringify(args));
  const r = JSON.parse(raw);
  if (!r.ok) throw new Error(r.error);
  return r.resultado;
}

async function paint() {
  const html = await call('render_app', [JSON.stringify(state)]);
  root.innerHTML = html;
  root.querySelector('#saludo').textContent = state.greeting;
  root.querySelector("[data-bsk-action='inc']").onclick = async () => { state.count = Number(await call('inc', [state.count])); paint(); };
  root.querySelector("[data-bsk-action='dec']").onclick = async () => { state.count = Number(await call('dec', [state.count])); paint(); };
  root.querySelector("[data-bsk-action='saludar']").onclick = async () => {
    const nombre = root.querySelector('#nombre').value || '';
    state.greeting = await call('saludar', [nombre]);
    paint();
  };
}

paint();
