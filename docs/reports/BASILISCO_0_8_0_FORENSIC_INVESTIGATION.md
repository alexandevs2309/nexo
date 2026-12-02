# BASILISCO 0.8.0 — Investigación forense y plan de resolución de brechas

> **Etapa:** 1 (investigación forense, solo lectura; sin modificaciones de código)  
> **Fecha:** 2026-11-28  
> **Rama/HEAD:** `main @ 54c34e2`  
> **Worktree:** sucio (22 entradas en `git status --short`); cambios preexistentes Fase 15 + preparación 0.8.0 + reportes untracked preservados.  
> **Gobernanza:** AGENTS.md y `.opencode/skills/basilisco-governance/SKILL.md` leídos. No se modificó `DEVELOPMENT_STATE.md` ni `ROADMAP_MASTER.md`. No commits/push/merge/tags/releases/publicaciones.

## 1. Resumen ejecutivo

La investigación confirma brechas reales que impiden declarar ecosistema totalmente verificado y crates.io 0.8.0 listo para publicación. Las brechas más relevantes son: **dualidad de contrato de `basilisco.toml`** (`proyecto.rs` vs `paquetes.rs`), **inconsistencias CLI/help/docs** (incluyendo `publish` remoto documentado como local-only), **entorno de validación degradado por disco al 99%** (causa probable de fallos ambientales de package/tests), **self-update con controles criptográficos parciales pero sin hardening E2E/crash-safety**, **registry/productivo no evidenciado** (solo local/aislado), y **MSRV no declarada** con piso real de dependencias >= 1.94.0 (sqlx 0.9.x), además de ausencia de `cargo-semver-checks`.

No hay evidencia de que la preparación 0.8.0 haya roto funcionalidad central; pero la validación post-bump no es concluyente por fallo ambiental. La Etapa 2 debe priorizar contrato canónico de manifiesto, coherencia CLI/docs, recuperación segura de disco, E2E self-update, verificación registry/PM, MSRV/semver y paquete reproducible.

## 2. Estado real del repositorio y worktree

| Ítem | Evidencia |
|---|---|
| Rama | `main` (`git branch --show-current`) |
| HEAD | `54c34e2 Fase 14: auditoría integral, correcciones, certificación y respaldo de worktree` |
| Worktree sucio | `git status --short` = 22 entradas. Modificados: `.github/workflows/ci.yml`, `DEVELOPMENT_STATE.md`, `ROADMAP_MASTER.md`, `editors/vscode-basilisco/test/suite/e2e.test.js`, `prototipo/Cargo.lock`, `prototipo/Cargo.toml`, `prototipo/README.md`, `prototipo/src/cli.rs`, `prototipo/src/paquetes.rs`, `prototipo/src/proyecto.rs`, `prototipo/src/semantico.rs`, `prototipo/tests/bpk.rs`, `prototipo/tests/cli.rs`. Eliminado: `prototipo/tests/_tmp_dbg_sols.rs`. Untracked: `dist/`, `docs/reports/BASILISCO_ECOSYSTEM_FORENSIC_AUDIT.md`, `docs/reports/CRATES_IO_0_8_0_READINESS.md`, `docs/reports/FASE_15_CERTIFICACION_INTEGRAL.md`, `prototipo/tests/registry_cli_e2e.rs`, `scripts/install.sh`, `scripts/package-linux-x64.sh`, `scripts/test-install-clean-linux.sh`. |
| Disco | `/dev/sda3 108G 102G 1.2G 99% /` ; inodos 16% usados. |
| Grandes consumidores | `prototipo/target` 23G; `/tmp/bsk-e2e-f-target-shared` 2.5G; `/tmp/bsk-e2e-f-target-6UPpg1` 693M; `~/.rustup` 716M; `~/.cargo/registry` 340M; ~198 entradas en `/tmp` incluyendo `bn-*`/`mbn-*` (4.5M c/u muestra). |
| Toolchain | `rustc 1.99.1`, `cargo 1.99.1` (observado por subagente MSRV). `cargo-semver-checks` no instalado (`cargo semver-checks --version` => no such command). |

**Cambios preexistentes a preservar (no tocar/deshacer):** todos los listados arriba; en especial Fase 15 worktree changes y preparación 0.8.0 ya presente.

## 3. Hallazgos confirmados

### A. Contrato del manifiesto — dualidad confirmada

| Hallazgo | Evidencia | Causa raíz | Riesgo | Solución propuesta |
|---|---|---|---|---|
| Dos modelos/parsers para `basilisco.toml` | `proyecto.rs:14-20,39-121,137-164,200-285` define `Manifiesto{nombre,version,entrada}`, parsea flat o `[paquete]` con `toml+serde`, valida semver `X.Y.Z`, `entrada` sin `..`/absoluta. `paquetes.rs:23-25,27-60,95-181,1314-1402` define `Manifiesto{paquete,dependencias}`, parser custom, solo `[paquete]`/`[dependencias]`, versión laxa, deps con ruta/hash/firma/clave/registro/nonce/expira/autorizado. | Evolución paralela: `proyecto.rs` orientado a ejecución/scaffolding; `paquetes.rs` orientado a PM/seguridad/lock. | Alto: mismo archivo, reglas distintas; comandos aceptan/rechazan distinto; drift y regresiones. | Definir contrato canónico único con capa de compatibilidad: un modelo de manifiesto compartido (o parser común) que soporte campos de proyecto + deps; reglas explícitas por contexto; validación unificada y pruebas de compatibilidad. |
| Consumidores divididos | CLI: `run/build/docs/doctor/info(local)` usan `proyecto::cargar_manifiesto` (`cli.rs:110-122,173-176,360-383,1015-1021,1062-1068,1547-1565`); `install/add/update/publish` usan `paquetes::cargar_manifiesto` (`cli.rs:2323,2433,2562,2655,...`). Runtime import fallback usa `resolver_desde_bloqueo` desde CWD (`evaluador.rs:7513-7529`, `semantico.rs:2975-2990`, `paquetes.rs:1275-1289`). | Ausencia de contrato compartido. | Medio/Alto: comportamiento depende de comando/CWD. | Centralizar carga/validación; hacer resolución lock relativa a raíz de proyecto/cargador donde corresponda. |
| Validación nombre/versión divergente | `proyecto::validar_nombre_proyecto` letra inicial (`proyecto.rs:167-197`); `paquetes::nombre_valido` alnum inicial, max 64 (`paquetes.rs:1292-1302`). `proyecto` semver estricto; `paquetes` laxo + compat `* >= ^ ~`; `publish` exige semver estricto (`cli.rs:2662-2669`). | Reglas locales por subsistema. | Medio: manifiesto válido en un flujo, inválido en otro. | Tabla de reglas canónica; normalizar/validar por fase (proyecto vs publicación vs dependencia). |
| `proyecto.rs` header/impl drift | Header dice parser custom sin deps externas (`proyecto.rs:1-10`) pero usa `toml+serde` (`:15,41-94`). | Deuda documental/código. | Bajo/Medio: confunde mantenimiento. | Alinear doc/comentario con implementación o refactorizar realmente. |

### B. CLI y documentación — inconsistencias confirmadas

| Hallazgo | Evidencia | Riesgo | Solución |
|---|---|---|---|
| `publish` ayuda contradice comportamiento real | `ayuda()` dice “empaqueta BPK local (sin HTTP remoto)” y nota final repite “no realiza subida HTTP remota” (`cli.rs:1697-1699,1717`); parser acepta `--registry=<alias>` y hace POST `/api/v1/publish` (`cli.rs:308-314,2646-2647,2784-2855`). README prototipo sí muestra `publish --registry` (`prototipo/README.md:99`). | Alto: usuario mal informado sobre flujo remoto. | Corregir help, nota, usage, README y docs para reflejar modos local/remoto con precondiciones. |
| Comandos existentes no documentados en help | `demo` (`cli.rs:160-163`), `instalar-remoto` (`391-401`), `paquetes` (`644-650`) registrados; ausentes en `ayuda()` (`1678-1718`). `registry` solo parcial en README. | Medio: capacidad oculta o descubribilidad pobre. | Decidir política: documentar oficialmente o marcar interno/experimental; actualizar help coherentemente. |
| Aliases/flags incompletos en help | Aliases reales incluyen `ayuda`, `version`, `r`, `compilar`, `docs`, `selfupdate` (`cli.rs:151-158,164,356,623,631`); help lista subset (`1714-1715`). Flags omitidos: `nuevo proyecto --plantilla`, `depurar --punto-funcion`, `login/logout/whoami` args, `--motor/--engine`, direct file exec. | Medio. | Actualizar help completa y precisa; añadir tests de help/contrato. |
| Arg/extension mismatch | `build` acepta `[archivo.bsk]` con manifest fallback (`165-181`) pero help muestra requerido; `fmt` acepta `.nexo` (`1908-1924`) pero help muestra `.bsk`. | Bajo/Medio. | Alinear ayuda y validaciones; documentar política de extensiones. |
| Docs stale | `docs/PROJECT_SYSTEM.md` marca build ausente/test parcial/cargo test delegado y plantilla ausente; `docs/TEMPLATE_SYSTEM.md` dice plantilla futura; realidad CLI ya tiene build/test bsk y `--plantilla` en parser. | Medio: documentación de usuario/arquitectura engañosa. | Actualizar docs o marcarlas históricas con fecha/estado claro. |

### C. Entorno de pruebas / disco — bloqueo ambiental confirmado

| Hallazgo | Evidencia | Causa probable | Riesgo | Solución segura |
|---|---|---|---|---|
| Disco casi lleno | `df -h /` => 102G usados, 1.2G libres, 99%. Inodos 16%. | Acumulación de `target` (23G) y temporales e2e en `/tmp` (2.5G+693M+muchos `bn-*`/`mbn-*`). | Alto: invalida compilaciones/tests/packaging; produce falsos negativos. | En Etapa 2, recuperar espacio solo con artefactos regenerables y evidencia previa; no borrar cambios de usuario ni `dist/` ni fuentes. |
| Fallos ambientales observados | `cargo package --locked` en `/tmp/bsk08-prototipo` falló antes: “No space left on device”; `cargo test --workspace` post-bump falló con linker `signal 7 / Bus error` mientras disco 99% lleno. | Falta de espacio/tmp para artefactos de build/link. | Alto para certificación 0.8.0. | Limpiar regenerables, reejecutar validaciones en copia limpia; capturar logs. |
| Directorios regenerables candidatos | `prototipo/target/` (23G), `/tmp/bsk-e2e-f-target-shared` (2.5G), `/tmp/bsk-e2e-f-target-6UPpg1` (693M), `/tmp/bn-*` `/tmp/mbn-*` (muestras 4.5M), posible `~/.cargo/registry/cache` (parcial). | Artefactos de compilación/test. | Medio si se borra algo equivocado. | Borrar solo rutas identificadas como regenerables; no tocar HOME fuera de caches cargo/rustup sin confirmar; preservar repo y worktree. |

### D. Self-update — implementación parcial confirmada

| Hallazgo | Evidencia | Riesgo | Solución |
|---|---|---|---|
| Controles implementados | `cli.rs:1103-1314`: `BSK_UPDATE_MANIFEST` requerido; allowlist `file://`, localhost http, https; campos `version,url,sha256`; semver anti-downgrade si parseable; exige clave confiable env/file; Ed25519 `verify_strict` sobre `version\nurl\nsha`; SHA-256 por `paquetes::sha256_hex`; apply opcional con `BSK_SELF_UPDATE_DEST`; escribe `.update.tmp`, chmod 0755 unix, backup `.bak`, rename final, rollback best-effort si rename final falla. | Positivo. | Mantener y endurecer. |
| Gaps de crash-safety/recovery | Sin fsync/dirsync, sin lock, sin journal/estado, sin recovery post-reinicio, sin health check post-aplicar. Rollback solo en fallo de rename final y error de rollback ignorado (`1306-1308`). Backup nombre fijo. | Alto: corrupción/pérdida de ejecutable ante interrupción/race. | Implementar protocolo de reemplazo más seguro por plataforma; lock de archivo; estado transaccional; recuperación al arrancar/self-update; backups versionados/rotación; tests de interrupción simulada. |
| Gaps de validación de artefacto | No valida formato/arch/plataforma, no límite tamaño, descarga completa en memoria (`1253-1258`), sin verificación de ejecutable sano. Firma cubre manifiesto, no binario más allá de hash. | Medio/Alto. | Añadir límites, streaming a disco, verificación de tipo/ejecutabilidad/plataforma, metadatos de target, checks post-apply. |
| Cobertura de tests insuficiente | Solo `tests/cli.rs:1662-1670` `fase15_self_update_honesto` cubre “sin canal configurado”. | Alto. | Añadir suite E2E con manifest local/file://, firma inválida, hash inválido, downgrade, non-semver, apply/backup/rollback, interrupción simulada, permisos, destino inexistente. |

### E. Registry y package manager — madurez mixta confirmada

| Capacidad | Clasificación | Evidencia | Riesgo/limitación |
|---|---|---|---|
| PM local (manifest/lock/resolve/transitive/cycle/conflict/ranges/cache/integrity) | **Local working** | `paquetes.rs` + `tests/paquetes.rs`, `tests/bpk.rs`; CLI install/add/update/remove. | Dualidad manifiesto afecta contrato. |
| BPK/signature/trust/nonce | **Local/isolated working** | `cliente_remoto.rs`, `paquetes.rs:1737-2133`, `tests/bpk.rs`, `tests/paquetes.rs`, `tests/remoto_e2e.rs`. | Superficie adversarial no exhaustiva. |
| Registry HTTP/DB/auth/publish/download/search | **Isolated-env working** | `servidor/*`, migrations, `tests/registry_integration.rs` y `tests/registry_cli_e2e.rs` `#[ignore]` con PG aislado. | Requiere infraestructura externa; no default CI. |
| Registry remoto desplegado/productivo | **Missing (no evidenciado)** | No IaC/deploy/product endpoint en repo inspeccionado. | No puede anunciarse como productivo. |
| Publish remoto por CLI | **Prototype/real flow** | `cli.rs:2784-2854` POST `/api/v1/publish`; servidor re-firma con `registry.key` (`rutas.rs:569-607`). | Modelo de confianza server-signed; requiere bootstrap trust. |
| `instalar-remoto` | **Partial** | `cli.rs:2998-3058` verifica y extrae; no integra lock/grafo. | No equivale a install de proyecto reproducible. |

### F. MSRV y compatibilidad API — brechas confirmadas

| Hallazgo | Evidencia | Riesgo | Solución |
|---|---|---|---|
| `rust-version` ausente | `prototipo/Cargo.toml:1-14` sin `rust-version`; `cargo metadata` reporta `rust_version: null`. | Medio/Alto: builds impredecibles. | Declarar MSRV solo tras certificar; documentar mientras tanto. |
| MSRV real por deps >= 1.94.0 | `cargo metadata` (subagente): sqlx 0.9.x family declara `rust_version=1.94.0`, máximo observado. Edition 2024 implica piso 1.85 pero deps elevan piso real. | Alto: README “edition 2024 compatible” es insuficiente. | Evaluar bajar deps/feature-gatear server stack o declarar MSRV 1.94+ y CI MSRV. |
| `cargo-semver-checks` no disponible | `cargo semver-checks --version` => no such command. | Medio: no evidencia automática API 0.7.0->0.8.0. | Instalar si autorizado/posible, o ejecutar en entorno con herramienta; mientras, revisión manual de API pública y documentar limitación. |
| Superficie API amplia 0.x | Muchos `pub mod` en `src/lib.rs`; 0.x permite evolución pero requiere disciplina. | Medio. | Documentar política 0.x; revisar exports innecesarios sin romper consumidores conocidos. |

### G. Preparación crates.io 0.8.0 — parcialmente preparada, no lista

| Hallazgo | Evidencia | Riesgo | Solución |
|---|---|---|---|
| Bump/metadata/README/junk fix aplicados | `Cargo.toml` 0.8.0, metadata, README 0.8.0, `_tmp_dbg_sols.rs` eliminado, rustdoc fixes. | Positivo. | Mantener. |
| Package/publish dry-run con `--allow-dirty` PASS | `cargo package --locked --allow-dirty` PASS (134 files, 472.7KiB compressed); `cargo publish --dry-run --locked --allow-dirty` PASS (dry-run). | Medio: no reproducible limpio. | Obtener validación en copia limpia/árbol autorizado sin `--allow-dirty`. |
| Tests post-bump no concluyentes | `cargo test --workspace --locked --no-fail-fast` falló por disco lleno/linker bus error. Evidencia previa pre-bump: 1515/0/3. | Alto: no se puede certificar 0.8.0. | Recuperar espacio y reejecutar. |
| Contenido paquete amplio | Incluye tests, Dockerfile/compose, migrations, README-registry, registry tests `#[ignore]`. `exclude` solo `.agents/**`. | Medio: superficie grande, pero no secreto obvio hallado. | Revisar si incluir/excluir archivos de dev/registry; al menos documentar. |
| Secret scan solo por nombres | No `.env`/pem/key/secret filenames hallados; no auditoría de contenido completa. | Bajo/Medio. | Ejecutar escaneo de contenido y revisión manual antes de publicación. |

### H. Coherencia arquitectónica — brechas confirmadas

| Hallazgo | Evidencia | Riesgo | Solución |
|---|---|---|---|
| Independencia Rust/Cargo para usuario final probada parcialmente | `scripts/test-install-clean-linux.sh` instala binarios, PATH sin cargo/rustc, ejecuta version/doctor/init/run/check/fmt y caso negativo. | Medio: prueba de diseño, no formal total. | Mantener smoke; documentar alcance exacto. |
| `build` invoca `rustc` | `cli.rs:164-293` genera Rust e invoca `rustc`. | Medio si se comunica mal. | Documentar claramente: build nativo = flujo dev/toolchain; no requisito para ejecutar programas `.bsk` instalados. |
| Registry remoto/productivo no evidenciado | Solo aislado. | Alto comunicacional. | No anunciar productivo; etiquetar como experimental/aislado hasta evidencia. |

## 4. Hallazgos descartados

| Ítem | Motivo |
|---|---|
| Fase 15 reabierta o desalineada | Fase 15 está APROBADA/CLOSED; no se modificó `DEVELOPMENT_STATE.md`/`ROADMAP_MASTER.md`. Hallazgos de 0.8.0 son preparación/publicación, no reapertura de fase. |
| `cargo publish --dry-run` PASS como evidencia suficiente de publicación | Explícitamente insuficiente por gobernanza y por validaciones faltantes/ambientales. |
| Secreto obvio en paquete por nombre de archivo | Escaneo por patrón de nombre no halló `.env`/pem/key/secret obvios; no se descarta riesgo sin auditoría de contenido. |
| `instalar-remoto`/registry remoto como productivo | Código existe, pero evidencia solo local/aislada; no se clasifica productivo. |

## 5. Hallazgos no verificables y motivo

| Ítem | Motivo | Qué se necesitaría |
|---|---|---|
| MSRV exacta certificada | No hay `rust-version`, deps elevan piso, no se probó matriz de toolchains. | CI/toolchains 1.85..1.94+ o decisión de MSRV y ejecución. |
| Compatibilidad semver API 0.7.0->0.8.0 | `cargo-semver-checks` no instalado. | Instalar herramienta y ejecutar contra baseline crates.io 0.7.0. |
| Tests workspace post-bump PASS | Disco 99% provocó fallo ambiental (bus error / no space). | Recuperar espacio y reejecutar. |
| Certificación Windows/macOS/ARM64 | No hay runners/dispositivos certificados aquí. | Ejecución en plataformas objetivo o CI certificadora con smoke real. |
| Registry remoto desplegado/productivo | No infraestructura/credenciales/deploy autorizado. | Despliegue autorizado y E2E contra entorno controlado productivo. |
| Auditoría completa de secretos por contenido | Solo escaneo por nombre. | Escaneo de contenido/historial y revisión manual. |

## 6. Evidencia por archivo, función, línea y prueba

| Área | Archivo/líneas | Prueba/evidencia |
|---|---|---|
| Manifiesto proyecto | `prototipo/src/proyecto.rs:14-20,39-121,137-164,167-197,200-285` | Inspección subagente manifiesto. |
| Manifiesto deps/lock | `prototipo/src/paquetes.rs:23-25,27-60,95-181,185-246,629-648,993-1271,1275-1289,1583-1627,1742-2269` | Inspección + `tests/paquetes.rs`, `tests/bpk.rs`. |
| CLI dispatch/help/publish/self-update | `prototipo/src/cli.rs:95-108,151-656,1103-1314,1678-1718,2635-2857,2998-3058` | Inspección + `tests/cli.rs`; self-update solo 1662-1670. |
| Registry server | `prototipo/src/servidor/*`, `migrations/0001_registry.sql,0002_clave.sql` | `tests/registry_integration.rs` (#[ignore]), `tests/registry_cli_e2e.rs` (#[ignore]). |
| Dist/instalador | `scripts/install.sh`, `scripts/package-linux-x64.sh`, `scripts/test-install-clean-linux.sh`, `.github/workflows/ci.yml` | Fase 15 smoke PASS Linux x64; CI multiplataforma build. |
| Crate metadata | `prototipo/Cargo.toml:1-52` | `cargo metadata` rust_version null; deps max 1.94.0. |
| Validaciones nuevas 0.8.0 | — | fmt/check/clippy/doc/package/publish-dry-run PASS; tests workspace no concluyentes por disco. |

## 7. Causa raíz

1. **Contrato de manifiesto no unificado:** dos subsistemas evolucionaron con modelos y validadores distintos sobre el mismo archivo.
2. **Documentación no tratada como contrato ejecutable:** help/README/docs no se sincronizaron con el parser real.
3. **Entorno de validación no higienizado:** acumulación de `target`/temporales llevó el FS al 99%, invalidando ejecuciones costosas.
4. **Self-update implementado como MVP criptográfico, no como actualizador transaccional robusto:** controles básicos presentes, ausencia de crash-safety y E2E de fallo.
5. **Registry maduro en aislado, no en producto:** código/Pruebas existen, pero no hay evidencia de operación productiva ni hardening completo.
6. **MSRV/semver no gobernados como gates de release:** sin `rust-version`, sin semver-checks, superficie API amplia.

## 8. Riesgo e impacto

| Riesgo | Impacto | Severidad |
|---|---|---|
| Contrato manifiesto ambiguo | Fricción usuario/CI, bugs por comando/CWD, bloqueo adopción PM | Alta |
| Help/docs engañosos | Pérdida de confianza, uso incorrecto de publish/registry/self-update | Alta |
| Validación ambiental inestable | No se puede certificar 0.8.0 ni regresiones | Alta |
| Self-update no crash-safe | Posible pérdida/corrupción del CLI instalado | Alta |
| Registry productivo sobre-interpretado | Riesgo de seguridad/operación si se anuncia como listo | Alta |
| MSRV no declarada / deps altas | Instalación desde source fallida o impredecible | Media/Alta |
| Semver API no verificado | Ruptura inadvertida para consumidores 0.x | Media |

## 9. Solución técnica propuesta

### P1 — Contrato canónico de manifiesto
- Crear un modelo canónico compartido (módulo común o conversión explícita) para `basilisco.toml` que cubra: `[paquete]/plano`, `entrada`, `[dependencias]`, metadata remota.
- Definir reglas de validación por capa: carga tolerante, validación estricta contextual (run/build vs publish vs deps).
- Hacer `resolver_desde_bloqueo` y resolución de imports conscientes de raíz de proyecto, no solo CWD.
- Mantener compatibilidad con manifiestos existentes; agregar tests de migración/compatibilidad.

### P1 — CLI/docs coherencia
- Actualizar `ayuda()`/usage/errores para reflejar comandos reales, flags y aliases. Documentar `publish --registry`, `instalar-remoto`, `paquetes`, `--plantilla`, `--punto-funcion`, `--motor`.
- Alinear READMEs y docs stale (`PROJECT_SYSTEM.md`, `TEMPLATE_SYSTEM.md`) o marcarlas como históricas.
- Añadir tests de contrato CLI (help snapshot / presencia de comandos/flags).

### P1 — Recuperación segura de entorno
- Eliminar solo regenerables confirmados: `prototipo/target` (si se acepta reconstrucción), `/tmp/bsk-e2e-f-target-shared`, `/tmp/bsk-e2e-f-target-6UPpg1`, `/tmp/bn-*`, `/tmp/mbn-*` antiguos. Preservar `dist/`, fuentes, cambios worktree.
- Reejecutar validaciones en copia limpia temporal o tras liberar espacio; registrar evidencia.

### P1 — Self-update E2E/hardening
- Añadir tests con `file://` manifest/artifact: firma válida, firma inválida, hash inválido, downgrade, misma versión, no-semver, apply con backup, fallo de rename, destino read-only, permisos.
- Implementar mejoras mínimas seguras: límite tamaño descarga, escritura atómica mejorada donde sea viable, lock, validación básica ejecutable/plataforma, mejor manejo de errores/rollback.
- No reclamar recuperación perfecta ante corte de energía sin prueba; documentar límites.

### P2 — Registry/PM verificación
- Completar E2E aislado: login/logout/whoami/search/info/publish/download/install, errores de auth, token revocado, duplicado, malformed, red caída.
- Mantener clasificación honesta: aislado != productivo. No desplegar.

### P2 — MSRV/API/paquete
- Decidir MSRV: declarar `rust-version` acorde a deps reales o reducir piso (posible feature-gating de server/registry stack). Documentar en README/Cargo.
- Ejecutar/instalar `cargo-semver-checks` si posible; si no, revisión manual y registrar limitación.
- Revisar `include/exclude` del paquete; confirmar inclusión de tests Docker-ignored es intencional.

## 10. Dependencias y orden de resolución

1. **Recuperar espacio en disco** (bloquea validación confiable).
2. **Contrato manifiesto canónico** (afecta CLI/PM/tests/docs).
3. **Coherencia CLI/docs** (depende de contrato real).
4. **Self-update hardening + E2E** (independiente, pero requiere entorno estable).
5. **Registry/PM E2E aislado** (requiere Docker/PG disponible; ya usado antes).
6. **MSRV/semver/paquete limpio** (tras estabilizar tests).
7. **Validación final y dictámenes**.

## 11. Pruebas necesarias

| Área | Pruebas |
|---|---|
| Manifiesto | Unit/integration: parse plano, `[paquete]`, `[dependencias]`, `entrada`, compat legacy, rechazo inválidos, CWD vs project root. |
| CLI/docs contrato | Tests de help/usage/flags; publish local/remoto; aliases; extensión .nexo/.bsk/.nx. |
| PM/lock | resolve/install/add/update/remove, transitive/cycle/conflict/range/offline cache, lock v1 compat, lock-aware import desde raíz proyecto. |
| Registry aislado | publish/download/search/info/auth/revoke/duplicado/yank/nonce/firma/hash/DB down/malformed. `--ignored` con PG aislado. |
| Self-update | file:// manifest/artifact, firma/hash/downgrade/same-version/non-semver, apply backup, rename fail rollback, interruption simulation best-effort, permisos, size limit. |
| Release | fmt, check, clippy -D warnings, test workspace, doc, package --list/locked, publish --dry-run --locked en copia limpia; semver-checks; MSRV check. |

## 12. Criterios de aceptación

- Contrato `basilisco.toml` único documentado y probado, con compatibilidad legacy razonable.
- Help/README/docs consistentes con comportamiento real; sin afirmaciones de registry productivo no evidenciado.
- Validaciones completas ejecutadas en entorno con espacio suficiente, con evidencia reproducible.
- Self-update con E2E de fallos principales y límites documentados honestamente.
- Registry/PM: flujos aislados clave verdes o bloqueos externos explícitos.
- MSRV declarada y probada o, si no, bloqueo explícito y `NOT READY FOR PUBLICATION`.
- `cargo package/publish --dry-run --locked` PASS en copia limpia sin `--allow-dirty`.

## 13. Limitaciones que no pueden resolverse en el entorno disponible

- Certificación multiplataforma real (Windows/macOS/ARM64) sin runners/dispositivos.
- Declarar registry remoto productivo sin despliegue autorizado.
- Cierre de MSRV si no se instalan toolchains/CI adecuados.
- `cargo-semver-checks` si la herramienta no puede instalarse/ejecutarse en este entorno.
- Prueba de corte de energía real para self-update; solo simulaciones best-effort.

## 14. Preparación para Etapa 2 (histórico)

La Etapa 2 fue autorizada tras este informe. Se ejecutó con las restricciones de gobernanza.

## 15. Ejecución Etapa 2 (en curso / evidencia parcial)

### 15.1 Recuperación segura del entorno (completada)
- Inspección: `df -h` 99% (1.2G libre), inodos 16%; `du -sh` identificó `prototipo/target` 23G, `/tmp/bsk-e2e-f-target-shared` 2.5G, `/tmp/bsk-e2e-f-target-6UPpg1` 693M, 120 dirs `/tmp/bn-*`/`mbn-*` ~497M. `ps` sin cargo/rustc/node/bun activos; `fuser` sin usuarios en targets.
- Acción regenerable justificada: eliminado `prototipo/target`, `/tmp/bsk-e2e-f-target-shared`, `/tmp/bsk-e2e-f-target-6UPpg1`, `/tmp/bn-*`, `/tmp/mbn-*`. Preservados fuentes, worktree, reportes, `dist/`, cambios preexistentes.
- Resultado: `/dev/sda3` de 99% (1.2G libre) a 74% (28G libre).

### 15.2 Contrato de manifiesto (implementado, validación parcial)
- `paquetes::Manifiesto` extendido con `entrada: Option<String>`.
- `paquetes::parsear_manifiesto` ahora acepta formato plano (`nombre/version/entrada`) y `entrada` en `[paquete]`; mantiene rechazo de tablas desconocidas y claves desconocidas fuera de `[paquete]`/top-level conocido; ignora claves desconocidas en `[paquete]` por compatibilidad.
- `proyecto::parsear_manifiesto` delega al parser canónico de `paquetes`, aplica validación de proyecto: semver X.Y.Z estricto, `entrada` sin absoluta/`..`, default `src/main.bsk`.
- `proyecto::validar_nombre_proyecto` armonizado a contrato canónico (alnum inicial, max 64).
- Lock resolution CWD: añadido `paquetes::resolver_desde_bloqueo_en(nombre, base)`; evaluador y semántico usan base de cargador/proyecto cuando disponible.
- Pruebas añadidas: `tests/manifiesto_unificado.rs` (4 tests) PASS: plano aceptado por paquetes/proyecto, manifiesto con deps+entrada, `resolver_desde_bloqueo_en`, `bsk install` sobre manifiesto plano init.

### 15.3 CLI y documentación (implementado)
- `ayuda()` actualizada: corrige `publish` (incluye `--registry`), añade `instalar-remoto`, `paquetes`, `demo`, flags/args faltantes, alias completos, `--motor/--engine`.
- Dispatch `publish` ya no rechaza por aridad; `publicar_paquete` valida opciones.
- Docs actualizadas: `docs/PROJECT_SYSTEM.md`, `docs/TEMPLATE_SYSTEM.md` alineadas con estado real (build/test/plantillas/parser unificado).
- README 0.8.0: rust-version 1.94, self-update best-effort/no rollback garantizado ante interrupción externa.

### 15.4 Self-update (hardening implementado, E2E parcial)
- Hardening: límite 256MB descarga, lock `.update.lock`, fsync tmp, chmod 755 unix, backup `.bak`, rollback best-effort en fallo rename final, mensaje explícito de no garantía ante interrupción externa, sync dir unix.
- Pruebas añadidas: `tests/self_update_e2e.rs` (5 tests) PASS: válido verifica/aplica, firma inválida rechazada, sha256 inválido rechazada, downgrade rechazado, verify-only sin destino no aplica.
- Pendiente/no demostrado: recuperación garantizada ante corte de energía, concurrencia extrema, validación formato/plataforma del artefacto.

### 15.5 Registry/PM (parcial)
- Inconsistencia de CWD/lock mitigada por `resolver_desde_bloqueo_en`.
- `instalar-remoto` sigue sin integración lock/grafo de proyecto (limitación documentada; cambio mayor no aplicado por riesgo).
- Registry remoto productivo: no evidenciado/no desplegado.

### 15.6 MSRV/API (parcial)
- `prototipo/Cargo.toml`: añadido `rust-version = "1.94"` (evidencia: sqlx 0.9.x declara 1.94.0; toolchain local 1.99.1).
- `cargo-semver-checks` no disponible en entorno; compatibilidad API 0.7.0->0.8.0 no verificada automáticamente.

### 15.7 Validación (final Etapa 2)
- `cargo fmt --check`: PASS.
- `cargo check --workspace --locked`: PASS.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: PASS.
- `cargo test --workspace --locked --no-fail-fast`: corrida completa PASS tras alinear 3 tests al contrato canónico (`cli_ayuda_y_errores_contrato_basico`, `ayuda_muestra_run`, `proyectos::proyecto_nombre_invalido`); reruns: `cli` 54/54 PASS, `proyectos` 14/14 PASS. Resto de targets del workspace PASS en corrida completa.
- `cargo doc --no-deps`: PASS (sin warnings).
- `cargo package --locked` (copia limpia `/tmp/bsk08-clean/prototipo`, sin `--allow-dirty`): PASS. Artefacto `basilisco-0.8.0.crate`.
- `cargo publish --dry-run --locked` (misma copia limpia, sin `--allow-dirty`): PASS. `Packaged 135 files, 2.8MiB (475.9KiB compressed)`, verificación compilada, `warning: aborting upload due to dry run`.
- `cargo-semver-checks` vs 0.7.0: BLOQUEADO (herramienta no instalada en entorno).
- Tests nuevos: `tests/manifiesto_unificado.rs` 4/4 PASS; `tests/self_update_e2e.rs` 5/5 PASS.

### 15.8 Gobernanza
- Sin commits, push, merge, tags, releases, publicaciones. Sin operaciones Git destructivas. `DEVELOPMENT_STATE.md` y `ROADMAP_MASTER.md` no modificados. No se inició Fase 16.
