# BASILISCO — Auditoría forense del ecosistema y toolchain (actualizada Etapa 2)

> **Fecha:** 2026-11-28  
> **Alcance:** inspección read-only + correcciones Etapa 2 autorizadas + validaciones reproducibles disponibles.  
> **Restricciones:** sin commits/push/merge/tags/releases/publicaciones; sin modificar DEVELOPMENT_STATE/ROADMAP_MASTER; sin Git destructivo.

## 1. Dictamen general

**ECOSYSTEM PARTIALLY VERIFIED**

Mejoras reales Etapa 2: contrato manifiesto unificado (proyecto/paquetes), CLI/help/docs alineados, self-update endurecido con E2E básico, MSRV declarada 1.94, fmt/check/clippy/test/doc PASS, package/publish dry-run limpio PASS sin `--allow-dirty`. Siguen pendientes: certificación multiplataforma, registry productivo no evidenciado, semver-checks, E2E de interrupción/corte de energía self-update, e integración lock/grafo para `instalar-remoto`.

## 2. Cambios Etapa 2 relevantes

- **Manifiesto canónico:** `paquetes::parsear_manifiesto` acepta plano + `[paquete].entrada` + `[dependencias]`; `proyecto::parsear_manifiesto` delega y valida proyecto; `resolver_desde_bloqueo_en` base-aware.
- **CLI/docs:** help/aliases/flags corregidos; publish remoto documentado; docs stale actualizados (`PROJECT_SYSTEM.md`, `TEMPLATE_SYSTEM.md`).
- **Self-update:** límite 256MB, lock, fsync, backup/rollback best-effort, mensaje de no garantía ante interrupción externa; 5 E2E PASS.
- **MSRV:** `rust-version = "1.94"` declarada por piso de dependencias (sqlx 0.9.x).

## 3. Matriz de componentes

| Componente | Estado | Evidencia | Limitación |
|---|---|---|---|
| CLI núcleo (run/build/check/fmt/test/init/new/add/install/update/doc/doctor/repl/lsp/dap) | **VERIFIED** | CLI 54/54 PASS; help alineada | — |
| CLI ecosistema remoto | **PARTIAL** | registry_cli_e2e 1/1 PASS aislado previo; flujo HTTP real | sin batería completa de fallos/red |
| Self-update | **PARTIAL** | controles + 5 E2E PASS; hardening best-effort | no corte de energía/interrupción real garantizada |
| Manifiesto/lock/deps local | **VERIFIED** | manifiesto_unificado 4/4, paquetes/proyectos tests PASS | dualidad reducida; vigilar edge cases legacy |
| BPK/integridad/firma/nonce | **VERIFIED** | bpk 7/7, paquetes/remoto_e2e PASS previos | adversarial exhaustivo pendiente |
| Registry aislado | **VERIFIED (aislado)** | registry_integration 2/2, registry_cli_e2e 1/1 PASS previos | infra externa, no CI por defecto |
| Registry productivo | **MISSING (evidencia)** | no despliegue | no anunciar |
| Distribución Linux x86_64 | **VERIFIED** | smoke clean-install Fase 15 PASS | — |
| Multiplataforma | **PARTIAL** | CI build/package; smoke no gating | no certificación |
| MSRV | **PARTIAL** | `rust-version=1.94` declarado | no matriz toolchains; semver-checks ausente |

## 4. Validaciones clave

- `cargo fmt --check` PASS
- `cargo check --workspace --locked` PASS
- `cargo clippy --workspace --all-targets --locked -- -D warnings` PASS
- `cargo test --workspace --locked --no-fail-fast` PASS (tras corregir 3 tests de contrato; reruns cli/proyectos verdes)
- `cargo doc --no-deps` PASS
- Nuevos: manifiesto_unificado 4/4, self_update_e2e 5/5
- `cargo package --locked` PASS (copia limpia, sin `--allow-dirty`)
- `cargo publish --dry-run --locked` PASS (copia limpia, sin `--allow-dirty`, 135 files, 475.9KiB)

## 5. Brechas restantes

1. Certificación Windows/macOS/ARM64.
2. Registry remoto productivo no evidenciado.
3. Self-update recuperación ante interrupción real/corte de energía no garantizada.
4. `cargo-semver-checks` no ejecutado.
5. `instalar-remoto` no integra lock/grafo.
6. Batería adversarial supply chain.
7. MSRV declarada por evidencia de dependencias, no certificada por matriz.

## 6. Dictamen final

**ECOSYSTEM PARTIALLY VERIFIED** — base más sólida y honesta; no listo para declarar verificación total ni publicación 0.8.0 sin cerrar validaciones limpias pendientes.