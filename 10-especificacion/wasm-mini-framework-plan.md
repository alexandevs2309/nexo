# Plan Mini-Framework Web (Frontend, experimental)

Estado: v0-v0.3 completados y validados en navegador por usuario. Enfoque: frontend navegador (WASM).
No commit/push sin instrucción explícita del usuario.

## Aclaración
- BASILISCO es multipropósito.
- Este plan es para **frontend navegador** (WASM + DOM).
- Backend web (APIs/servidor nativo) es línea separada.

## v0 (completado)
- MF-0..MF-6 completados y validados por usuario.

## v0.2 (completado, validado)
- Helpers `data-bsk-text/state/value`, `afterMount`, contexto de acción.
- Ejemplo real: `prototipo/ejemplos/web-tareas/`.

## v0.3 (completado, validado)
- `montarApp(...)` (atajo: carga runtime + fuente + monta).
- Ejemplo real: `prototipo/ejemplos/web-form/`.

## No incluye
- Async dentro de BASILISCO/VM.
- Router, SSR, hidratación, virtual DOM.
- Sistema de paquetes web.
- Reactividad automática.

## Siguiente fase
- Si hay fricción real: v0.4 experimental (solo 1 mejora + 1 ejemplo).
- Si no: congelar frontend experimental y abrir línea aparte **backend web nativo**.
