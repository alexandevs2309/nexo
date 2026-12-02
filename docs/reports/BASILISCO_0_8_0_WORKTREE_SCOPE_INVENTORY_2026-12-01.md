# BASILISCO 0.8.0 — Inventario de worktree (alcance/higiene)

> **Fecha:** 2026-12-01  
> **Propósito:** apoyar higiene de release. **No es autorización para commit/push/publicación.**  
> **Criterio:** clasificación preliminar por ruta/nombre; requiere revisión humana archivo por archivo antes de cualquier commit.

## Resumen

- Modificados: 18 (según `git diff --stat`, excluyendo `commercium/` y `dist/`).
- Untracked: 14 rutas mostradas por `git status --short` (incluye directorios `commercium/`, `dist/`).
- **Riesgo principal:** cambios mezclados de release, gobernanza, docs, tooling y validación local.

## Clasificación preliminar

### A. Probable alcance 0.8.0 (revisar diff)

| Ruta | Estado | Nota |
|---|---|---|
| `prototipo/Cargo.toml` | M | Bump 0.8.0, metadata, rust-version, bins/features; revisar cuidadosamente. |
| `prototipo/Cargo.lock` | M | Regenerado por cambios de deps; validar consistencia. |
| `prototipo/README.md` | M | Claims/instalación/limitaciones; ya bastante alineado, revisar. |
| `prototipo/src/cli.rs` | M | Gran cambio (+1025/-); núcleo 0.8.0; revisar por seguridad/contrato. |
| `prototipo/src/evaluador.rs` | M | Revisar impacto semántico/runtime. |
| `prototipo/src/paquetes.rs` | M | Manifiesto/paquetes; revisar compatibilidad. |
| `prototipo/src/proyecto.rs` | M | Contrato proyecto/manifiesto. |
| `prototipo/src/semantico.rs` | M | Cambios semánticos; revisar regresiones. |
| `prototipo/tests/bpk.rs` | M | Tests paquetes. |
| `prototipo/tests/cli.rs` | M | Tests CLI. |
| `prototipo/tests/proyectos.rs` | M | Tests proyectos. |
| `prototipo/tests/manifiesto_unificado.rs` | ?? | Test nuevo; candidato 0.8.0. |
| `prototipo/tests/self_update_e2e.rs` | ?? | Test nuevo; candidato 0.8.0. |
| `prototipo/tests/registry_cli_e2e.rs` | ?? | Test nuevo; revisar si requiere infra/ignore. |
| `docs/PROJECT_SYSTEM.md` | M | Contrato manifiesto/proyecto. |
| `docs/TEMPLATE_SYSTEM.md` | M | Templates/contrato. |
| `prototipo/tests/_tmp_dbg_sols.rs` | D | Eliminación junk; candidata. |

### B. CI/distribución (revisar con cautela)

| Ruta | Estado | Nota |
|---|---|---|
| `.github/workflows/ci.yml` | M | CI + E2E postgres + dist multiplataforma. Contiene claims/smoke best-effort; revisar antes de merge. |
| `scripts/install.sh` | ?? | Script instalación; revisar seguridad/portabilidad. |
| `scripts/package-linux-x64.sh` | ?? | Packaging Linux; revisar. |
| `scripts/test-install-clean-linux.sh` | ?? | Smoke clean install; revisar. |
| `scripts/test-registry-integration.sh` | ?? | E2E registry; revisar dependencias Docker. |

### C. Gobernanza/reportes (NO incluir en publicación crate sin criterio; no modificar gobernanza sin decisión)

| Ruta | Estado | Nota |
|---|---|---|
| `DEVELOPMENT_STATE.md` | M | **Gobernanza protegida**. No modificar sin instrucción explícita. Revisar si cambio corresponde al estado real autorizado. |
| `ROADMAP_MASTER.md` | M | **Gobernanza protegida**. No modificar sin instrucción explícita. |
| `docs/reports/*` | ??/M | Reportes de auditoría/readiness; útiles para evidencia, no para crate publicado. Decidir cuáles commitear. |
| `FASE_15_CERTIFICACION_INTEGRAL.md` | ?? | Reporte; revisar alcance. |

### D. No release / excluir o separar

| Ruta | Estado | Nota |
|---|---|---|
| `commercium/` | ?? | Validación local Commercium; **no parte de release 0.8.0**. Mantener fuera de commit de release. |
| `dist/` | ?? | Artefactos locales; **no commitear**. |
| `editors/vscode-basilisco/test/suite/e2e.test.js` | M | Cambio en editor; revisar si pertenece a 0.8.0 o a flujo VS Code separado. |

## Recomendación de higiene (sin ejecutar)

1. **No commitear en bloque.** Separar por alcance: `release/0.8.0-core`, `release/0.8.0-ci-dist`, `docs/reports`, etc., solo tras revisión humana.
2. **Excluir de commit**: `commercium/`, `dist/`, artefactos temporales, caches.
3. **Revisar gobernanza protegida**: `DEVELOPMENT_STATE.md`, `ROADMAP_MASTER.md` solo con decisión explícita.
4. **Validar copia limpia**: antes de tag/publicación, exportar commit candidato a directorio limpio y ejecutar fmt/check/clippy/test/doc/package/publish --dry-run.
5. **No publicar** sin autorización humana explícita.

## Comandos de inspección (solo lectura)

```bash
git status --short
git diff --stat
git diff --name-only
git diff -- prototipo/Cargo.toml prototipo/src/cli.rs
```
