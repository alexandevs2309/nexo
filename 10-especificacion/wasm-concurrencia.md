# Concurrencia en WASM/Web (REC-06) — decisión mínima

Estado: decisión documentada. No implementado.

## Decisión
En `wasm32` (browser/Node wasm) **no hay hilos OS** ni `join` bloqueante del modelo actual. Por tanto:

- `iniciar_tarea`, `esperar_tarea`, `esperar_todas_tareas` permanecen **NoSoportado** en wasm32 (comportamiento actual, tipado/controlado).
- Canales en memoria pueden existir como estructura, pero **no constituyen un modelo de concurrencia web completo**.

## Modelo futuro (solo si se autoriza)
Opciones evaluables:
1. **Event loop single-thread** (recomendado para primer paso): tareas cooperativas (`async` host-driven), sin paralelismo real; `esperar_*` se modela como continuación/Promise.
2. **Web Workers**: paralelismo real, pero requiere serialización de estado/valor, canal por `postMessage`, y runtime aislado por worker.
3. **Híbrido**: single-thread por defecto + workers opt-in.

## Restricción de diseño
No simular hilos bloqueantes dentro del event loop JS. Cualquier modelo web debe ser explícito en spec y no romper semántica host.

## Estado actual (contrato)
- Host nativo: hilos OS (Fase 10.1).
- wasm32: NoSoportado (E/NoSoportado por builtin).
