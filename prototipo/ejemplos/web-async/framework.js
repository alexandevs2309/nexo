// Mini-framework BASILISCO Web (experimental, frontend navegador)
// JS (estado/eventos/DOM/router) <-> BASILISCO (lógica/render)

export async function crearRuntime({ pkgUrl = './pkg/basilisco.js' } = {}) {
  const mod = await import(pkgUrl);
  if (typeof mod.default === 'function') await mod.default();
  return mod;
}

export function crearApp({ mod, root, source, state = {}, render, actions = {}, afterMount }) {
  if (!mod) throw new Error('crearApp: falta mod');
  if (!root) throw new Error('crearApp: falta root');
  if (!source) throw new Error('crearApp: falta source');
  if (!render) throw new Error('crearApp: falta render');

  async function invocar(nombre, args = []) {
    const raw = await mod.invocar_funcion_con_args_async(source, nombre, JSON.stringify(args));
    const r = JSON.parse(raw);
    if (!r.ok) throw new Error(r.error || `Error al invocar ${nombre}`);
    return r;
  }

  function syncStateToDom() {
    root.querySelectorAll('[data-bsk-text]').forEach((el) => {
      const key = el.getAttribute('data-bsk-text');
      if (!key) return;
      const v = state[key];
      el.textContent = v == null ? '' : String(v);
    });
    root.querySelectorAll('[data-bsk-value],[data-bsk-state]').forEach((el) => {
      const key = el.getAttribute('data-bsk-value') || el.getAttribute('data-bsk-state');
      if (!key) return;
      const v = state[key] ?? '';
      if ('value' in el && el.value !== String(v)) el.value = String(v);
    });
  }

  function readBoundInputs() {
    const patch = {};
    root.querySelectorAll('[data-bsk-state]').forEach((el) => {
      const key = el.getAttribute('data-bsk-state');
      if (!key || !('value' in el)) return;
      patch[key] = el.value;
    });
    return patch;
  }

  async function mount() {
    let html = '';
    if (typeof render === 'function') {
      html = await render({ state, root, invocar });
    } else {
      const r = await invocar(render, [JSON.stringify(state)]);
      html = r.resultado ?? '';
    }
    root.innerHTML = html ?? '';
    syncStateToDom();
    if (typeof afterMount === 'function') await afterMount({ state, root, invocar });
    bind();
  }

  function bind() {
    root.querySelectorAll('[data-bsk-action]').forEach((el) => {
      if (el.__bskBound) return;
      el.__bskBound = true;
      const action = el.getAttribute('data-bsk-action');
      const event = el.getAttribute('data-bsk-event') || 'click';
      el.addEventListener(event, async (ev) => {
        ev.preventDefault?.();
        const fn = actions[action];
        if (typeof fn !== 'function') return;
        try {
          Object.assign(state, readBoundInputs());
          const patch = await fn({ state, root, el, ev, invocar, input: readBoundInputs() });
          if (patch && typeof patch === 'object') Object.assign(state, patch);
          await mount();
        } catch (err) {
          console.error('[basilisco-app]', err);
          const slot = root.querySelector('[data-bsk-error]');
          if (slot) slot.textContent = String(err.message || err);
        }
      });
    });
  }

  return { state, invocar, mount, root };
}

export async function montarApp({ pkgUrl = './pkg/basilisco.js', source, sourceUrl, root, state = {}, render, actions = {}, afterMount, router }) {
  const mod = await crearRuntime({ pkgUrl });
  const rootEl = typeof root === 'string' ? document.querySelector(root) : root;
  const code = source ?? await (await fetch(sourceUrl || './app.bsk')).text();
  const app = crearApp({ mod, root: rootEl, source: code, state, render, actions, afterMount });
  if (router && typeof router === 'object') {
    const r = crearRouter({
      rutas: router.rutas || { '*': () => app.mount() },
      defecto: router.defecto || '/',
      onRuta: (ruta) => { state.ruta = ruta; },
    });
    app.router = r;
    await r.despachar();
    return app;
  }
  await app.mount();
  return app;
}

export function crearRouter({ rutas = {}, defecto = '/', onRuta }) {
  function actual() {
    const h = (location.hash || '').replace(/^#/, '');
    return h || defecto;
  }
  async function despachar() {
    const ruta = actual();
    if (typeof onRuta === 'function') await onRuta(ruta);
    const handler = rutas[ruta] || rutas[defecto] || rutas['*'];
    if (typeof handler === 'function') await handler(ruta);
  }
  function navegar(ruta) { location.hash = ruta; }
  window.addEventListener('hashchange', despachar);
  return { actual, despachar, navegar };
}

// Frontera async explícita (VM sigue sync): JS hace async y entrega resultado a BASILISCO.
export async function obtenerJson(url, opciones = {}) {
  const res = await fetch(url, opciones);
  const texto = await res.text();
  if (!res.ok) throw new Error(`HTTP ${res.status}: ${texto}`);
  try { return JSON.parse(texto); } catch { return texto; }
}

export async function accionAsync(app, clave, fn) {
  app.state[clave] = { estado: 'cargando', error: '', dato: null };
  await app.mount();
  try {
    const dato = await fn();
    app.state[clave] = { estado: 'ok', error: '', dato };
  } catch (e) {
    app.state[clave] = { estado: 'error', error: String(e.message || e), dato: null };
  }
  await app.mount();
}

export function escaparHtml(s) {
  return String(s).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
}

export function renderLista(root, selector, items, renderItem) {
  const el = root.querySelector(selector);
  if (!el) return;
  el.innerHTML = (items || []).map((item, i) => renderItem(item, i)).join('');
}

