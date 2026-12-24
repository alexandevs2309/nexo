# Matriz de capacidades de BASILISCO

## Nota de sincronización (2026-12-10, reconciliación doc↔código v0.8.1)

- **Base verificada:** `prototipo/Cargo.toml` versión `0.8.1`, rama `main` (limpia al momento de inspección). Reconciliación por inspección de código/pruebas del repositorio; no sustituye ejecución completa de CI.
- **Docs previas desalineadas:** esta matriz (2026-11-01) marcaba IR/VM y Nativo/WASM como ausentes y FFI como retirada; el código actual incluye `hir/mir/vm`, `backend_nativo/wasm`, `lsp/dap`, REPL y FFI. Se actualiza para reflejar estado observado.
- **Gobernanza:** Fase 15 APROBADA/CLOSED por autorización humana (ver `DEVELOPMENT_STATE.md`); no hay fase siguiente autorizada. Este documento es estado técnico de capacidades, no aprobación de fase.

## Resumen de evidencia observada

- Motores/pipeline: `lexer/parser/semantico/hir/mir/vm` + tree-walk (`evaluador.rs`), optimizador, paridad TW↔VM (`tests/diferencial_vm.rs`).
- Tooling: CLI (`cli.rs`, binarios `basilisco/bsk`), REPL (`cli.rs`), formateador con preservación de comentarios (`formateador.rs`), LSP (`lsp.rs`), DAP (`dap.rs`), extensión VSCode (`editors/vscode-basilisco/`).
- Backends: nativo (`backend_nativo.rs`) y WASM (`backend_wasm.rs`, genera Rust para `wasm32`; no emite WAT/Wasm directo).
- FFI: `ffi.rs` + `cargar_ffi/llamar_ffi/descargar_ffi` en evaluador; pruebas `tests/ffi.rs` (ABI C, subconjunto).
- Concurrencia: tareas/canales en evaluador/VM (`concurrencia-fase-10.md`, `tests/concurrencia_fase10.rs`).
- Paquetes/registro: local + cliente remoto/servidor (`paquetes.rs`, `cliente_remoto.rs`, `servidor/`), tests `paquetes.rs`/`remoto_e2e.rs`/`registry_integration.rs` (estos últimos `#[ignore]`, requieren PostgreSQL aislado).

## Matriz

| Funcionalidad | Estado | Evidencia código | Evidencia pruebas | Brecha | Prioridad |
|---|---|---|---|---|---|
| Lexer | IMPLEMENTADO | `prototipo/src/lexer.rs` | `conformidad_*`, suites de parser/CLI | recuperación/diagnósticos parciales en bordes | Media |
| Parser | IMPLEMENTADO | `prototipo/src/parser.rs` | `conformidad_*`, `sintaxis_modulos.rs`, generics/s8 | recuperación de errores limitada | Media |
| Evaluador tree-walk | IMPLEMENTADO | `prototipo/src/evaluador.rs` | `integracion.rs`, `conformidad_*`, `diferencial_vm.rs` | rendimiento / modelo de memoria no formal | Media |
| Variables mut/inmut/const | IMPLEMENTADO | `evaluador.rs`, `semantico.rs` | `variables.rs`, `conformidad_semantica.rs` | - | - |
| Funciones nombradas/anidadas/recursión | IMPLEMENTADO | `parser.rs`, `evaluador.rs`, `hir.rs`, `vm.rs` | `conformidad_funciones*.rs` | - | - |
| Funciones de primera clase/lambdas/closures | IMPLEMENTADO | `valor.rs`, `evaluador.rs`, `vm.rs` | `closures.rs`, `lambdas.rs`, `diferencial_vm.rs` | límites avanzados según subconjunto nominal/nativo | Media |
| Sistema de tipos estático | PARCIAL | `semantico.rs` | `semantico.rs`, `inferencia_tipos.rs`, `genericos_semantica_*` | inferencia limitada, brecha `analizar` vs `run`, uso-antes-de-init no exhaustivo | Alta |
| Módulos | IMPLEMENTADO (con límites) | `cargador.rs`, `semantico.rs`, `hir/mir/vm` | `modulos_e2e.rs`, `semantico_modulos.rs` | visibilidad fina/jerarquía de módulos pendiente | Media |
| Paquetes local + registro remoto | IMPLEMENTADO (E2E CI condicionado) | `paquetes.rs`, `cliente_remoto.rs`, `servidor/`, `cli.rs` | `paquetes.rs`, `remoto_e2e.rs`, `server_auth.rs`, `registry_integration.rs` (`#[ignore]`) | E2E real requiere PostgreSQL aislado; operación productiva/rotación avanzada fuera de alcance cerrado | Media |
| CLI / REPL / formateador | IMPLEMENTADO | `cli.rs`, `formateador.rs` | `cli.rs`, `formateador.rs` | linter ausente; REPL/formateador con límites normales de madurez | Baja |
| LSP / DAP / extensión VSCode | IMPLEMENTADO (mínimo/funcional) | `lsp.rs`, `dap.rs`, `editors/vscode-basilisco/` | `lsp.rs`, `dap.rs`, `editors/vscode-basilisco` (`npm test` según estado del proyecto) | cobertura LSP/DAP no total; extensión no equivale a soporte contractual completo | Media |
| Biblioteca estándar | PARCIAL | builtins en `evaluador.rs`/`vm.rs`, soporte HTTP/fechas/archivos | `conformidad_*`, `stdlib_fase09.rs`, `http_server_ws3.rs` | modularización/API doc y paridad total nativo/WASM incompletas | Media |
| IR (HIR/MIR) + verificadores | IMPLEMENTADO (con límites) | `hir.rs`, `mir.rs`, gates en CLI/pipeline | `hir.rs`, `mir.rs`, `pipeline_3d5_integration.rs` | verificadores conservadores; no prueban todas las propiedades de tipado/use-before-def | Alta |
| VM (MIR) | IMPLEMENTADO | `vm.rs`, `runtime.rs` | `vm.rs`, `diferencial_vm.rs`, `concurrencia_fase10.rs` | límites de diagnóstico/paridad en bordes documentados | Media |
| Backend nativo | PARCIAL (experimental/subconjunto) | `backend_nativo.rs`, `runtime.rs` | `backend_nativo.rs`, `diferencial_multibackend.rs` | soporte incompleto (stdlib/rasgos avanzados/try-invoke/rangos según alcance) | Media |
| Backend WASM | PARCIAL (experimental) | `backend_wasm.rs` | `backend_wasm.rs`, `diferencial_multibackend.rs` | transpila a Rust para `wasm32`; no genera WAT/Wasm directo; subconjunto acotado | Media |
| FFI C ABI | PARCIAL (experimental) | `ffi.rs`, `evaluador.rs` | `ffi.rs` | solo escalares/texto (subconjunto); sin callbacks/structs/variádicos; sandbox/validación de firma pendientes | Media |
| Concurrencia (tareas/canales) | PARCIAL (Fase 10, revisión humana) | `evaluador.rs`, `vm.rs` | `concurrencia_fase10.rs`, `diferencial_vm.rs` | sin cancelación/timeout en contrato; estado READY FOR HUMAN REVIEW en spec | Media |
| Genéricos/Structs/Enums/Traits/Match (nominal) | PARCIAL (avances Fase 07/08) | `parser.rs`, `hir.rs`, `mir.rs`, `semantico.rs`, `evaluador.rs`, `vm.rs` | `genericos_*`, `s8_*`, `registros.rs` | límites de alcance (ver registro de brechas y specs S8/Gx) | Media |
