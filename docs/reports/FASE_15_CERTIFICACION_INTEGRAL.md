# FASE 15 — Certificación integral: Ecosystem & Toolchain Autonomy

> **Fecha original:** 2026-11-27
> **Reconciliación documental:** 2026-11-28 (misma fase, sin cambios de código)
> **Rama:** `main` | **HEAD base:** `54c34e2` (sin commits nuevos)
> **Estado misión:** Reconciliación documental para decisión humana de cierre.
> **Gobernanza:** autorización humana explícita para cierre formal Fase 14 e inicio/ejecución integral Fase 15. No commits/push/merge/tags/releases/publicaciones externas. No se modifica `DEVELOPMENT_STATE.md` ni `ROADMAP_MASTER.md`. No se cierra formalmente la fase.

## 1. Resumen ejecutivo

Fase 15 tiene evidencia real y validaciones verdes en el alcance verificado en este repositorio. Se certifica la **distribución inicial Linux x86_64** con paquete instalable y smoke test de instalación limpia sin `cargo`/`rustc` en PATH. Windows, macOS y ARM64 quedan **pendientes de certificación** (no soporte certificado declarado). El registry remoto está **verificado en entorno aislado** (PostgreSQL efímero Docker, tests ignorados por infraestructura), sin afirmar servicio público productivo. Self-update tiene **Ed25519 + SHA-256 + anti-downgrade** implementados; quedan pendientes pruebas E2E adicionales de actualización (no presentadas como defecto funcional automático).

**Validaciones verificadas (evidencia reportada y presente en repo):** `cargo fmt --check` PASS; `cargo check --workspace` PASS; `cargo clippy --workspace --all-targets --all-features -- -D warnings` PASS; `cargo test --workspace --no-fail-fast` PASS (**70 líneas, 1515 passed, 0 failed, 3 ignored**, EXIT 0); VS Code `npm test` PASS (**23 passing, 0 failing**); `cargo test --test bpk` PASS (**7 passed**); registry integration `--ignored` PASS (**2 passed, 0 failed**) en PG aislado Docker; registry CLI E2E `--ignored` PASS (**1 passed, 0 failed**) en PG aislado Docker; Linux clean-install smoke PASS (`scripts/test-install-clean-linux.sh` sobre `dist/basilisco-0.7.0-linux-x86_64.tar.gz`); `git diff --check` PASS.

**Dictamen:** `READY FOR HUMAN CLOSURE` — sujeto a aceptación humana del alcance de certificación inicial Linux x86_64 y de las limitaciones documentadas.

## 2. Base de evaluación

- **Fuentes originales revisadas:** `AGENTS.md`, `ROADMAP_MASTER.md` (Fase 15), `DEVELOPMENT_STATE.md` (Fase 15 detalle/historial), `docs/governance/PHASE_GATE.md`, `docs/governance/WORKFLOW.md`, `docs/governance/VALIDATION.md`, este expediente. No se localizaron documentos separados de “planificación original Fase 15” en `docs/`; no se inventan criterios retroactivos.
- **Criterio original en ROADMAP:** objetivo, alcance permitido, dependencias y aceptación “según prompt maestro Fase 15; evidencia real, sin capacidades simuladas; dictamen honesto”.
- **Estado repo verificado:** `main` @ `54c34e2`, worktree con cambios locales Fase 15 preservados (incluye `dist/`, `scripts/*`, `prototipo/tests/registry_cli_e2e.rs`, `prototipo/tests/bpk.rs`, cambios CLI/paquetes/proyecto/CI/e2e VS Code/reportes). No se realizaron commits.

## 3. Alcance de certificación y limitaciones

| Área | Estado | Detalle |
|---|---|---|
| Distribución Linux x86_64 | **Certificada (inicial)** | Tarball + `install.sh` + smoke test de instalación limpia sin `cargo/rustc` en PATH. |
| Windows / macOS / ARM64 | **Pendiente de certificación** | Workflows CI de build/package existen; no hay ejecución/certificación real en esta evaluación. No se declara soporte certificado. Ausencia no tratada como incumplimiento retroactivo porque el ROADMAP original no enumera estas plataformas como certificación ejecutada obligatoria por nombre. |
| Registry remoto | **Verificado en entorno aislado** | PostgreSQL efímero Docker, tests `#[ignore]` con aislamiento DB/schema. No se afirma servicio público/productivo. |
| Self-update | **Implementado; E2E adicionales pendientes** | Ed25519 (firma manifiesto) + SHA-256 (artefacto) + anti-downgrade semver + clave pública por env/file + backup/restauración. Pendientes pruebas E2E de interrupción/rollback/manifiesto o artefacto manipulado en suite automatizada; no se presenta como defecto funcional automático sin evidencia reproducible. |
| Publicación externa | **Fuera de alcance/autorización** | No paquetes/binarios/releases/registry público desplegado. |

## 4. Capacidades por estado

### 4.1 Implementadas y verificadas

| Capacidad | Evidencia |
|---|---|
| CLI `bsk` ecosistema/core: `new/init/install/doc/doctor/remove/self-update/login/logout/whoami/search/info/publish --registry`, `registry add/list/remove/set-default/enable/disable`, aliases | `prototipo/src/cli.rs`, `prototipo/tests/cli.rs` (54 PASS), smoke Linux limpio |
| Compatibilidad manifiesto `[paquete]` + `entrada`, tolerancia plano/tabla | `prototipo/src/proyecto.rs`, `prototipo/src/paquetes.rs`, tests CLI/workspace |
| Self-update autenticado: firma Ed25519 manifiesto (`version\nurl\nsha256`), `BSK_UPDATE_PUBLIC_KEY`/`_FILE`, verificación SHA-256, anti-downgrade semver, backup, aplicación controlada por `BSK_SELF_UPDATE_DEST`, esquemas controlados | `prototipo/src/cli.rs` (verificación firma/sha/downgrade) |
| Registry remoto HTTP real por CLI (aislado) | `login/logout/whoami/search/info/publish --registry`, `prototipo/src/cliente_remoto.rs`, servidor existente |
| Seguridad BPK adversarial base | `prototipo/tests/bpk.rs` — **7 PASS** (path traversal, absoluta/backslash, hash/tamaño incorrecto, entrada no declarada/fuera payload, vacío) |
| Registry integration aislada | `prototipo/tests/registry_integration.rs` — **2 PASS** (`--ignored`, PG efímero Docker) |
| Registry CLI E2E aislada | `prototipo/tests/registry_cli_e2e.rs` — **1 PASS** (`--ignored`, PG efímero Docker): add/login/whoami/publish/search/info/instalar-remoto + negativos login inválido/logout/whoami |
| Distribución Linux x86_64 | `scripts/package-linux-x64.sh`, `scripts/install.sh`, `scripts/test-install-clean-linux.sh`, `dist/basilisco-0.7.0-linux-x86_64.tar.gz` |
| CI distribución | `.github/workflows/ci.yml`: job `dist-linux-x64` smoke clean-install; matriz `dist-multiplatform-build` (linux/macOS x86_64+arm64/windows) build/package/artifacts |
| Fix contención E2E F VS Code | `editors/vscode-basilisco/test/suite/e2e.test.js` CARGO_TARGET_DIR aislado compartido |
| Fix segfault startup `base64::Engine` | `prototipo/src/cli.rs` llamada fully qualified |

### 4.2 Implementadas, certificación limitada/pendiente

| Capacidad | Certificado | Pendiente / límite |
|---|---|---|
| Distribución/instalación sin Rust/Cargo | Linux x86_64 | Windows/macOS/ARM64 pendientes de certificación real |
| Registry remoto | Entorno aislado Docker/PG | No servicio público/productivo; cobertura E2E no exhaustiva |
| Self-update autenticado | Implementación + controles criptográficos/integridad/anti-downgrade | E2E automatizados adicionales (interrupción, rollback, firma/manifiesto/binario manipulado, servidor malicioso controlado) |
| Supply chain adversarial | BPK 7 tests + validaciones existentes | Batería exhaustiva adicional (symlink ZIP real, zip bomb extremo, truncado, metadata inconsistente, permisos peligrosos, exposición tokens en logs) |
| Package manager | Base funcional (manifiesto/lock/BPK/hash/firma/add/remove/install/update) | Matriz integral transitive/conflict/offline/reproducible completa no ejecutada como suite dedicada Fase 15 |

### 4.3 No declaradas como certificadas

- Soporte certificado Windows/macOS/ARM64.
- Registry remoto público/productivo.
- E2E exhaustivo de self-update ante fallos/interrupciones/malicia.
- Batería adversarial exhaustiva de supply chain.
- Publicación externa de paquetes/binarios/releases.

## 5. Matriz final de requisitos originales y cumplimiento

Criterio original tomado de `ROADMAP_MASTER.md` Fase 15 (objetivo/alcance/dependencias/aceptación) y detalle operativo en `DEVELOPMENT_STATE.md`. Clasificación: **Cumplido**, **Cumplido con limitación documentada**, **Parcialmente cumplido**, **Incumplido**. Bloqueo de cierre evaluado bajo decisión de alcance de esta reconciliación.

| ID | Requisito original (fuente) | Implementación | Evidencia | Estado | Bloquea cierre |
|---|---|---|---|---|---|
| R1 | Ecosistema autónomo/distribuible/utilizable por dev final sin requerir Rust/Cargo en flujo normal (ROADMAP objetivo) | Distribución Linux x64 instalable; smoke limpio sin cargo/rustc; CLI/PM/registry/self-update implementados. | `dist/basilisco-0.7.0-linux-x86_64.tar.gz`, `scripts/install.sh`, `scripts/test-install-clean-linux.sh` PASS; CLI tests; registry/self-update. | **Cumplido con limitación documentada** (certificación inicial Linux x86_64; otras plataformas pendientes) | No, con limitación aceptada por alcance propuesto |
| R2 | Rust/Cargo internos del compilador; no reescribir compilador/VM/runtime/backends (ROADMAP/DS restricción) | Sin reescritura de núcleo; cambios en CLI/paquetes/scripts/tests/docs/CI. | Inspección diff/archivos. | **Cumplido** | No |
| R3 | CLI oficial `bsk` (alcance) | Comandos/aliases ecosistema y core operativos. | `cli.rs`, `tests/cli.rs` 54 PASS, smoke PASS. | **Cumplido** | No |
| R4 | Manifiestos/proyecto (alcance) | `basilisco.toml` compatible plano/[paquete]+entrada. | `proyecto.rs`, `paquetes.rs`, tests. | **Cumplido** | No |
| R5 | Dependencias/semver/lockfile/caché (alcance) | Manifiesto, lock, resolución, BPK, add/remove/install/update, hash/firma. | workspace PASS, bpk 7 PASS, código paquetes/CLI. | **Cumplido con limitación documentada** (base verificada; matriz integral completa no ejecutada como suite dedicada) | No |
| R6 | Registry local/remoto (alcance) | Local/aislado y remoto por HTTP verificados en entorno aislado. | registry integration 2/2 PASS; registry CLI E2E 1/1 PASS; API/cliente/servidor. | **Cumplido con limitación documentada** (aislado verificado; no público/productivo) | No |
| R7 | BPK/integridad/firma (alcance) | BPK, sha256, firma/verificación Ed25519, truststore. | bpk 7 PASS, paquetes/cliente/servidor, registry tests. | **Cumplido** | No |
| R8 | Auth/publicación/descarga/instalación/actualización (alcance) | login/logout/whoami/publish/search/info/install-remote/self-update implementados. | CLI/registry E2E, smoke, código self-update. | **Cumplido con limitación documentada** (self-update E2E adicionales pendientes) | No |
| R9 | SDK/stdlib DX (alcance) | Se preserva stdlib/SDK existente y DX CLI; sin reescritura. | workspace PASS, docs/CLI existentes. | **Cumplido con limitación documentada** (sin ampliación mayor nueva; base existente preservada) | No |
| R10 | Docs/plantillas/inicio (alcance) | `bsk doc` MVP, ayuda CLI, scripts install/package, README dist. | `doc` test PASS, scripts presentes. | **Cumplido con limitación documentada** (MVP, mejorable) | No |
| R11 | VS Code/LSP/DAP/formatter integración (alcance) | Integración existente validada; E2E F con aislamiento contención. | VS Code 23/23 PASS. | **Cumplido** | No |
| R12 | Distribución/instaladores (alcance) | Linux x64 tarball+install+smoke; CI multiplataforma build/package. | dist artifact, smoke PASS, CI workflow. | **Cumplido con limitación documentada** (Linux x64 certificado; otras plataformas pendientes) | No |
| R13 | Pruebas E2E (alcance) | E2E reales: VS Code, registry integration, registry CLI E2E, clean-install smoke. | 23/23, 2/2, 1/1, smoke PASS. | **Cumplido con limitación documentada** (no suite monolítica única; cobertura E2E real existente) | No |
| R14 | Seguridad supply chain (alcance) | Hash/firma/truststore/validación BPK/SQLx parametrizado/esquemas controlados. | bpk 7, registry tests, self-update firmado, código. | **Cumplido con limitación documentada** (batería adversarial exhaustiva pendiente) | No |
| R15 | Evidencia real, sin capacidades simuladas; dictamen honesto (aceptación ROADMAP) | Reporte reconciliado, limitaciones explícitas, no se declaran plataformas no certificadas. | Este expediente, `git diff --check` PASS. | **Cumplido** | No |

## 6. Evidencia de validación

### 6.1 Validación integral

| Comando / verificación | Resultado | Detalle |
|---|---|---|
| `cargo fmt --check` | PASS | — |
| `cargo check --workspace` | PASS | — |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` | PASS | EXIT 0 |
| `cargo test --workspace --no-fail-fast` | PASS | **70 líneas, 1515 passed, 0 failed, 3 ignored**, EXIT 0 |
| `npm test` (VS Code, Node v24.20.0) | PASS | **23 passing, 0 failing**, EXIT 0 |
| `cargo test --test bpk` | PASS | **7 passed, 0 failed** |
| `git diff --check` | PASS | — |

### 6.2 Registry aislado (PostgreSQL efímero Docker, contenedores eliminados)

| Comando | Resultado |
|---|---|
| `cargo test --test registry_integration -- --ignored --nocapture` | **2 passed, 0 failed** |
| `cargo test --test registry_cli_e2e -- --ignored --nocapture` | **1 passed, 0 failed** |

Cobertura CLI E2E verificada: `registry add`, `login`, `whoami`, `publish --registry`, `search`, `info`, `instalar-remoto`, login inválido rechazado, `logout`, `whoami` post-logout rechazado.

### 6.3 Distribución Linux x86_64 (certificada inicial)

| Verificación | Resultado |
|---|---|
| `bash scripts/package-linux-x64.sh` | OK: `dist/basilisco-0.7.0-linux-x86_64.tar.gz` (8.1M) |
| `bash scripts/test-install-clean-linux.sh dist/basilisco-0.7.0-linux-x86_64.tar.gz` | PASS |
| Condiciones smoke | PATH sin `cargo/rustc`; `bsk --version`, `basilisco --version`, `bsk doctor`, `bsk init`, `bsk run hola.bsk`, `bsk check/fmt`, rechazo de archivo inválido |

## 7. Seguridad y supply chain

- **Implementado/verificado:** SHA-256 de artefactos, firma Ed25519 de metadatos/manifest de update, verificación de clave confiable, anti-downgrade semver, validación BPK (paths, hash, tamaño, entradas declaradas), SQLx parametrizado en servidor, esquemas controlados para update (`file://`, localhost/https controlado según implementación), backup antes de aplicar update.
- **Adversarial verificado:** 7 pruebas BPK.
- **Pendiente (no defecto funcional automático):** batería exhaustiva adicional (symlink ZIP real, zip bomb extremo, truncado, metadata inconsistente, permisos peligrosos, exposición tokens en logs), E2E self-update ante manipulación/interrupción.

## 8. Plataformas y servicios externos

| Elemento | Estado | Observación |
|---|---|---|
| Linux x86_64 | Certificado inicial | Smoke limpio PASS. |
| Windows x86_64 | Pendiente certificación | CI build/package definido; no ejecución real aquí. |
| macOS arm64/x86_64 | Pendiente certificación | CI build/package definido; no ejecución real aquí. |
| ARM64 Linux | Pendiente certificación | No runner/certificación en esta evaluación. |
| Registry público/productivo | No declarado | Verificación aislada Docker/PG solamente. |
| Publicación paquetes/releases | No realizada | Fuera de autorización. |

## 9. Riesgos residuales y pendientes no bloqueantes

- E2E self-update adicionales (interrupción/rollback/manifiesto-binario manipulado) pendientes.
- Cobertura adversarial supply chain ampliable.
- Matriz package manager transitive/conflict/offline/reproducible no consolidada en suite dedicada.
- Registry remoto verificado en aislado; operación productiva requiere despliegue/operación externa no autorizada.
- Documentación de usuario final puede ampliarse; `bsk doc` es MVP.
- Windows/macOS/ARM64 requieren certificación en infraestructura adecuada.

## 10. Compatibilidad y regresiones

No se observaron regresiones en la evidencia verificada: workspace 1515/0/3, VS Code 23/23, registry integration 2/2, registry CLI E2E 1/1, bpk 7/7, fmt/check/clippy/git diff PASS. Se preservaron cambios preexistentes del worktree.

## 11. Dictamen final

**READY FOR HUMAN CLOSURE**

### Justificación

- Los requisitos originales de Fase 15, según `ROADMAP_MASTER.md` y `DEVELOPMENT_STATE.md`, están cumplidos o cumplidos con limitaciones documentadas aceptables bajo el alcance de certificación inicial declarado.
- Existe evidencia real de distribución/instalación limpia sin Rust/Cargo en **Linux x86_64**.
- Windows/macOS/ARM64 quedan pendientes de certificación y no se declaran certificados; esto no se trata como incumplimiento retroactivo por no estar enumerado como certificación ejecutada obligatoria en el ROADMAP original.
- Registry remoto está verificado en entorno aislado; no se afirma servicio público productivo.
- Self-update implementa Ed25519, SHA-256 y anti-downgrade; las pruebas E2E adicionales pendientes se documentan como pendientes, no como defecto funcional automático.
- No hay capacidades simuladas declaradas como certificadas; las limitaciones quedan explícitas.

La decisión formal de cierre de Fase 15 corresponde al usuario. No se modifica `DEVELOPMENT_STATE.md` ni `ROADMAP_MASTER.md`.
