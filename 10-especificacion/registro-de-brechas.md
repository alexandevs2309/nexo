# Registro de brechas de BASILISCO

**Última actualización:** 2026-12-10 (reconciliación doc↔código)  
**Basado en:** inspección directa del código/pruebas en `main` (v0.8.1, `prototipo/Cargo.toml`); referencia histórica previa: commit `1267bc0` (v0.7.0)  
**Metodología:** inspección de código + revisión de pruebas/documentos. No sustituye CI ni una corrida completa de `cargo test --workspace` en este mismo acto.

> **Nota de reconciliación (2026-12-10):** varias filas estaban desactualizadas frente al código actual (p. ej. LSP/DAP/REPL/extensión, preservación de comentarios, canales de concurrencia, verificador HIR/MIR). Se corrigieron las filas con evidencia directa. Las filas no tocadas conservan su estado previo y deben revalidarse contra v0.8.1 cuando se trabaje cada área.

---

## Leyenda de estado

| Estado | Significado |
|---|---|
| ABIERTA | Brecha sin implementación funcional |
| PARCIAL | Implementación existe pero incompleta o con gaps conocidos |
| CERRADA | Implementación, tests y criterio de cierre satisfechos |
| EXPERIMENTAL | Existe código pero no es apto para producción ni garantizado |

---

## Tabla de brechas

| ID | Área | Estado | Prioridad | Evidencia / Archivo |
|---|---|---|---|---|
| GAP-001 | Alcance exacto del núcleo 0.3 | CERRADA | P0 | ADR-0001; subconjunto definido en `10-especificacion/especificacion-del-nucleo-0.3.md` |
| GAP-002 | Gramática normativa y precedencia | CERRADA | P0 | `10-especificacion/gramatica-de-referencia-0.3.md`; ADR-0004 y tests de precedencia |
| GAP-003 | Tipos y conversiones | PARCIAL | P0 | `semantico.rs:TipoSem`; tipos básicos definidos; sin tipos algebraicos ni generics |
| GAP-004 | Errores y diagnósticos | PARCIAL | P0 | `02-lenguaje/catalogo-de-errores-y-diagnosticos.md`; catálogo existe; falta cobertura completa de spans en todos los errores |
| GAP-005 | Funciones y retorno | CERRADA | P0 | `parser.rs`, `evaluador.rs`, `hir.rs`, `vm.rs`; tests en `conformidad_funciones.rs` y `conformidad_funciones_extra.rs` |
| GAP-006 | Inicialización, mutabilidad y sombreado | CERRADA | P0 | `semantico.rs`; `sea`/`var`/`dato`/`const`; tests en `variables.rs` y `conformidad_semantica.rs` |
| GAP-007 | Representación de cadenas y Unicode | PARCIAL | P1 | `lexer.rs`: escapes básicos y BOM; `unicode-normalization` en dependencias para BPK; sin NFC completo para identificadores del lenguaje |
| GAP-008 | Colecciones y genéricos | PARCIAL | P1 | `arreglo<T,N>` y `lista<T>` implementados; sin genéricos definibles por usuario; sin mapas/conjuntos/iteradores propios |
| GAP-009 | Errores recuperables y propagación | PARCIAL | P1 | `intentar`/`rescatar` implementado en tree-walk y VM; sin `?` ni tipos de error personalizados |
| GAP-010 | Módulos e importaciones | PARCIAL | P1 | `cargador.rs`, `hir.rs` módulos; sin visibilidad fina; sin módulos anidados como jerarquía; inicialización de top-level corregida en `1267bc0` |
| GAP-011 | Modelo de memoria y recursos | ABIERTA | P1 | Sin diseño formal de ownership ni gestión explícita de recursos |
| GAP-012 | Runtime / modelo de ejecución | CERRADA | P1 | VM MIR como motor por defecto desde `156b8e8`; tree-walk como respaldo; `con_limites()` para control |
| GAP-013 | Entrada/salida y permisos | PARCIAL | P1 | E/S básica implementada en stdlib de tree-walk y VM; sin modelo de permisos expuesto al lenguaje |
| GAP-014 | Concurrencia y cancelación | EXPERIMENTAL | P2 | `iniciar_tarea`/`esperar_tarea` en `evaluador.rs:4947` y `vm.rs`; sin canales, sin cancelación, sin mutexes |
| GAP-015 | FFI / ABI e interoperabilidad | EXPERIMENTAL | P2 | `ffi.rs` + `evaluador.rs` (`cargar_ffi`/`llamar_ffi`/`descargar_ffi`); ABI C con `libffi`/`libloading`; tipos escalares y texto; sin callbacks, structs, variádicos. Evidencia: `tests/ffi.rs` (conteo a revalidar en v0.8.1). |
| GAP-016 | Paquetes y dependencias | CERRADA (local) / PARCIAL (E2E CI) | P1 | `paquetes.rs`, `cliente_remoto.rs`: BPK + SHA-256 + Ed25519 + SemVer; `tests/registry_integration.rs` marcado `#[ignore]`, no corre en CI estándar |
| GAP-017 | CLI, formatter, linter, debugger | PARCIAL | P1 | CLI completa; formateador sin comentarios; sin linter; sin debugger |
| GAP-018 | Biblioteca estándar | PARCIAL | P1 | Stdlib vía builtins en `evaluador.rs` y `vm.rs`; sin módulos de stdlib separados ni documentación de API |
| GAP-019 | Compatibilidad / versionado | PARCIAL | P1 | Política SemVer en paquetes; sin política formal de compatibilidad del lenguaje |
| GAP-020 | Seguridad de cadena de suministro | CERRADA (paquetes) / ABIERTA (ejecución) | P1 | Firma Ed25519 en BPK; sin sandbox de proceso, sin seccomp |
| GAP-021 | Rendimiento y benchmarks | ABIERTA | P2 | No existen benchmarks reproducibles |
| GAP-022 | Plataformas objetivo | PARCIAL | P1 | Compilado y probado en Linux; sin matriz de plataformas verificada |
| GAP-023 | Accesibilidad y localización | ABIERTA | P2 | Sin guía de UX; mensajes de error en español (coherente) pero sin catálogo de i18n |
| GAP-024 | Instalación / actualización / desinstalación | ABIERTA | P2 | Solo instalación via `cargo install`; sin instalador propio |
| GAP-025 | Especificación de extensiones | ABIERTA | P2 | Sin política de extensión del lenguaje |
| GAP-026 | Análisis semántico estático | PARCIAL | P1 | `semantico.rs:analizar_programa()` antes del lowering; sin inferencia completa; sin detección de uso-antes-de-inicialización en todos los caminos |
| GAP-027 | IR y máquina virtual | CERRADA | P2 | MIR CFG + VM + verificadores + optimizador + backends experimentales; `tests/mir.rs`, `tests/vm.rs`, `tests/diferencial_vm.rs` |
| GAP-028 | Verificador HIR — tipo de retorno | PARCIAL (revalidar) | P1 | `hir.rs` contiene `verificar_retorno_funcion`/`verificar_items` y emite `HIR040` para retorno vacío/tipo incompatible (inspección 2026-12-10). La vieja evidencia (`let _ = retorno;`) ya no aplica; queda revalidar cobertura completa de caminos/casos. |
| GAP-029 | Verificador MIR — type-checking/CFG | PARCIAL (revalidar) | P1 | `mir.rs` tiene `VerificadorMir::verificar_detallado`, `verificar_funcion_mir`, análisis de alcanzabilidad y chequeos (p. ej. `MIR045` `Return(None)` alcanzable tipado, validación de terminadores/destinos/callees). La descripción “solo CFG estructural” está desactualizada; falta confirmar cobertura de tipos de operandos/use-before-def y límites conservadores. |
| GAP-030 | Lowering HIR — propagación de errores Result | CERRADA | P1 | `lower_expresion` y `lower_sentencia` ya devolvían `Result`; la única ocultación restante (asignación a variable no declarada creaba variable fantasma vía `unwrap_or_else(|| res.insertar(...))`) se eliminó: ahora propaga `Err`. Locks de mutex y expect del ámbito raíz son invariantes válidas. Tests: `tests/hir.rs` (hir_lower_asignacion_no_declarada_falla, hir_lower_programa_con_varios_errores_no_panica, hir_lower_estructura_incompleta_no_panica, hir_lower_valido_sigue_ok). |
| GAP-031 | Paridad VM — closures mutables | ABIERTA | P1 | `tests/closures.rs` usa solo tree-walk para closures mutables; sin test diferencial VM para contador mutable |
| GAP-032 | Formateador — preservación de comentarios | CERRADA (revalidar) | P2 | `formateador.rs` captura `lx.comentarios()` y emite comentarios (`emitir_comentarios_antes/restantes`, inspección 2026-12-10). La afirmación previa (“lexer descarta #”) está desactualizada; conviene revalidar casos borde. |
| GAP-033 | Genéricos definibles por usuario | PARCIAL (revalidar) | P2 | Hay evidencia de soporte en parser/HIR/MIR/semántica y pruebas `tests/genericos_*` (v0.8.1). El estado “no existe en ninguna capa” es obsoleto; falta confirmar alcance real vs. limitaciones (monomorfización/nominales/backends). |
| GAP-034 | Traits / Interfaces | PARCIAL (revalidar) | P2 | Existen pruebas/soporte nominal S8 (`tests/s8_traits_metodos.rs`, rutas en parser/semántica/motores/backends). La fila previa es obsoleta; falta delimitar alcance soportado vs. dinámico/avanzado. |
| GAP-035 | OOP / Estructuras con nombre | PARCIAL (revalidar) | P2 | Existen structs/enums nominales y métodos (tests `s8_structs_nominales.rs`, `s8_enums_nominales.rs`, `registros.rs`). “No existe” es obsoleto; falta precisar modelo (sin OOP completa clásica). |
| GAP-036 | Canales de concurrencia | PARCIAL (Fase 10) | P2 | Canales implementados (`crear_canal/enviar/recibir/cerrar_canal`) en `evaluador.rs`/`vm.rs` con spec `concurrencia-fase-10.md` y tests `concurrencia_fase10.rs`. Pendientes: límites del contrato (sin cancelación/timeout). |
| GAP-037 | Cancelación de tareas | ABIERTA | P2 | Sin mecanismo de cancelación/timeout en contrato (ver `concurrencia-fase-10.md`, GAP-053). |
| GAP-038 | REPL | IMPLEMENTADO (básico, revalidar) | P3 | CLI expone `repl` (`prototipo/src/cli.rs`: `repl()`/comando `repl`). Falta validar madurez/UX/cobertura. |
| GAP-039 | LSP | IMPLEMENTADO (mínimo, revalidar) | P3 | Existe servidor LSP (`prototipo/src/lsp.rs`) y pruebas `tests/lsp.rs`. Cobertura no total. |
| GAP-040 | Debugger DAP | IMPLEMENTADO (mínimo, revalidar) | P3 | Existe adaptador DAP (`prototipo/src/dap.rs`) y pruebas `tests/dap.rs`. Alcance mínimo. |
| GAP-041 | Extensión IDE | IMPLEMENTADO (básico, revalidar) | P3 | Existe `editors/vscode-basilisco/`. Pendiente validar empaquetado/publicación/cobertura real. |
| GAP-042 | Backend nativo — cobertura nominal mínima y tipos | PARCIAL (progreso Etapas A+B+C + Fase 09 B) | P2 | Fase 09 B añade subconjunto nominal aprobado: structs nominales (construcción/acceso/asignación directa C2), enums unitarios y payload posicional, `coincidir` v1, métodos inherentes y dispatch estático trait/método en alcance aprobado. Rechazo explícito BAS-7124 para capacidades no soportadas. Evidencia: smokes nativos Fase 09 y tests S8. Siguen sin soporte: try/catch/invoke, rangos, genéricos nominales, traits avanzados/dyn, stdlib no cubierta (revalidar estado v0.8.1). |
| GAP-043 | Backend WASM — binario directo | ABIERTA | P2 | `backend_wasm.rs` transpila a Rust anotado para `wasm32` (no genera WAT/Wasm directamente). |
| GAP-044 | Documentación / índice desactualizado | ABIERTA | P2 | Desalineación documental confirmada (registro/matriz previos vs v0.8.1). `INDICE-Y-MAPA-DE-COBERTURA.md` y conteos de pruebas históricos requieren actualización con evidencia. |
| GAP-045 | `registry_integration.rs` fuera de CI estándar | PARCIAL (harness reproducible) | P1 | Fase 09 D: eliminada dependencia de `psql` CLI en tests (sqlx directo), añadido `scripts/test-registry-integration.sh` (Docker PostgreSQL efímero) y CI mantiene job `e2e-postgres` con service postgres. Los 2 tests siguen `#[ignore]` en `cargo test --workspace` por requerir PostgreSQL, pero tienen ruta reproducible/determinista en CI/harness. |
| GAP-046 | Sandbox de ejecución | ABIERTA | P2 | Sin seccomp, sin capabilities, sin proceso aislado |
| GAP-047 | Módulos anidados jerárquicos | ABIERTA | P2 | Solo alias plano; sin `mod` jerárquico |
| GAP-048 | Iteradores definibles por usuario | ABIERTA | P2 | `para cada` solo funciona con colecciones integradas y rangos |
| GAP-049 | Benchmarks del lenguaje | ABIERTA | P3 | No existen benchmarks de rendimiento del intérprete |
| GAP-050 | Aplicaciones de ejemplo reales | ABIERTA | P3 | Solo ejemplos de tutorial; sin aplicaciones completas |
| GAP-051 | Paridad TW←→VM en conversiones de asignación (alcance cubierto) | CERRADA | P1 | Conversión/validación tipada alineada en contextos cubiertos (inicialización/reasignación de locales/globales tipadas, parámetros anotados/inferidos y retornos anotados; reglas ADR-0005/spec §3.1), con normalización de causas diagnósticas y pruebas diferenciales TW↔VM. Evidencia técnica (misión integral, validación local): +13 pruebas diferenciales GAP-051, `cargo test --test diferencial_vm` **130 passed, 0 failed, 0 ignored**; `cargo test -p basilisco --lib paridad` 12/0; `cargo fmt --check`/`clippy -D warnings` PASS; `cargo test --workspace --no-fail-fast` PASS (2 ignorados `registry_integration`, B-REG-001). **Observaciones técnicas (preservadas, no equivalencia total):** MIR no conserva nombres de parámetros (VM reporta índice 1-based), persisten diferencias diagnósticas acotadas de representación Lista/Arreglo, cobertura no exhaustiva de todas las rutas de ejecución, y whitelist diferencial mantenida con justificación y restricciones (no autoriza diferencias en `esperado`/`funcion`). |
| GAP-052 | Paridad TW↔VM closures mutables/celdas (Fase 09 A) | CERRADA | P1 | Causa raíz: VM rechazaba `Valor::Celda` en validación/conversión de params/retorno/global/place (diagnóstico tipo celda); TW clonaba entorno por clausura sin compartir celdas mutables. Fix: VM omite conversión/validación para celdas en paths internos; TW envuelve mutables capturadas en `Valor::Celda` compartida al crear clausura y deref/write-through transparente en lookup/asignación/índice/campo nominal. Cobertura: `diff_f09_*` 8/8, `diff_closure_mutable` + `diff_closure_mutable_captura` PASS, `diferencial_vm` 153/0. |
| GAP-053 | Concurrencia robusta tareas/canales (Fase 10) | PARCIAL (READY FOR HUMAN REVIEW) | P1 | Modelo definido e implementado en TW/VM: tareas con ciclo de vida/errores normalizados (`tarea_inexistente`, `tarea_ya_esperada`, `tarea_fallida`, `tarea_funcion_no_encontrada`), canales FIFO con `cerrar_canal` idempotente, drenado antes de cerrado-vacío, errores normalizados (`canal_inexistente`, `canal_cerrado`, `canal_cerrado_vacio`), aislamiento por contexto RAII/thread-local. Paridad TW↔VM en subconjunto soportado; determinismo repetido en pruebas. Cancelación/timeout fuera de contrato obligatorio (documentado). Pendiente aprobación humana; no APROBADA/CLOSED. |

---

## Brechas cerradas confirmadas

| ID | Área | Evidencia de cierre |
|---|---|---|
| GAP-001 | Alcance núcleo 0.3 | ADR aprobado, lista de conformidad en `10-especificacion/` |
| GAP-002 | Gramática | EBNF en `gramatica-de-referencia-0.3.md` + tests de parser |
| GAP-005 | Funciones y retorno | 54 tests en `conformidad_funciones*.rs` |
| GAP-006 | Mutabilidad | `sea`/`var`/`dato`/`const` verificados; 14 tests en `variables.rs` |
| GAP-012 | Runtime / VM | 782 tests pasando; VM motor por defecto |
| GAP-016 (local) | Paquetes local | BPK + SHA-256 + Ed25519; 29+ tests |
| GAP-027 | IR / VM | Completado; 55 tests diferenciales; verificadores funcionales |
| GAP-051 | Paridad TW←→VM conversiones de asignación (alcance cubierto) | Reglas normativas de conversión alineadas en contextos cubiertos; 130/0 diferenciales, whitelist acotada justificada/restringida; limitaciones preservadas (nombres de parámetro no disponibles en MIR/VM, diferencias diagnósticas Lista/Arreglo, cobertura no exhaustiva; sin afirmar equivalencia total) |
| GAP-052 | Paridad TW↔VM closures mutables/celdas | Fase 09 A: VM Celda-transparent en conversión/validación interna; TW captura mutable compartida via Celda; `diferencial_vm` 153/0 incluyendo 8 tests Fase 09 y 2 conocidos. |

---

## Regla de cierre

Una brecha se cierra cuando:
1. Existe una decisión de diseño documentada (ADR o spec)
2. La implementación cubre los casos principales
3. Los tests cubren casos positivos y negativos
4. Los tests forman parte de la suite que corre en CI (no marcados `#[ignore]`)

Una brecha marcada como CERRADA en un informe anterior que tenga tests `#[ignore]` se reclasifica como PARCIAL hasta que el test sea ejecutable sin prerequisitos manuales, o el prerequisito esté documentado en CI.
