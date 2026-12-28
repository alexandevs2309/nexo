# Plantilla Web BASILISCO (framework realista, experimental)

Ruta oficial del mini-framework web frontend (BASILISCO WASM).

## Estructura
- `index.html` — página
- `main.js` — arranque app
- `app.bsk` — lógica/render BASILISCO
- `framework.js` — runtime puente JS <-> BASILISCO
- `pkg/` — paquete wasm-web (`basilisco.js` + `.wasm`)

## Uso rápido
```bash
# desde la raíz del repo
cp -r prototipo/plantillas/web mi-app
cp -r prototipo/web/pkg mi-app/pkg
cd mi-app
python3 -m http.server 8080 --bind 127.0.0.1
```
Abrir `http://127.0.0.1:8080/`.

## Flujo con script
```bash
./prototipo/scripts/web_app.sh build-pkg
./prototipo/scripts/web_app.sh nueva /tmp/mi-app
./prototipo/scripts/web_app.sh servir /tmp/mi-app
```

## API (mínima)
- `crearRuntime({ pkgUrl })`
- `crearApp({ mod, root, source, state, render, actions, afterMount })`
  - `render`: nombre de función BASILISCO `(estado_json) -> texto`, o función JS async que retorne HTML.
  - `actions[name]({ state, root, el, ev, invocar, input })`: devuelve patch de estado.
  - `afterMount({ state, root, invocar })`: hook opcional.
- `montarApp({ pkgUrl, sourceUrl, root, state, render, actions, afterMount, router })`
  - `router: { defecto, rutas }` opcional (hash router; si se pasa, monta y re-renderiza por ruta).
- `crearRouter({ rutas, defecto, onRuta })` (router hash simple)

## Helpers HTML
- `data-bsk-action="nombre"`: dispara acción.
- `data-bsk-text="clave"`: pinta `state[clave]`.
- `data-bsk-state="clave"`: input ligado a estado (lee antes de acción y restaura al render).
- `data-bsk-value="clave"`: sincroniza valor desde estado.

## Ejemplos
- `prototipo/ejemplos/web-tareas/` (lista/form)
- `prototipo/ejemplos/web-form/` (formulario con `montarApp`)
- `prototipo/ejemplos/web-app-real/` (2 pantallas + router hash)

## Smoke
```bash
node prototipo/web/smoke-framework.mjs
```

## Límites (honestos)
- Frontend navegador (WASM), experimental.
- BASILISCO = lógica/render; JS = estado/eventos/DOM/router.
- Sin async dentro de BASILISCO (VM síncrona).
- Sin reactividad automática ni virtual DOM.
- No es equivalente a React/Vue.
