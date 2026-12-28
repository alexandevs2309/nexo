# Plan: Framework Web "realista" para BASILISCO (frontend)

Estado: IMPLEMENTADO Y VALIDADO en navegador por usuario (v1 realista experimental).
Enfoque: frontend navegador (WASM), pequeño pero útil. No objetivo "tipo React".

## Meta
Un framework pequeño y útil para hacer apps web simples con BASILISCO, con flujo claro y repetible.

## Definición de "realista"
Incluye:
- Componentes/pantallas con patrón único (render BASILISCO + acciones JS).
- Estado claro (objeto estado + actualizaciones por acción).
- Router simple por hash (`#/ruta`).
- Helpers para formularios/listas básicos.
- Plantilla oficial + 1 app real pequeña.
- Docs y smoke de contrato.

No incluye (por ahora):
- Reactividad automática tipo React/Vue.
- Virtual DOM/diff avanzado.
- Async dentro de BASILISCO VM.
- SSR/hidratación.
- Ecosistema de paquetes/plugins.

## Fases

### FR-1 — Contrato y estructura — HECHO
- API mínima: `crearRuntime`, `crearApp`, `montarApp`, `crearRouter`.
- Plantilla oficial: `prototipo/plantillas/web/`.

### FR-2 — Componentes/pantallas — HECHO
- Patrón: BASILISCO renderiza (`render_*`), JS maneja estado/acciones.
- Hook `afterMount` para composición/listas simples.

### FR-3 — Router simple — HECHO
- `crearRouter({ rutas, defecto })` por hash.
- Ejemplo con 2 pantallas: `prototipo/ejemplos/web-app-real/`.

### FR-4 — Estado y formularios/listas — HECHO
- Helpers: `data-bsk-text`, `data-bsk-state`, `data-bsk-value`, `data-bsk-action`.
- Ejemplos: `prototipo/ejemplos/web-form/`, `prototipo/ejemplos/web-tareas/`.

### FR-5 — App real pequeña — VALIDADO
- `prototipo/ejemplos/web-app-real/` (Inicio/Tareas + Acerca, router hash).
- Validado por usuario en navegador (tareas + navegación).

### FR-6 — Docs + smoke — HECHO
- README: `prototipo/plantillas/web/README.md`
- Smoke: `prototipo/web/smoke-framework.mjs` (pasa).

## Criterio de "hecho"
Una persona puede copiar plantilla, crear una app de 2 pantallas con estado y formulario/lista, y ejecutarla localmente siguiendo docs, sin tocar runtime interno.

## Límites (honestos)
- JS sigue manejando DOM/eventos/navegador.
- BASILISCO maneja lógica/render.
- Sin async dentro de BASILISCO VM (usar frontera JS cuando haga falta).
