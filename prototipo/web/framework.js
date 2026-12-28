// Mini-framework BASILISCO Web (experimental, frontend navegador)
// Puente: JS (estado/eventos/DOM) <-> BASILISCO (lógica/render)

export async function crearRuntime({ pkgUrl = './pkg/basilisco.js' } = {}) {
  const mod = await import(pkgUrl);
  if (typeof mod.default === 'function') await mod.default();
  return mod;
}

export function crearApp({ mod, root, source, state = {}, render, actions = {} }) {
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

  async function mount() {
    const r = await invocar(render, [JSON.stringify(state)]);
    root.innerHTML = r.resultado ?? '';
    bind();
  }

  function bind() {
    root.querySelectorAll('[data-bsk-action]').forEach((el) => {
      const action = el.getAttribute('data-bsk-action');
      const event = el.getAttribute('data-bsk-event') || 'click';
      el.addEventListener(event, async (ev) => {
        ev.preventDefault?.();
        const fn = actions[action];
        if (typeof fn !== 'function') return;
        try {
          const patch = await fn({ state, root, el, ev, invocar });
          if (patch && typeof patch === 'object') Object.assign(state, patch);
          await mount();
        } catch (err) {
          console.error('[basilisco-app]', err);
          root.querySelector('[data-bsk-error]')?.replaceChildren(document.createTextNode(String(err.message || err)));
        }
      }, { once: false });
    });
  }

  return { state, invocar, mount };
}
