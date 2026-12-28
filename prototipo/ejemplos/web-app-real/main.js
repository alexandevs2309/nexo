import { crearRuntime, crearRouter } from './framework.js';

const source = await (await fetch('./app.bsk')).text();
const mod = await crearRuntime({ pkgUrl: './pkg/basilisco.js' });
const root = document.getElementById('app');
const state = { draft: '', items: [], resumen: 'No hay tareas.', ruta: '/' };

function escapar(s) {
  return String(s).replaceAll('&', '&amp;').replaceAll('<', '&lt;').replaceAll('>', '&gt;');
}
async function call(fn, args) {
  const raw = await mod.invocar_funcion_con_args_async(source, fn, JSON.stringify(args));
  const r = JSON.parse(raw);
  if (!r.ok) throw new Error(r.error);
  return r.resultado;
}

function syncStateToDom() {
  root.querySelectorAll('[data-bsk-text]').forEach((el) => {
    const key = el.getAttribute('data-bsk-text');
    const v = state[key];
    el.textContent = v == null ? '' : String(v);
  });
  root.querySelectorAll('[data-bsk-value],[data-bsk-state]').forEach((el) => {
    const key = el.getAttribute('data-bsk-value') || el.getAttribute('data-bsk-state');
    const v = state[key] ?? '';
    if ('value' in el && el.value !== String(v)) el.value = String(v);
  });
}
function readBoundInputs() {
  const patch = {};
  root.querySelectorAll('[data-bsk-state]').forEach((el) => {
    const key = el.getAttribute('data-bsk-state');
    if (key && 'value' in el) patch[key] = el.value;
  });
  return patch;
}

async function render() {
  const ruta = router.actual();
  state.ruta = ruta;
  const contenido = ruta === '/acerca'
    ? await call('render_acerca', [JSON.stringify(state)])
    : await call('render_inicio', [JSON.stringify(state)]);
  const html = await call('render_shell', [ruta, contenido]);
  root.innerHTML = html;
  syncStateToDom();
  if (ruta !== '/acerca') renderLista();
  bind();
}

function renderLista() {
  const ul = root.querySelector('#lista');
  if (!ul) return;
  ul.innerHTML = state.items.map((t, i) =>
    `<li style="display:flex;justify-content:space-between;gap:8px;padding:8px 0;border-bottom:1px solid #243041">
      <span>${escapar(t)}</span><button data-bsk-action="borrar" data-index="${i}">Borrar</button>
    </li>`).join('');
}

async function runAction(action, el) {
  Object.assign(state, readBoundInputs());
  if (action === 'agregar') {
    const texto = (state.draft || '').trim();
    if (!texto) { state.draft = ''; return render(); }
    const limpio = await call('normalizar', [texto]);
    state.items = [...state.items, limpio];
    state.draft = '';
    state.resumen = await call('resumen', [state.items.length]);
  } else if (action === 'borrar') {
    const i = Number(el.getAttribute('data-index'));
    state.items = state.items.filter((_, idx) => idx !== i);
    state.resumen = await call('resumen', [state.items.length]);
  } else if (action === 'limpiar') {
    state.items = []; state.draft = '';
    state.resumen = await call('resumen', [0]);
  }
  await render();
}

function bind() {
  root.querySelectorAll('[data-bsk-action]').forEach((el) => {
    if (el.__bskBound) return;
    el.__bskBound = true;
    const action = el.getAttribute('data-bsk-action');
    const event = el.getAttribute('data-bsk-event') || 'click';
    el.addEventListener(event, async (ev) => {
      ev.preventDefault?.();
      try { await runAction(action, el); }
      catch (err) {
        console.error(err);
        const slot = root.querySelector('[data-bsk-error]');
        if (slot) slot.textContent = String(err.message || err);
      }
    });
  });
}

const router = crearRouter({
  rutas: { '/': render, '/acerca': render },
  defecto: '/',
});
await router.despachar();
