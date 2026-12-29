# Framework API v1 (experimental estable)

## Frontend web (JS framework)
- `crearRuntime({ pkgUrl })`
- `crearApp({ mod, root, source, state, render, actions, afterMount })`
- `montarApp({ pkgUrl, sourceUrl, root, state, render, actions, afterMount, router })`
- `crearRouter({ rutas, defecto, onRuta })`
- `obtenerJson(url, opciones?)`
- `accionAsync(app, clave, fn)`
- `escaparHtml(s)`, `renderLista(root, selector, items, renderItem)`

Regla: cambios incompatibles => v2 con nota de migración.

## Backend (BASILISCO util_http.bsk)
- `responder_json(conn, status, body)`
- `url_decode_simple(s)`
- `query_param(conn, nombre)`

Regla: helpers copyables; cuando exista módulo/paquete estable, se publica versión.

## ABI WASM
- Ver `wasm-abi-web-v1.md` (congelada).
