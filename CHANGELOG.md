# Changelog (resumen)

## framework-v0.1.0 (2026-12-29)
- ABI WASM web v1 congelada.
- Frontend mini-framework JS (crearApp/montarApp/crearRouter, async frontera JS).
- Backend HTTP nativo + helpers (`util_http.bsk`) con validación/auth hook/rate-limit mínimo.
- KV compartido + atómico (`kv_sumar`, `kv_guardar_si_no_existe`, `kv_lista_agregar/leer`).
- Bundler web multi-nivel para módulos `usar`.
- Fix: `==/!=` con `nulo`/tipos mixtos.
- Smokes CI (web/backend/concurrencia/carga/kv/fullstack) y proyectos de dogfooding.
