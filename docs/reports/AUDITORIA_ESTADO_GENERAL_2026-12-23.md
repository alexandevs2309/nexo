# Auditoría de estado general — BASILISCO (2026-12-23)

**Tipo:** auditoría general dirigida (no línea-por-línea exhaustiva completa)  
**Base:** `main` limpio al inspeccionar, `prototipo/Cargo.toml` v0.8.1, commit `08319b9`  
**Alcance:** docs de gobierno/plan/spec + inspección de `prototipo/src` y `prototipo/tests` + comandos de validación puntuales.  
**No realizado:** modificación de `DEVELOPMENT_STATE.md`, acciones Git, cierre/aprobación de fases.

## 1. Evidencia ejecutada

| Comando / revisión | Resultado |
|---|---|
| `cargo fmt --check` (`prototipo/`) | Detectó 1 desajuste en cambio temporal mío (`semantico.rs`); revertí el cambio temporal. Revalidar fmt completo. |
| `cargo clippy --all-targets --all-features -- -D warnings` (`prototipo/`) | **OK** (sin warnings). |
| `cargo test --workspace --no-fail-fast` (`prototipo/`) | Ejecución completa en background; terminó con 2 targets fallidos (`cli`, `modulos_e2e`) **por un cambio temporal mío ya revertido**. Tras revertir: `cli::aceptacion_v04_diagnostica_errores_con_archivo_y_ubicacion` PASS; `modulos_e2e::e2e_error_ejecucion_modulo` PASS. No se reejecutó la suite completa tras el revert (conteo global no capturado por truncado de tail). |
| `cargo run -q -- ayuda` | OK (CLI muestra build/check/fmt/test/doc/registry/lsp/dap/repl/depurar/doctor/self-update). |
| Auditoría `analizar` vs `run` (casos ad-hoc en `/tmp/opencode/bs_audit/case.bsk`) | Divergencias confirmadas (ver sección 4). |
| Inspección estática | `prototipo/src` ~55.7k LOC; 67 tests `.rs` en `prototipo/tests`; binarios `basilisco`, `bsk`, `basilisco-registry`, `basilisco-playground`. Búsqueda de `TODO/FIXME/todo!/unimplemented!` en `src/*.rs`: 0 coincidencias. |

## 2. Estado por subsistema (evidencia)

| Subsistema | Estado | Evidencia | Observación |
|---|---|---|---|
| Lexer/Parser | Implementado | `lexer.rs`, `parser.rs`; tests `conformidad_*`, `sintaxis_modulos`, `genericos_frontend_g2` | Recuperación de errores limitada. |
| Evaluador (Tree-Walk) | Implementado | `evaluador.rs`; tests integración/conformidad/diferencial | Módulo grande; rendimiento/modelo memoria no formal. |
| Semántico/tipos | Parcial | `semantico.rs`; `semantico*`, `inferencia_tipos*`, `genericos_semantica*` | Divergencias `analizar` vs `run`; inferencia/spans/uso-antes-de-init incompletos. |
| HIR/MIR/Opt/VM | Implementado con límites | `hir.rs`, `mir.rs`, `optimizador.rs`, `vm.rs`, `runtime.rs`; tests `hir/mir/vm/optimizador/diferencial_vm` | Verificadores conservadores (CFG + checks parciales). |
| Backend nativo | Parcial/experimental | `backend_nativo.rs`, `runtime.rs`; tests `backend_nativo`, `diferencial_multibackend` | Subconjunto; límites nominales/stdlib/try-invoke/rangos. |
| Backend WASM | Parcial/experimental | `backend_wasm.rs`; tests `backend_wasm`, `diferencial_multibackend` | Transpila a Rust para `wasm32`; no emite WAT/Wasm directo. |
| FFI (C ABI) | Parcial/experimental | `ffi.rs`, `evaluador.rs`; tests `ffi.rs` | Escalares/texto; sin callbacks/structs/variádicos; sin sandbox/validación fuerte de firma. |
| Concurrencia | Parcial (Fase 10) | `evaluador.rs`, `vm.rs`; spec `concurrencia-fase-10.md`; `concurrencia_fase10.rs` | Sin cancelación/timeout en contrato; spec “READY FOR HUMAN REVIEW”. |
| Módulos/paquetes/registro | Implementado con límites | `cargador.rs`, `paquetes.rs`, `cliente_remoto.rs`, `servidor/`; tests `modulos_e2e`, `paquetes`, `remoto_e2e`, `server_auth`, `registry_integration` (`#[ignore]`) | `registry_integration` requiere PostgreSQL aislado. |
| CLI/REPL/formatter | Implementado | `cli.rs`, `formateador.rs`; tests `cli.rs`, `formateador.rs` | Linter ausente. |
| LSP/DAP/VSCode | Implementado mínimo | `lsp.rs`, `dap.rs`, `editors/vscode-basilisco/`; tests `lsp.rs`, `dap.rs` | Cobertura no total. |
| Stdlib | Parcial | builtins + `http.rs`, `fechas.rs`; `conformidad_*`, `stdlib_fase09.rs`, `http_server_ws3.rs` | API no modularizada/estable completa; paridad nativo/WASM limitada. |

## 3. Hallazgo de proceso/técnico (importante)

- Se intentó corregir divergencia `1/0` y `5%0` en `semantico.rs` (compartido por pipeline). El cambio detectaba el caso en `analizar`, pero **también afectó la ruta de ejecución/compilación** y cambió ubicación/atribución de error, rompiendo 2 tests existentes (`cli` aceptación v0.4 y `modulos_e2e` error en módulo). **Se revirtió** el cambio.
- Conclusión: para cerrar GAP-026 hay que definir contrato (solo `analizar` vs gate compartido) y preservar compatibilidad de diagnóstico/ubicación esperada por pruebas/usuarios.

## 4. Divergencias `analizar` vs `run` confirmadas (evidencia local)

Casos ad-hoc (`/tmp/opencode/bs_audit/case.bsk`, `cargo run -q -- analizar/run`):

| Caso | analizar | run |
|---|---|---|
| `1 / 0` literal | OK (exit 0) | Falla `E1001` división entre cero |
| `5 % 0` literal | OK | Falla `E1001` |
| `longitud(42)` | OK | Falla `E1004` tipo incompatible |
| `xs[10]` / `xs[-1]` (lista literal) | OK | Falla `E1004` índice fuera de rango |
| `sea x = 5; x(1)` (llamar no-función) | OK | Falla en ejecución (diagnóstico mixto VM/TW observado) |
| `para cada x en 5 { ... }` | OK | Falla `E1017` no iterable |

Casos que coinciden: variable no definida/duplicada, asignación a `dato/const`, asignación incompatible, condición no lógica, comparación incompatible, aridad incorrecta, `retornar` fuera de función.

## 5. Documentación/desalineación

- `registro-de-brechas.md` y `matriz-capacidades-basilisco.md` fueron reconciliados en esta sesión (v0.8.1, inspección 2026-12-23/12-10).
- `README.md` menciona “versión del manifiesto 0.8.0” mientras `prototipo/Cargo.toml` declara `0.8.1` (desalineación).
- `DEVELOPMENT_STATE.md` refleja Fase 15 cerrada (2026-11-28) y publicación 0.8.0; el árbol actual está en 0.8.1 sin actualización de estado (no modificar sin autorización).

## 6. Brechas P1 a cerrar primero (recomendado)

1. **GAP-026/003/004:** contrato y corrección de divergencias `analizar` vs `run` (empezar por casos estáticamente determinables, con tests y sin romper pipeline). 
2. **GAP-028/029:** revalidar cobertura real de verificadores HIR/MIR y documentar límites exactos.
3. **GAP-011:** definir modelo de memoria/recursos (decisión de diseño).
4. **GAP-045:** hacer ejecutable/reproducible la integración registry en CI/harness estándar.
5. **GAP-053:** decisión humana sobre cierre/alcance de concurrencia Fase 10 (cancelación/timeout fuera de contrato).

## 7. Criterio para “empezar a cerrar”

- Cerrar por **brecha concreta** con: caso reproducible, test, fix mínimo, validación (`cargo test` objetivo + clippy/fmt), actualización de registro.
- No declarar fase cerrada sin autorización humana.
- Priorizar P1 de corrección semántica/diagnóstico antes de expandir superficie.
