# Informes / Reports

Este directorio contiene reportes técnicos, auditorías, planes y evidencias del proyecto BASILISCO.

## Cómo leerlos

- **Actual/vigente**: verificar fecha, commit/tag referenciado y si el reporte fue reemplazado por otro más reciente. Para estado de gobernanza/fases, la fuente autoritativa es `DEVELOPMENT_STATE.md` (no modificar sin decisión explícita).
- **Histórico**: muchos reportes son snapshots de una fecha/commit. No se reescriben para "parecer actuales"; si un dato cambió, se crea un reporte nuevo o se añade una nota de vigencia.
- **Evidencia**: un reporte con comandos/salidas/hashes/fechas es evidencia; una afirmación sin evidencia reproducible no debe tratarse como certificación.

## Puntos de entrada útiles

- `BASILISCO_FRAMEWORK_READINESS_PLAN_2026-12-04.md` — plan inmediato propuesto para readiness de microframework (gates, workstreams, sin decisión de gobernanza).
- `BASILISCO_FRAMEWORK_BASELINE_2026-12-04.md` — baseline WS1 (cargo check + diferencial_vm 154 PASS, gaps framework).
- `BASILISCO_RFC_FW_001_MICROFRAMEWORK_2026-12-04.md` — RFC borrador microframework web experimental (no aprobado).
- `BASILISCO_RFC_RT_001_IO_MODEL_2026-12-04.md` — RFC borrador modelo IO runtime web (no aprobado).
- `BASILISCO_RFC_RT_002_HTTP_SERVER_MIN_2026-12-04.md` — RFC borrador HTTP/1.1 server mínimo (no aprobado, depende D3-A).
- `BASILISCO_FRAMEWORK_SECURITY_CHECKLIST_2026-12-04.md` — checklist seguridad runtime/framework (borrador).
- `BASILISCO_FRAMEWORK_BENCHMARK_HARNESS_2026-12-04.md` — harness/metodología benchmark framework (borrador).
- `BASILISCO_WS3_HTTP_SERVER_STATUS_2026-12-04.md` — estado WS3 HTTP server experimental (evidencia local, límites).
- `BASILISCO_D2_D3_PLATFORM_REGISTRY_STATUS_2026-12-03.md` — estado honesto D2/D3/D4 (plataformas, registry, self-update).
- `BASILISCO_RELEASE_PROCESS.md` — checklist/proceso de release.
- `BASILISCO_C4_1_STDLIB_INVENTORY_2026-12-03.md` — inventario stdlib C4.1.
- `BASILISCO_C_DECISIONES_PENDIENTES_2026-12-02.md` — decisiones D1-D4.

## Convención

- Incluir fecha en nombre o cabecera.
- Distinguir **implementado / verificado / aislado / productivo / bloqueado**.
- No declarar PASS/certificación sin evidencia reproducible.
