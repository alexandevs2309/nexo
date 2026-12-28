import { crearRuntime } from './framework.js';

const source = await (await fetch('./app.bsk')).text();
const mod = await crearRuntime({ pkgUrl: '../pkg/basilisco.js' });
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
  root.innerHTML = html + `<p class="muted">Saludo: ${state.greeting}</p>`;
  root.querySelector("[data-action='inc']").onclick = async () => { state.count = Number(await call('inc', [state.count])); paint(); };
  root.querySelector("[data-action='dec']").onclick = async () => { state.count = Number(await call('dec', [state.count])); paint(); };
  root.querySelector("[data-action='saludar']").onclick = async () => { state.greeting = await call('saludar', [root.querySelector('#nombre').value || '']); paint(); };
}

paint();
