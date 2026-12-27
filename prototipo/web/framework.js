// REC-07: runtime framework mínimo sobre ABI WASM de BASILISCO.
// Modelo: BASILISCO = lógica pura (render/reducer) ejecutada vía ejecutar_fuente.
// JS = host DOM/event loop. Estado vive en JS; BASILISCO calcula salida.

export class BasiliscoApp {
  constructor({ wasmModule, root, source, renderFn = 'render', state = {} }) {
    this.mod = wasmModule;
    this.root = root;
    this.source = source;
    this.renderFn = renderFn;
    this.state = state;
  }

  // Ejecuta una "función" BASILISCO construyendo un main() que la llama.
  // Limitación actual: ABI solo expone ejecutar_fuente(main). REC-07 spike.
  runRender() {
    const estado = JSON.stringify(this.state).replace(/\\/g, '\\\\').replace(/"/g, '\\"');
    const program = `${this.source}\n\nfuncion main() -> entero {\n  mostrar(${this.renderFn}("${estado}"))\n  retornar 0\n}`;
    const r = JSON.parse(this.mod.ejecutar_fuente(program));
    if (!r.ok) throw new Error(r.error || 'error desconocido');
    return (r.salida || '').trim();
  }

  mount() {
    this.root.innerHTML = this.runRender();
    this.root.querySelectorAll('[data-action]').forEach((el) => {
      el.addEventListener('click', () => {
        const action = el.getAttribute('data-action');
        this.dispatch(action);
      });
    });
  }

  dispatch(action) {
    // Reducer en JS por ahora (spike). El cómputo pesado/lógica puede ir a BASILISCO.
    if (action === 'inc') this.state.count = (this.state.count || 0) + 1;
    if (action === 'dec') this.state.count = (this.state.count || 0) - 1;
    this.mount();
  }
}
