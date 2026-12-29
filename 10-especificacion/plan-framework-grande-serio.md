# Plan Objetivo: Framework Grande/Serio (BASILISCO)

Estado: ACTIVO (objetivo prioritario).  
Regla: **no hacer nada más fuera de este plan hasta cerrarlo**.  
Secuencia: un bloque a la vez, con evidencia.

## Bloque 0 — Auditoría VM — CERRADO (2026-12-28)
Evidencia: `10-especificacion/auditoria-vm-2026-12-28.md`

## Bloque 1 — General: módulos/librería reusable + distribución — CERRADO (2026-12-29)
- [x] Confirmado soporte básico `usar/importar` en VM (pruebas manuales + e2e existentes).
- [x] Backend: librería reusable importable (`util_http.bsk` con `publico funcion`) usada por plantilla.
- [x] Límites/forma de uso documentados.
- [x] Frontend: estrategia reusable = empaquetado/bundling (sin FS en navegador).
- [x] Smoke de uso real (plantilla backend importando módulo) OK.

Evidencia:
- `10-especificacion/modulos-uso-limites.md`
- `prototipo/plantillas/backend-api/util_http.bsk`
- `prototipo/plantillas/backend-api/app.bsk`
- `prototipo/plantillas/backend-api/smoke.sh`

## Bloque 2 — Frontend: async integrado (diseño + implementación mínima) — CERRADO (2026-12-29)
- [x] Modelo definido: frontera JS explícita (VM sync).
- [x] Mínimo viable: `obtenerJson` + patrón async en framework.
- [x] Ejemplo real: `prototipo/ejemplos/web-async/`.
- [x] Confirmación visual usuario ("Items cargados: 3").

Evidencia: `10-especificacion/web-async-modelo.md`, `prototipo/ejemplos/web-async/`.

## Bloque 3 — Frontend: componentes/estado/render + tooling (EN CURSO)
- [x] Helpers menos manuales: `escaparHtml`, `renderLista`.
- [x] Ejemplo real: `prototipo/ejemplos/web-tareas-v3/` (flujo oficial).
- [ ] Confirmación visual usuario.
- [ ] Ajuste final docs/tooling si hay fricción.

Cierre: app frontend real usando solo flujo oficial.

## Bloque 4 — Backend: API cómoda + concurrencia/estado — CERRADO (2026-12-29)
- [x] Librería usable importable (`util_http.bsk`) usada en proyectos.
- [x] Modelo de concurrencia/estado definido (`10-especificacion/backend-concurrencia-estado.md`).
- [x] API real con estado (archivo, single worker): `prototipo/proyectos/backend-tareas/` (smoke OK).

Cierre: evidencia local OK.

## Bloque 5 — Calidad real — CERRADO (2026-12-29)
- [x] Smokes reales frontend/backend/fullstack (local).
- [x] CI ampliada con smokes críticos.
- [x] Guía de despliegue: `10-especificacion/despliegue-web.md`.

Cierre: evidencia local OK (CI pendiente de ejecución remota).

## Bloque 6 — Dogfooding y estabilidad — CERRADO (2026-12-29)
- [x] Proyectos de dogfooding creados (frontend/backend/fullstack).
- [x] APIs congeladas/experimental documentadas.
- [x] Estado honesto documentado.

Evidencia: `10-especificacion/estado-framework-serio.md`.

## Criterio global
Bloques 1-6 cerrados con evidencia. Conclusión honesta: base sólida para frameworks pequeños/prototipos; “grande/serio” aún requiere más madurez (ver `10-especificacion/estado-framework-serio.md`).
