# Plan de Estabilización v1 (BASILISCO)

Estado: ACTIVO (orden secuencial).  
Regla: **no avanzar al siguiente bloque hasta cerrar el actual**.

Objetivo: pasar de “base experimental” a “base usable y estable” para proyectos pequeños (web frontend y backend nativo).

## Bloque 1 — Estabilizar lo que ya existe — CERRADO (2026-12-28)
**Meta:** fijar lo actual y marcar límites.

Tareas:
- [x] Definir qué es **estable** vs **experimental** (web ABI, framework web, backend nativo).
- [x] Congelar contrato ABI web v1 (documentado) y no romperlo sin nota de versión.
- [x] Documentar firmas/contratos nativos HTTP usados por el ejemplo backend.
- [x] Revisar ejemplos oficiales (frontend/backend) para que usen solo API documentada.

Evidencia:
- `10-especificacion/estado-estabilidad.md`
- `10-especificacion/wasm-abi-web-v1.md` (congelada v1)
- `10-especificacion/backend-http-nativo-contrato.md`
- Ejemplos revisados: `prototipo/plantillas/web/`, `prototipo/ejemplos/web-*`, `prototipo/ejemplos/backend-api/` (usan APIs documentadas).

Criterio de cierre: cumplido.

## Bloque 2 — Dogfooding (2 proyectos pequeños reales) — CERRADO (2026-12-28)
**Meta:** usar BASILISCO de verdad para encontrar fricción real.

Tareas:
- [x] Proyecto 1 (frontend): app pequeña real con plantilla (lista+form+ruta).
- [x] Proyecto 2 (backend): API pequeña real (rutas + JSON + validación básica).
- [x] Registrar fricción real encontrada (lista corta, con prioridad).

Evidencia:
- Frontend: `prototipo/proyectos/frontend-notas/` (validado por usuario en navegador: agregar/borrar/ruta Acerca).
- Backend: `prototipo/proyectos/backend-api/` (`bsk check` OK, `SMOKE PROYECTO BACKEND OK`).
- Fricción: `10-especificacion/friccion-bloque-2.md`.

Criterio de cierre: cumplido.

## Bloque 3 — Tooling y calidad — CERRADO (2026-12-28)
**Meta:** hacer repetible lo que ya funciona.

Tareas:
- [x] Smoke/check en CI para frontend web (framework/ejemplo) y backend ejemplo.
- [x] Comandos de uso simples (build/serve/test) documentados.
- [x] Fricción de firmas HTTP documentada claramente (evitar errores de args/orden detectados en Bloque 2).

Evidencia:
- `.github/workflows/ci.yml` (job `smokes`: framework + backend).
- `10-especificacion/comandos-uso-rapido.md`.
- Smokes locales OK: `node prototipo/web/smoke-framework.mjs`, `bash prototipo/ejemplos/backend-api/smoke.sh`.

Criterio de cierre: cumplido.

## Bloque 4 — Mejoras por fricción real — CERRADO (2026-12-28)
**Meta:** mejorar por evidencia, no por suposición.

Lote 1:
- [x] DX backend: plantilla oficial mínima `prototipo/plantillas/backend-api/`.

Lote 2:
- [x] Helper `query_param` (caso simple) en plantilla backend + smoke.

Lote 3:
- [x] Helpers reutilizables copyables (`util_http.bsk`) y docs.

Lote 4:
- [x] DX web más pulida (`web_app.sh smoke`) + docs de comandos + smoke CI plantilla backend.

Evidencia:
- `prototipo/plantillas/backend-api/` (`app.bsk`, `util_http.bsk`, `README.md`, `smoke.sh`)
- `prototipo/scripts/web_app.sh`
- `10-especificacion/comandos-uso-rapido.md`
- `.github/workflows/ci.yml`
- Smokes locales OK.

Nota: mejoras futuras opcionales (fuera de este plan): parser query más robusto, router/middleware importable nativo.


## Regla de trabajo
- 1 bloque a la vez.
- No iniciar bloque siguiente sin evidencia de cierre del actual.
- No commit/push sin instrucción explícita del usuario.
