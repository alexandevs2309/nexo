# BASILISCO 0.8.0 — Readiness de publicación en crates.io

> **Fecha:** 2026-11-28  
> **Alcance:** preparación técnica/auditoría Etapa 2. **No se publicó en crates.io. No se hizo commit/push/tag/release.**

## 1. Dictamen ejecutivo

**NOT READY FOR PUBLICATION**

La preparación 0.8.0 está técnicamente avanzada y las validaciones requeridas en copia limpia pasan, pero quedan brechas de certificación/gobernanza: semver-checks no ejecutado, MSRV declarada por evidencia de dependencias pero no certificada por matriz, registry remoto productivo no evidenciado, multiplataforma no certificada más allá de Linux x86_64, y self-update sin garantía ante interrupción externa. Requiere autorización humana y cierre explícito de limitaciones antes de publicar.

## 2. Versión pública de partida / propuesta

- Publicada: `basilisco 0.7.0` (crates.io, 2026-11-05).
- Propuesta: **0.8.0**. Justificación: cambios funcionales/contractuales sustanciales (CLI, PM, registry, self-update, manifiesto canónico, toolchain); 0.7.1 insuficiente, 1.0.0 prematuro.

## 3. Cambios realizados (Etapa 2)

| Cambio | Archivo(s) | Motivo |
|---|---|---|
| Bump 0.8.0 + MSRV/metadata | `prototipo/Cargo.toml` | versión, `rust-version = "1.94"`, description/docs/keywords/categories |
| README crate | `prototipo/README.md` | CLI real, registry/self-update, MSRV, limitaciones, plataformas |
| Eliminar junk | `prototipo/tests/_tmp_dbg_sols.rs` | archivo vacío accidental |
| Manifiesto canónico | `prototipo/src/paquetes.rs`, `prototipo/src/proyecto.rs`, `prototipo/src/evaluador.rs`, `prototipo/src/semantico.rs` | unificación parser, `entrada` canónica, `resolver_desde_bloqueo_en`, validación armonizada |
| CLI/help/docs | `prototipo/src/cli.rs`, `docs/PROJECT_SYSTEM.md`, `docs/TEMPLATE_SYSTEM.md` | coherencia comandos/aliases/flags/publish remoto/self-update |
| Self-update hardening | `prototipo/src/cli.rs` | límite 256MB, lock, fsync, backup/rollback best-effort, mensaje honesto |
| Tests nuevos | `prototipo/tests/manifiesto_unificado.rs`, `prototipo/tests/self_update_e2e.rs` | contrato manifiesto + self-update E2E |
| Tests ajustados a contrato canónico | `prototipo/tests/cli.rs`, `prototipo/tests/proyectos.rs` | help actualizado; nombre proyecto permite alnum inicial (canónico) |

## 4. Validaciones

| Validación | Resultado | Evidencia |
|---|---|---|
| `cargo fmt --check` | PASS | post `cargo fmt` |
| `cargo check --workspace --locked` | PASS | prototipo |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS | prototipo |
| `cargo test --workspace --locked --no-fail-fast` | PASS (con corrección de 3 tests de contrato) | corrida completa + reruns: `cli` 54/54, `proyectos` 14/14; demás targets PASS |
| Tests nuevos | PASS | manifiesto_unificado 4/4, self_update_e2e 5/5 |
| `cargo doc --no-deps` | PASS | sin warnings |
| `cargo package --locked` (copia limpia, sin `--allow-dirty`) | PASS | `/tmp/bsk08-clean/prototipo`, `basilisco-0.8.0.crate` |
| `cargo publish --dry-run --locked` (copia limpia, sin `--allow-dirty`) | PASS (dry-run) | 135 files, 475.9KiB compressed; upload abortado por dry run |
| `cargo-semver-checks` vs 0.7.0 | EJECUTADO — INCONCLUSO | `cargo-semver-checks v0.51.0`: `0 checks: 0 pass, 260 skip`, `Summary no semver update required`, `Finished [758.628s]`. Evidencia débil: crate bin-focused/sin lints aplicables efectivas; no certifica compatibilidad API. Ver `BASILISCO_0_8_0_READINESS_STATUS_2026-12-01.md`. |

## 5. Contenido del paquete / riesgos

- Paquete amplio (tests, docker/compose registry, migrations, README-registry). `registry_cli_e2e.rs` y `registry_integration.rs` `#[ignore]` incluidos: aceptable pero revisar política.
- Sin `--allow-dirty` para validación final: usar copia limpia. Worktree sucio impide `cargo package --locked` limpio en repo original.
- MSRV declarada 1.94 por evidencia de dependencias; no certificada por matriz de toolchains antiguas.
- API 0.x amplia; `cargo-semver-checks 0.51.0` ejecutado pero inconcluso (ver fila anterior).

## 6. Limitaciones

- Registry remoto productivo no evidenciado (solo local/aislado).
- Multiplataforma no certificada más allá de Linux x86_64.
- Self-update: no garantiza recuperación ante corte de energía/interrupción externa.
- `instalar-remoto` no integra lock/grafo de proyecto.

## 7. Comandos para publicación (solo tras autorización humana)

```bash
cd prototipo
cargo fmt --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast
cargo doc --no-deps
cargo package --locked
cargo publish --dry-run --locked
# solo con autorización humana explícita:
cargo publish --locked
```

## 8. Dictamen final

**NOT READY FOR PUBLICATION** — pendientes: revisar/aceptar resultado semver-checks inconcluso (0 pass/260 skip, crate bin-focused), certificar MSRV/multiplataforma o limitar claims, cerrar higiene de worktree/copia limpia, y obtener autorización humana explícita. No ejecutar publicación.