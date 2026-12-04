# BASILISCO — Plan de implementación inmediata para readiness de framework

> **Fecha:** 2026-12-04  
> **Tipo:** propuesta técnica / plan de ejecución (sin decisión de gobernanza)  
> **Estado:** BORRADOR para evaluación  
> **Alcance:** definir y ejecutar los pasos inmediatos para cerrar bloqueantes que impiden un framework serio (prioridad: microframework web/backend).  
> **Fuera de alcance:** iniciar Fase 16, modificar `DEVELOPMENT_STATE.md` o `ROADMAP_MASTER.md`, declarar certificación/productivo sin evidencia, publicar releases/deploys sin autorización explícita.

## 1. Objetivo

Preparar BASILISCO 0.x para que un **microframework web experimental** pueda construirse y validarse con evidencia, sin inflar claims. El resultado esperado no es "framework listo para producción", sino una base verificable: runtime mínimo, contrato claro, paquete instalable y pruebas reproducibles.

## 2. Restricciones y gobernanza

- Fase 15 cerrada; Fase 16 no autorizada. Este plan no la inicia.
- No modificar `DEVELOPMENT_STATE.md` ni `ROADMAP_MASTER.md` sin decisión explícita.
- D3-A vigente: sockets/HTTP server diferidos hasta diseño aprobado. Cualquier implementación de red/HTTP server requiere RFC aprobado antes de código productivo.
- Claims honestos: distinguir **propuesto / implementado / verificado / aislado / productivo / bloqueado**.
- No commits/push/releases/deploy/publicación sin autorización humana explícita.

## 3. Definición de “framework-ready (experimental)”

Se considera alcanzado solo si todos los gates mínimos pasan:

| Área | Gate mínimo | Evidencia requerida |
|---|---|---|
| Contrato | Subset de lenguaje/stdlib usado por framework documentado | Doc de contrato + tests de compatibilidad |
| Runtime | HTTP/1.1 server mínimo + JSON + routing básico ejecutable | Tests integración + smoke + fuzz parser básico |
| DX | Microframework escrito en BASILISCO puro (sin hacks internos) | Repo/ejemplo + guía reproducible |
| Paquetes | Dependencia instalable desde flujo definido | Lockfile + install en entorno limpio |
| Calidad | Suite TW↔VM en subset, tests de carga básicos, checklist seguridad | Reporte con comandos/salidas/fechas |
| Límites | Nota honesta de 0.x/no productivo/no certificado multiplataforma | Doc pública y release notes si aplica |

## 4. Workstreams

### WS0 — Decisión y alcance (inmediato, 1-2 días)
**Objetivo:** evitar construir el framework equivocado.

- [ ] Redactar RFC `RFC-FW-001`: “Microframework web experimental BASILISCO”.
- [ ] Fijar target: HTTP/1.1, JSON, routing, middleware simple, handlers, errores, logging básico.
- [ ] Fijar no-objetivos: HTTP/2, TLS nativo completo, ORM, auth productivo, async completo, multiplataforma certificada.
- [ ] Definir API de usuario deseada (borrador) antes de implementar runtime.

**Gate WS0:** RFC revisada y aceptada explícitamente. Sin aceptación, no pasa a implementación de HTTP server.

**Artefacto:** `docs/reports/BASILISCO_RFC_FW_001_MICROFRAMEWORK_YYYY-MM-DD.md`

### WS1 — Inventario y baseline (inmediato, 1-3 días)
**Objetivo:** saber el punto de partida real.

- [ ] Inventariar stdlib/runtime relevante: strings, colecciones, JSON, FS, tiempo, errores, concurrencia, FFI, red actual.
- [ ] Mapear gaps por feature de framework (tabla: requerido / existe / parcial / falta / riesgo).
- [ ] Ejecutar baseline local: `cargo check`, `cargo test --test diferencial_vm`, tests stdlib relevantes.
- [ ] Registrar baseline de rendimiento simple (si existe herramienta): arranque CLI, ejecución script, loop JSON parse/serialize.
- [ ] Identificar riesgos de seguridad: ejecución de comandos, FS, red, límites de entrada.

**Gate WS1:** reporte baseline con comandos, resultados y fecha. Sin evidencia, no se declara “listo para empezar”.

**Artefacto:** `docs/reports/BASILISCO_FRAMEWORK_BASELINE_YYYY-MM-DD.md`

### WS2 — Diseño de runtime (bloqueante, 2-5 días)
**Objetivo:** destrabar D3-A con diseño revisable.

- [ ] RFC `RFC-RT-001`: modelo de IO (bloqueante + tareas/canales vs async). Recomendación inicial: MVP bloqueante/simple con límites claros; async como fase posterior.
- [ ] RFC `RFC-RT-002`: sockets TCP y HTTP/1.1 server mínimo (API, lifecycle, timeouts, backpressure, errores, límites).
- [ ] Definir modelo de seguridad: límites de tamaño request, timeout, max conexiones, sandbox opcional.
- [ ] Definir estrategia TW↔VM: misma semántica, tests diferenciales obligatorios.

**Gate WS2:** diseño aprobado explícitamente. Solo entonces se implementa WS3.

**Artefactos:** RFCs en `docs/reports/`.

### WS3 — MVP runtime (implementación, 1-2 semanas tras WS2)
**Objetivo:** mínimo runtime para microframework.

- [ ] Primitiva TCP server/client mínima (según RFC).
- [ ] HTTP/1.1 parser/response mínimo (métodos GET/POST, headers, body, status, content-length; límites).
- [ ] API stdlib/framework-interna clara (`http_escuchar`, `http_responder`, etc., nombres a definir en RFC).
- [ ] Tests: unitarios parser, integración servidor, timeout, payload grande, request malformada.
- [ ] Fuzz básico del parser HTTP (si viable).

**Gate WS3:** `cargo check` PASS, tests nuevos PASS, diferencial TW↔VM PASS, smoke server local reproducible.

### WS4 — Microframework MVP (1 semana tras WS3)
**Objetivo:** validar DX real.

- [ ] Implementar microframework en BASILISCO: router, handler, req/res, middleware simple, JSON.
- [ ] App ejemplo: “hola”, CRUD en memoria, endpoint JSON, manejo 404/500.
- [ ] Pruebas de ejemplo ejecutables en CI local.

**Gate WS4:** un usuario puede clonar, instalar/binario verificado, correr ejemplo y hacer requests con `curl` siguiendo docs.

### WS5 — Paquetes y DX (paralelo a WS4, 3-5 días)
**Objetivo:** que el framework no viva como copia manual.

- [ ] Definir layout de paquete framework (BPK/manifest).
- [ ] Validar instalación local/aislada; no declarar registry productivo.
- [ ] Plantilla `bsk init` o doc equivalente.
- [ ] Lockfile/reproducibilidad comprobada.

**Gate WS5:** instalación limpia reproducible en entorno documentado. Si requiere registry remoto productivo, marcar **bloqueado por D3/operación**.

### WS6 — Calidad, seguridad y rendimiento (continuo, gate antes de anunciar)
**Objetivo:** evitar demo frágil.

- [ ] Benchmarks simples reproducibles (req/s, p50/p99, memoria) con metodología.
- [ ] Checklist seguridad: límites, timeouts, validación input, rutas FS, no shell injection.
- [ ] Matriz de plataforma: Linux x64 verificado; otros = no certificados salvo evidencia.
- [ ] Documentar límites y modo preview/experimental.

**Gate WS6:** reporte de calidad con números, fecha, entorno y comandos.

## 5. Backlog inmediato (puede empezar ya)

Estos ítems **sí** pueden empezar ahora, sin romper D3-A ni gobernanza:

1. **Crear RFC-FW-001** (alcance microframework, no-objetivos, API borrador).
2. **Crear baseline report** con inventario de gaps y ejecución de tests actuales.
3. **Crear RFC-RT-001** (modelo IO) y **RFC-RT-002** (sockets/HTTP server) como diseño, no implementación.
4. **Definir checklist de seguridad** para runtime web.
5. **Definir harness de benchmark** (metodología y comandos) antes de optimizar.

No empezar aún sin aprobación explícita: implementación de sockets/HTTP server, cambios de gobernanza, claims de “framework ready/productivo”.

## 6. Secuencia recomendada (2-6 semanas, orientativa)

| Semana | Foco | Salida | Gate |
|---:|---|---|---|
| 1 | WS0 + WS1 | RFC-FW-001 + baseline | Aprobación alcance |
| 2 | WS2 | RFC-RT-001/002 + threat model | Aprobación diseño D3-A |
| 3-4 | WS3 | HTTP/1.1 mínimo + tests/fuzz | Smoke + diferencial verde |
| 5 | WS4 | Microframework MVP + app ejemplo | Demo reproducible |
| 6 | WS5+WS6 | Paquete/instalación + calidad/perf | Reporte honesto, preview |

## 7. Riesgos

| Riesgo | Impacto | Mitigación |
|---|---|---|
| Empezar HTTP server sin diseño aprobado | retrabajo/deuda | WS2 gate obligatorio |
| Confundir demo con productivo | pérdida de confianza | claims por gate, reportes con evidencia |
| IO/async mal elegido | reescritura grande | RFC-RT-001 con no-objetivos claros |
| Paridad TW↔VM rota | comportamiento inconsistente | diferencial VM obligatorio por PR/lote |
| Registry no productivo | distribución frágil | WS5 aislado/local primero; D3 bloqueado |
| Seguridad subestimada | exposición grave | límites/timeouts/fuzz/checklist antes de anunciar |

## 8. Criterio de “no ir”

Detener o no anunciar si:
- No hay diseño aprobado para sockets/HTTP server.
- No hay tests diferenciales verdes para el subset.
- No hay smoke reproducible en entorno limpio.
- El único “éxito” es una demo manual sin evidencia.
- Se requiere claim multiplataforma/certificado/productivo sin soporte.

## 9. Próxima acción concreta

1. Crear `RFC-FW-001` con alcance del microframework y API borrador.  
2. Crear baseline report WS1 con gaps y resultados actuales.  
3. Presentar ambos para aprobación explícita antes de tocar runtime de red.
