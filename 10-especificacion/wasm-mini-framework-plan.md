# Plan Mini-Framework Web (Frontend, experimental)

Estado: PLAN ACTIVO (2026-12-28). Enfoque: frontend navegador (WASM).
No commit/push sin instrucción explícita del usuario.

## Aclaración
- BASILISCO es multipropósito.
- Este plan es para **frontend navegador** (WASM + DOM).
- Backend web (APIs/servidor nativo) es línea separada.

## MF-0 — Alcance v0
Incluye:
- Runtime JS pequeño (`crearRuntime`, `crearApp`) + helpers mínimos.
- Render desde BASILISCO (función pura retorna texto/HTML).
- Estado en JS y acciones/eventos por puente.
- Plantilla oficial única y flujo crear/servir/build-pkg.

No incluye:
- Async dentro de BASILISCO/VM.
- Router, SSR, hidratación, virtual DOM.
- Sistema de paquetes web.
- Reactividad automática.

## MF-1 — Runtime mínimo
- API estable (experimental) documentada.
- Manejo de errores consistente.
- Ejemplo oficial único.

## MF-2 — Flujo de proyecto
- Script `web_app.sh` (nueva/servir/build-pkg).
- Plantilla oficial en `prototipo/plantillas/web/`.

## MF-3 — App ejemplo real
- 1 app pequeña completa (contador + formulario/lista) usando plantilla.

## MF-4 — Documentación
- README corto + límites + referencia ABI.

## Criterio de hecho
Una persona copia plantilla, sirve, y la app funciona sin tocar runtime interno.
