# BASILISCO 0.8.0 — Auditoría independiente de aceptación (Etapa 2)

> **Fecha:** 2026-11-28  
> **Tipo:** Auditoría técnica independiente read-only (sin correcciones de código)  
> **Repositorio:** `/home/auron/Escritorio/nexo-base-ultra-completa-0.2/nexo-base-ultra-completa-0.2`  
> **Rama:** `main`  
> **HEAD:** `54c34e2` (no cambió durante la auditoría)

## 1. Gobernanza y alcance

- Leídos `AGENTS.md` y `.opencode/skills/basilisco-governance/SKILL.md`.
- Inspección real: `git status --short`, `git diff --stat`, `git branch --show-current`, `git rev-parse --short HEAD`.
- No se ejecutaron operaciones Git destructivas, no commits/push/merge/tags/releases, no `cargo publish` real, no modificación de `DEVELOPMENT_STATE.md`/`ROADMAP_MASTER.md`, no correcciones de código.
- Esta auditoría **no asume** que las correcciones son correctas por haber pasado pruebas; verifica código, contratos, rutas y evidencia reproducible.

## 2. Estado del worktree

`git status --short` (30 entradas):
- **Modificados:** `.github/workflows/ci.yml`, `DEVELOPMENT_STATE.md`, `ROADMAP_MASTER.md`, `docs/PROJECT_SYSTEM.md`, `docs/TEMPLATE_SYSTEM.md`, `editors/vscode-basilisco/test/suite/e2e.test.js`, `prototipo/Cargo.lock`, `prototipo/Cargo.toml`, `prototipo/README.md`, `prototipo/src/cli.rs`, `prototipo/src/evaluador.rs`, `prototipo/src/paquetes.rs`, `prototipo/src/proyecto.rs`, `prototipo/src/semantico.rs`, `prototipo/tests/bpk.rs`, `prototipo/tests/cli.rs`, `prototipo/tests/proyectos.rs`.
- **Eliminado:** `prototipo/tests/_tmp_dbg_sols.rs`.
- **Untracked:** `dist/`, reportes en `docs/reports/`, `prototipo/tests/manifiesto_unificado.rs`, `prototipo/tests/registry_cli_e2e.rs`, `prototipo/tests/self_update_e2e.rs`, `scripts/install.sh`, `scripts/package-linux-x64.sh`, `scripts/test-install-clean-linux.sh`.

## 3. Diferenciación preexistente vs Etapa 2

| Categoría | Evidencia | Clasificación |
|---|---|---|
| Preexistentes Fase 15 (antes de Etapa 2) | En estado inicial Etapa 1: cambios en `.github/workflows/ci.yml`, `DEVELOPMENT_STATE.md`, `ROADMAP_MASTER.md`, `editors/vscode-basilisco/test/suite/e2e.test.js`, `prototipo/src/cli.rs`, `prototipo/src/paquetes.rs`, `prototipo/src/proyecto.rs`, `prototipo/tests/bpk.rs`, `prototipo/tests/cli.rs`, `dist/`, `FASE_15_CERTIFICACION_INTEGRAL.md`, `registry_cli_e2e.rs`, `scripts/*` | **Preexistente** |
| Etapa 2 (confirmado por reportes/evidencia) | `Cargo.toml` rust-version/0.8.0, `Cargo.lock`, `README.md`, `src/evaluador.rs`, `src/semantico.rs`, `tests/proyectos.rs`, `docs/PROJECT_SYSTEM.md`, `docs/TEMPLATE_SYSTEM.md`, `tests/manifiesto_unificado.rs`, `tests/self_update_e2e.rs`, eliminación `_tmp_dbg_sols.rs`, actualizaciones de reportes de investigación/auditoría/readiness | **Etapa 2** |
| Solapados | `cli.rs`, `paquetes.rs`, `proyecto.rs`, `tests/cli.rs`, `tests/bpk.rs` tenían cambios preexistentes y recibieron cambios Etapa 2 | **Mixto** (no separable con certeza perfecta sin reconstruir baseline; auditoría evalúa estado actual) |

## 4. Archivos y funciones inspeccionados

- Manifiesto/PM: `prototipo/src/paquetes.rs` (`parsear_manifiesto`, `cargar_manifiesto`, `resolver_dependencias`, `resolver_dependencia_remota`, `lock_*`, `resolver_desde_bloqueo/_en`, `nombre_valido`, `version_valida`), `prototipo/src/proyecto.rs` (`parsear_manifiesto`, `validar_nombre_proyecto`, `resolver_entrada`), `prototipo/src/cargador.rs`, `prototipo/src/evaluador.rs` (resolver módulo lock-aware), `prototipo/src/semantico.rs` (fallback lock-aware).
- CLI: `prototipo/src/cli.rs` (`ayuda`, dispatch, `publicar_paquete`, `self_update`, comandos registry/login/install/add/update/remove).
- Registry/BPK: `prototipo/src/cliente_remoto.rs`, `prototipo/src/servidor/{mod,config,db,errores,middleware,auth,modelo,rutas,main}.rs`, `prototipo/migrations/*.sql`.
- Crates.io: `prototipo/Cargo.toml`, `prototipo/README.md`, `prototipo/src/lib.rs`.
- Tests: `tests/manifiesto_unificado.rs`, `tests/self_update_e2e.rs`, `tests/cli.rs`, `tests/proyectos.rs`, `tests/paquetes.rs`, `tests/bpk.rs`, `tests/remoto_e2e.rs`, `tests/registry_integration.rs`, `tests/registry_cli_e2e.rs`.

## 5. Evidencia por hallazgo

| # | Hallazgo | Clase | Evidencia | Detalle |
|---|---|---|---|---|
| M1 | Base de parseo compartida `proyecto` → `paquetes` | **PASS** | `proyecto.rs:37-43` delega a `paquetes::parsear_manifiesto`; `paquetes.rs` acepta plano/`[paquete]`/`entrada` | Reduce dualidad previa. |
| M2 | Dualidad residual de validación/contrato entre vistas | **PARTIALLY VERIFIED** | `paquetes.rs` versión laxa (`version_valida`), `entrada` opcional; `proyecto.rs` semver estricto X.Y.Z y valida entrada. Dos structs distintos. CLI mezcla vistas (`proyecto::cargar_manifiesto` en run/build/docs/info/doctor; `paquetes::cargar_manifiesto` en install/add/update/remove/publish). | Unifica parseo base, no elimina todas las diferencias semánticas por consumidor. |
| M3 | Resolución lock base-aware | **PASS** | `paquetes.rs` añade `resolver_desde_bloqueo_en`; evaluador/semántico usan base cargador/proyecto; fallback CWD preservado. | Mejora causa raíz CWD; fallback silencioso a `None` en hash mismatch persiste. |
| M4 | `add` opera sobre CWD | **CONFIRMED** (limitación) | `cli.rs` `add` fuerza base `"."` y actualiza. | No expone ruta objetivo; install/update sí aceptan ruta. |
| M5 | Resolución legacy `importar` y cargador `usar` coexisten | **PARTIALLY VERIFIED** | `evaluador.rs`/`semantico.rs` fallback por lock+convenciones; `cargador.rs` resuelve/canoniza/contiene raíz. | Dos estrategias según camino; no regresión confirmada, pero superficie compleja. |
| S1 | Ed25519 verify_strict + SHA-256 + anti-downgrade semver | **PASS** | `cli.rs` self_update verifica firma sobre `version\nurl\nsha`, sha256, semver downgrade; tests 5/5 PASS. | Base criptográfica presente. |
| S2 | Recuperación ante interrupción/corte no implementada | **CONFIRMED** (riesgo alto) | Lock `create_new` + `Drop`; sin journal/recovery; ventana backup→rename final puede dejar destino ausente; lock stale tras crash. Docs reconocen best-effort. | No afirmar atomicidad transaccional. |
| S3 | Bypass anti-downgrade con versión no-semver | **CONFIRMED** (riesgo medio) | Si semver parse falla, solo bloquea igualdad; versión diferente no-semver puede continuar. | Sin test de no-semver. |
| S4 | Allowlist por esquema, no por origen confiable | **PARTIALLY VERIFIED** | Acepta `file://`, `localhost/127.0.0.1 http`, `https://` cualquier host. | Mejor que antes, pero `https://*` es amplio. |
| S5 | `file://` lee completo en memoria sin límite previo | **CONFIRMED** (riesgo medio/bajo) | manifiesto/artefacto file:// usan `read_to_string/read`; HTTP limita streaming a 256MB. | Inconsistencia de control de tamaño. |
| S6 | Sin hardening symlink/ruta destino/post-verificación | **CONFIRMED** (riesgo medio) | No canonicaliza destino, no rechaza symlink, no re-hash post-apply, chmod solo Unix. | Depende de modelo de amenaza. |
| P1 | PM local/BPK/integridad/trust/nonce | **PASS** | `paquetes.rs`, `cliente_remoto.rs`, `bpk.rs` 7/7, `paquetes.rs` 54/54, `remoto_e2e.rs` PASS previo. | Fuerte en local/aislado mock. |
| P2 | Registry remoto aislado | **PARTIALLY VERIFIED** | `registry_integration.rs` 2/2 y `registry_cli_e2e.rs` 1/1 PASS previos, `#[ignore]`, PG aislado. | No CI por defecto; no productivo. |
| P3 | Registry público productivo | **NOT IMPLEMENTED / NOT VERIFIED** | No evidencia de despliegue público. README lo limita. | No presentar como productivo. |
| P4 | Servidor re-firma publicación; contrato firma cliente ambiguo | **CONFIRMED** (riesgo medio) | CLI envía firma/clave vacías si no firma local; servidor firma con `registry.key`; modelo requiere campos. | Contrato debe documentarse claramente. |
| P5 | Resolución versiones subconjunto SemVer manual | **PARTIALLY VERIFIED** | `version_compatible` soporta `*`, exacto, `>=`, `^`, `~`; no `semver::VersionReq` completo. | Suficiente para casos actuales, no full SemVer. |
| C1 | crates.io metadata/README/rust-version | **PASS** | `Cargo.toml` 0.8.0, edition 2024, `rust-version=1.94`, metadata; README alineado. | Declarado, no certificado por matriz. |
| C2 | Package/publish dry-run limpio sin `--allow-dirty` | **PASS** | `/tmp/bsk08-clean/prototipo`: `cargo package --locked` PASS; `cargo publish --dry-run --locked` PASS (135 files, 475.9KiB, dry-run abort). | Reproducible en copia limpia. |
| C3 | Compatibilidad API 0.7.0→0.8.0 | **NOT VERIFIED** | `cargo-semver-checks` no disponible; API 0.x amplia en `lib.rs`. | Bloqueo de herramienta. |
| C4 | MSRV 1.94 certificada | **NOT VERIFIED** | Declarada por evidencia deps (sqlx 0.9.x); sin matriz toolchains. | Riesgo de build en entornos menores. |

## 6. Comandos ejecutados y resultados

| Comando | Resultado |
|---|---|
| `git branch --show-current && git rev-parse --short HEAD && git status --short` | `main`, `54c34e2`, 30 entradas |
| `git diff --stat` | 18 files, +1585/-197 |
| `cargo test --test manifiesto_unificado --test self_update_e2e --test cli --test proyectos --test paquetes --test bpk --locked` (prototipo) | PASS (4/5/54/14/54/7) |
| `cargo fmt --check` (previo, Etapa 2) | PASS |
| `cargo check --workspace --locked` (previo) | PASS |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` (previo) | PASS |
| `cargo test --workspace --locked --no-fail-fast` (previo) | PASS tras alinear 3 tests de contrato; reruns cli 54/54, proyectos 14/14 |
| `cargo doc --no-deps` (previo) | PASS |
| `cargo package --locked` (copia limpia `/tmp/bsk08-clean`, sin `--allow-dirty`) | PASS |
| `cargo publish --dry-run --locked` (copia limpia, sin `--allow-dirty`) | PASS (dry-run) |
| `cargo semver-checks --version` | No disponible |

## 7. Pruebas no ejecutadas y motivos

| Prueba | Motivo | Clasificación |
|---|---|---|
| `cargo-semver-checks` 0.7.0→0.8.0 | Herramienta no instalada | **BLOCKED** |
| Matriz MSRV 1.94 (y mínima real) | No toolchains/CI dedicadas en entorno | **NOT VERIFIED** |
| Registry integration/CLI E2E `--ignored` en esta auditoría | No reejecutadas en esta pasada; evidencia previa reciente existe | **PARTIALLY VERIFIED** (evidencia previa) |
| Self-update interrupción/SIGKILL/corte/lock stale/symlink | No hay pruebas implementadas; no se añadieron | **NOT VERIFIED** |
| Certificación multiplataforma | Sin runners/dispositivos | **NOT VERIFIED** |
| Pruebas adversariales completas BPK/supply chain | Cobertura parcial existente | **PARTIALLY VERIFIED** |

## 8. Regresiones confirmadas

- **No se confirmaron regresiones funcionales en las pruebas reproducidas.** 
- Hubo 3 tests ajustados durante Etapa 2 por cambio de contrato intencional (help CLI y validación nombre proyecto alnum inicial). Clasificados como **cambio de contrato documentado**, no regresión oculta; deben permanecer visibles en el reporte.

## 9. Riesgos pendientes

| Riesgo | Severidad | Clase |
|---|---|---|
| Self-update sin recuperación ante interrupción/corte; lock stale | Alta | CONFIRMED |
| Bypass anti-downgrade con versión no-semver | Media | CONFIRMED |
| Self-update symlink/ruta destino sin hardening; no post-verificación | Media | CONFIRMED |
| Allowlist self-update por esquema (`https://*`) | Media | PARTIALLY VERIFIED |
| Dualidad residual de validación manifiesto proyecto/paquetes | Media | PARTIALLY VERIFIED |
| `instalar-remoto` no integra lock/grafo proyecto | Media | CONFIRMED |
| Contrato firma server-side publish ambiguo | Media | CONFIRMED |
| Semver API 0.7.0→0.8.0 no verificado | Media | NOT VERIFIED |
| MSRV 1.94 no certificada por matriz | Media | NOT VERIFIED |
| Registry productivo no evidenciado | Alta (comunicacional/operativa) | NOT IMPLEMENTED |

## 10. Compatibilidad 0.7.0 → 0.8.0

- **Estado:** **NOT VERIFIED** automáticamente (semver-checks ausente).
- **Observaciones manuales:** bump mayor de minor en 0.x; cambios de contrato/CLI/help/manifest; `rust-version` añadido (1.94) puede romper usuarios con toolchains menores; superficie `pub` amplia. README declara API 0.x en evolución.
- **Clasificación:** PARTIALLY VERIFIED por evidencia manual, NOT VERIFIED por herramienta.

## 11. Estado real de BPM y registry

| Capa | Estado |
|---|---|
| BPM local (manifest/lock/resolve/install/add/update/remove/BPK/integridad/firma) | **PASS / verificado localmente** |
| Registry mock/aislado | **PARTIALLY VERIFIED** (remoto_e2e, registry tests ignorados con evidencia previa) |
| Registry remoto desplegado | **NOT VERIFIED** |
| Registry público productivo | **NOT IMPLEMENTED** |

## 12. Estado de seguridad de self-update

- **Controles presentes:** firma Ed25519 strict, SHA-256, anti-downgrade semver (parseable), allowlist esquema, límite 256MB, lock básico, backup `.bak`, rollback best-effort en fallo rename final, verify-only.
- **Brechas:** recuperación ante interrupción ausente, lock stale, bypass no-semver, hardening symlink/ruta/permiso incompleto, allowlist origen amplia, no post-verificación. 
- **Clasificación:** **PARTIALLY VERIFIED**. No declarar atomicidad/recuperación transaccional garantizada.

## 13. Preparación real para crates.io

- **Técnicamente cerca en empaquetado limpio:** `cargo package --locked` y `cargo publish --dry-run --locked` PASS en copia limpia sin `--allow-dirty`. 
- **No listo para publicación:** semver-checks bloqueado, MSRV no certificada por matriz, registry productivo no evidenciado, multiplataforma no certificada, riesgos self-update documentados. 
- **Clasificación:** **NOT READY FOR PUBLICATION**.

## 14. Dictamen final

### A. Aceptación técnica de las correcciones de Etapa 2
**ACCEPTED WITH EXCLUSIONS**

**Justificación:** las correcciones Etapa 2 abordan las causas raíz principales identificadas (unificación base de manifiesto, CWD lock-aware, alineación CLI/docs, hardening self-update con E2E básico, MSRV declarada, validaciones reproducibles y package/publish dry-run limpio). La evidencia de pruebas independientes es verde en las áreas relevantes. Se excluyen de aceptación plena: recuperación transaccional self-update, bypass no-semver, hardening symlink/ruta, dualidad residual de validación manifiesto, `instalar-remoto` no integrado a lock/grafo, y verificación semver/MSRV matriz.

### B. Preparación para publicación de crates.io 0.8.0
**NOT READY FOR PUBLICATION**

**Justificación:** aunque el dry-run limpio pasa, faltan gates de confianza necesarios: semver-checks (bloqueado), certificación MSRV por matriz, decisión explícita sobre riesgos self-update/registry/productivo/multiplataforma, y autorización humana. `cargo publish --dry-run` exitoso no es suficiente.

## 15. Bloqueos antes de autorizar publicación

1. Ejecutar/obtener `cargo-semver-checks` 0.7.0→0.8.0 o revisión manual formal aprobada.
2. Certificar MSRV 1.94 en CI/matriz o ajustar `rust-version` con evidencia.
3. Decidir y documentar límites de self-update (sin garantizar recuperación ante interrupción) o implementar recuperación robusta.
4. Mantener registry productivo como NO IMPLEMENTADO hasta evidencia de despliegue/operación.
5. Autorización humana explícita. No publicar sin ella.