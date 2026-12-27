# WASM Framework (REC-07) — spike mínimo

Estado: spike experimental. No es Fase 16 ni framework producto completo.

## Objetivo
Probar una arquitectura mínima donde BASILISCO ejecuta lógica/render y el host JS maneja DOM/eventos.

## Modelo (spike)
- **BASILISCO (wasm32)**: funciones puras de lógica/render (`render(estado) -> texto`).
- **Host JS**: estado de UI, event loop, DOM diff/render, despacho de acciones.
- **ABI**: `ejecutar_fuente(codigo)` (REC-02). El host compone un programa pequeño que llama a la función BASILISCO.

## Demo
- `prototipo/web/framework.html` + `framework.js`
- Requiere `web/pkg` generado por wasm-pack.

## Limitaciones
- Sin API de llamadas por función/handle (solo `main` vía `ejecutar_fuente`).
- Sin componentes BASILISCO nativos, sin virtual DOM, sin scheduler.
- Estado en JS (no en runtime BASILISCO) en el spike.
- Sin eventos DOM como imports BASILISCO (ver REC-05/06).

## Próximos pasos (si se autoriza)
1. ABI `invocar_funcion`/`evaluar_expresion` estable (sin recomponer fuente).
2. Modelo de componentes (props/estado/acciones) y serialización.
3. Host imports DOM/eventos (REC-05) con capability model.
4. Integración event loop (REC-06).
