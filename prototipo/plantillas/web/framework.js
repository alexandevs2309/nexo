// Mini runtime web BASILISCO (puente formal JS <-> BASILISCO)
// Punto 2 gate: eventos/componentes mínimos.

export async function crearRuntime({ pkgUrl = './pkg/basilisco.js' } = {}) {
  const mod = await import(pkgUrl);
  if (typeof mod.default === 'function') await mod.default();
  return mod;
}

export function crearApp({ mod, root, source, state = {}, render, actions = {} }) {
  if (!mod) throw new Error('mod WASM requerido');
  if (!root) throw new Error('root requerido');
  if (!source) throw new Error('source BASILISCO requerido');
  if (!render) throw new Error('nombre de función render requerido');

  async function invocar(nombre, args = []) {
    const raw = await mod.invocar_funcion_con_args_async(source, nombre, JSON.stringify(args));
    const r = JSON.parse(raw);
    if (!r.ok) throw new Error(r.error || 'error BASILISCO');
    return r;
  }

  async function pintar() {
    const r = await invocar(render, [JSON.stringify(state)]);
    root.innerHTML = r.resultado ?? '';
    enlazar();
  }

  function enlazar() {
    root.querySelectorAll('[data-bsk-action]').forEach((el) => {
      const action = el.getAttribute('data-bsk-action');
      const event = el.getAttribute('data-bsk-event') || 'click';
      if (el.__bskBound) return;
      el.__bskBound = true;
      el.addEventListener(event, async (ev) => {
        ev.preventDefault?.();
        const fn = actions[action];
        if (!fn) return;
        const payload = el.getAttribute('data-bsk-payload');
        const next = await fn({ state, payload, el, ev, invocar });
        if (next && typeof next === 'object') {
          Object.assign(state, next);
        }
        await pintar();
      });
    });
  }

  return {
    state,
    invocar,
    mount: pintar,
  };
}
