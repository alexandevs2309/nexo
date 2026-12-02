# BASILISCO — Auditoría forense integral de runtime, rendimiento, memoria y concurrencia

## 1. Resumen ejecutivo

- **Alcance**: auditoría técnica de solo lectura/inspección sobre el estado real del repositorio, con evidencia estática y verificaciones de entorno. **No se modificó código, configuración, `DEVELOPMENT_STATE.md`, `ROADMAP_MASTER.md`, ni se ejecutaron operaciones Git destructivas.**
- **Estado observado**: BASILISCO es un lenguaje/intérprete en Rust con pipeline real `Lexer -> Parser/AST -> Semántico -> Monomorfización -> HIR -> MIR -> VM (intérprete de MIR)` y ruta Tree-Walk alternativa. Existen backends nativo y WASM con alcance acotado; el WASM actual es un wrapper del subconjunto entero sobre `backend_entero`.
- **Rendimiento**: **NOT VERIFIED** comparativamente. No se encontraron benchmarks de rendimiento representativos en el repositorio (solo docs/listados ajenos a benches). No se ejecutaron comparativas con Python/JS/Go/Rust por riesgo de coste en máquina pequeña (2 CPU, 3.6 GiB RAM), ausencia de harness reproducible y para evitar interferir con artefactos de trabajo concurrente. Existe un optimizador MIR, pero no está cableado en la ruta principal de CLI/VM.
- **Memoria**: **CONFIRMED (modelo base)** no hay GC propio. El modelo es propiedad de Rust + `Clone` profundo para contenedores/strings + `Arc<Mutex<...>>` para estado compartido (celdas, archivos, cierres, módulos, canales/tareas). Hay riesgo estructural de retención por ciclos `Arc` (p. ej. cierre captura `Arc<Mutex<Entorno>>` y el entorno puede contener el cierre/celdas).
- **Concurrencia**: **CONFIRMED (subconjunto TW/VM)** concurrencia real basada en hilos OS (`std::thread::spawn`) con canales `Arc<(Mutex<CanalEstado>, Condvar)>` y aislamiento por contexto de ejecución thread-local/RAII. No hay pool de workers, async runtime, cancelación, timeout ni join global al terminar `main`; tareas bloqueadas pueden mantener hilos/recursos hasta fin de proceso (limitación documentada y aceptada).
- **Madurez**: VM y Tree-Walk tienen la mayor cobertura y paridad diferencial documentada; nativo/WASM son backends parciales con rechazos explícitos y subconjuntos. La portabilidad funcional no debe inferirse solo por existencia de backend.

## 2. Commit y estado del repositorio inspeccionado

| Ítem | Evidencia |
|---|---|
| Ruta inspeccionada | `/home/auron/Escritorio/nexo-base-ultra-completa-0.2/nexo-base-ultra-completa-0.2` |
| Rama | `main` (`git branch --show-current`) |
| HEAD | `54c34e221e066fb3ab364985fd4eaf3cdb43c100` (`git rev-parse HEAD`) |
| Log reciente | `54c34e2 Fase 14...`, `bb1bfed ... phase 07...`, `c89861c ...`, `174f3f1 ...`, `8d4d6ea ...` (`git log --oneline -5`) |
| Remote | `origin https://github.com/alexandevs2309/nexo.git` (fetch/push) |
| Estado worktree | Sucio, con cambios modificados/no rastreados preservados; **no tocados**. |

**Worktree observado (`git status --short --branch`)**: modificados `.github/workflows/ci.yml`, `DEVELOPMENT_STATE.md`, `ROADMAP_MASTER.md`, `docs/PROJECT_SYSTEM.md`, `docs/TEMPLATE_SYSTEM.md`, `editors/vscode-basilisco/test/suite/e2e.test.js`, `prototipo/Cargo.lock`, `prototipo/Cargo.toml`, `prototipo/README.md`, `prototipo/src/cli.rs`, `prototipo/src/evaluador.rs`, `prototipo/src/paquetes.rs`, `prototipo/src/proyecto.rs`, `prototipo/src/semantico.rs`, `prototipo/tests/_tmp_dbg_sols.rs` (eliminado en worktree), `prototipo/tests/bpk.rs`, `prototipo/tests/cli.rs`; no rastreados `dist/`, `docs/reports/BASILISCO_0_8_0_FORENSIC_INVESTIGATION.md`, `docs/reports/BASILISCO_ECOSYSTEM_FORENSIC_AUDIT.md`, `docs/reports/CRATES_IO_0_8_0_READINESS.md`, `docs/reports/FASE_15_CERTIFICACION_INTEGRAL.md`, `prototipo/tests/manifiesto_unificado.rs`, `prototipo/tests/registry_cli_e2e.rs`, `prototipo/tests/self_update_e2e.rs`, `scripts/install.sh`, `scripts/package-linux-x64.sh`, `scripts/test-install-clean-linux.sh`.

**Gobernanza leída**: `AGENTS.md`, `.opencode/skills/basilisco-governance/SKILL.md`, `DEVELOPMENT_STATE.md`, `ROADMAP_MASTER.md`, `docs/governance/*` listado. La fase autorizada actual según `DEVELOPMENT_STATE.md` es “Ninguna (Fase 15 cerrada...)”; esta auditoría se limita a inspección/informe solicitado por el usuario, sin modificar código ni estado de fase.

## 3. Arquitectura real de ejecución

### 3.1 Mapa de módulos

Evidencia: `prototipo/src/lib.rs` declara módulos `lexer`, `parser`, `semantico`, `hir`, `mir`, `optimizador`, `evaluador`, `vm`, `backend_nativo`, `backend_wasm`, `backend_entero`, `runtime`, `paridad`, `monomorfizacion`, `ffi`, `paquetes`, etc. (`lib.rs:7-38`).

| Etapa | Archivos principales | Representación / entrada-salida | Estado | Evidencia |
|---|---|---|---|---|
| Lexer | `lexer.rs`, `token.rs` | fuente `&str` -> tokens / errores léxicos | CONFIRMED implementado | `lib.rs` expone `Lexer`, `Token`, `TipoToken`; CLI usa `Lexer::con_archivo(...).tokenizar()` (`cli.rs:2191,2290`) |
| Parser / AST | `parser.rs` | tokens -> `Vec<Sentencia>` / AST (`Sentencia`, `Expresion`) | CONFIRMED implementado | `parser.rs:21` enum `Expresion`, `parser.rs:178` enum `Sentencia`; CLI `parsear_programa()` (`cli.rs:2194,2293`) |
| Semántico | `semantico.rs`, `simbodo.rs`, `diagnostico.rs` | AST -> análisis tipos/símbolos/errores; contexto usado por lowering | CONFIRMED implementado | CLI crea `ContextoSemantico`, `analizar_programa`, luego `monomorfizar_programa` (`cli.rs:2203-2228,2300-2325`) |
| HIR | `hir.rs` | AST + contexto semántico -> `HirPrograma` | CONFIRMED implementado | `hir.rs:292` `HirPrograma`, `hir.rs:3137-3157` `lower_programa*`; CLI `hir::lower_programa(...); gate_hir(&hir)?` (`cli.rs:2338-2342`) |
| MIR | `mir.rs` | HIR -> `MirPrograma` con bloques/terminadores/locals | CONFIRMED implementado | `mir.rs:5` “preparada para... generación de bytecode para la VM”; `mir.rs:248` `MirPrograma`; CLI `mir::lower_programa(&hir); gate_mir(&programa)?` (`cli.rs:2343-2344`) |
| Optimizaciones MIR | `optimizador.rs` | MIR -> MIR (pases in-place) | PARTIALLY VERIFIED / **no cableado en pipeline principal** | `optimizador.rs:1-28` define plegado constantes, simplificación ramas, eliminación NOPs; `grep` muestra uso solo en `prototipo/tests/optimizador.rs`, no en `cli/backend/vm` |
| Tree-Walk | `evaluador.rs` | ejecuta AST/sentencias directamente sobre `Entorno` | CONFIRMED implementado | `evaluador.rs:1243` `Entorno`, `1504` `ejecutar_programa`; CLI usa ruta TW directa o fallback (`cli.rs:2176-2262`) |
| VM | `vm.rs` | ejecuta MIR (`MirPrograma`) como intérprete de bloques/terminadores | CONFIRMED implementado | `vm.rs:1-4` “Intérprete directo de MIR...”; `vm.rs:240` `MaquinaVirtual`, `1873` `ejecutar_indice`; CLI `ejecutar_fuente_vm` construye VM y ejecuta `main` (`cli.rs:2281-2363`) |
| Backend nativo | `backend_nativo.rs`, `runtime.rs` | MIR -> código Rust generado con runtime embebido | PARTIALLY VERIFIED / acotado | `backend_nativo.rs:1-23` describe alcance y rechazos; genera `mod bsk_runtime` con `include_str!("runtime.rs")` (`backend_nativo.rs:26,52-60`) |
| Backend WASM | `backend_wasm.rs`, `backend_entero.rs` | MIR subconjunto entero/lógico -> Rust `#[unsafe(no_mangle)] extern "C"` | PARTIALLY VERIFIED / prototipo acotado | `backend_wasm.rs:1-25` genera exports desde `backend_entero::generar_funciones_enteras`; `backend_entero.rs:1-22,74` subset entero/lógico, omite texto/E/S no ABI |
| Runtime/stdlib | `runtime.rs`, `vm.rs`, `evaluador.rs`, `ffi.rs`, `http.rs` | soporte de valores, builtins, FFI, HTTP, archivos | CONFIRMED por subsistema, cobertura heterogénea | `runtime.rs:1-7` runtime embebido std-only; VM registra stdlib (`cli.rs:2347`, `vm.rs`); FFI/HTTP/archivos en módulos dedicados |

### 3.2 Recorrido real observado por CLI

**Motor por defecto**: `BASILISCO_MOTOR` o `--motor/--engine`, default `vm` (`cli.rs:95-108,1818`).

**Ruta VM (`ejecutar_fuente_vm`, `cli.rs:2281-2363`)**:
1. Lexer tokeniza (`2290-2292`).
2. Parser parsea programa (`2293-2295`).
3. Semántico analiza (`2300-2317`).
4. Monomorfiza G4 (`2318-2325`).
5. Lowering a HIR (`2338`), gate HIR (`2342`).
6. Lowering a MIR (`2343`), gate MIR (`2344`).
7. VM nueva + `registrar_stdlib()` (`2346-2347`).
8. Requiere y ejecuta `main` (`2350-2353`).

**Ruta Tree-Walk (`ejecutar_fuente`, `cli.rs:2176-2279`)**:
1. Si motor VM, intenta VM; si error de verificación lo propaga, si otro error cae a TW con aviso (`2177-2188`).
2. Lexer+Parser (`2191-2196`).
3. Semántico + monomorfización (`2203-2228`).
4. Crea `Entorno` y ejecuta programa (`2230-2239`).
5. Si no hay valor y solo hay declaraciones top-level, intenta ejecutar `main` por paridad CLI (`2241-2262`).

### 3.3 Hallazgos arquitectónicos clave

- **VM no es bytecode**. CONFIRMED: `vm.rs:3` “Intérprete directo de MIR...”; `vm.rs:14` y `mir.rs:5` mencionan bytecode como futuro. No se hallaron `OpCode/opcode/bytecode` como implementación activa fuera de comentarios (`grep` en `prototipo/src`).
- **Optimizador MIR existe pero no está integrado**. CONFIRMED por evidencia estática: `optimizador.rs` implementa pases; no hay llamadas desde `cli.rs`, `backend_nativo.rs`, `backend_wasm.rs`, `vm.rs`; referencias activas en tests `prototipo/tests/optimizador.rs`.
- **Duplicación de semántica/runtime**. CONFIRMED: existe `Valor`/aritmética en `valor.rs` para intérpretes y `runtime.rs` embebido para backend nativo con enum `Valor` propio; `backend_nativo` incluye runtime verbatim (`backend_nativo.rs:26,52-60`, `runtime.rs:13-39`). Esto es necesario para codegen, pero implica riesgo de divergencia semántica.
- **Backends de codegen acotados**. CONFIRMED: WASM es wrapper entero/lógico sobre `backend_entero` (`backend_wasm.rs:11-24`); nativo rechaza FFI y omite funciones no soportadas con comentario (`backend_nativo.rs:44-118`).
- **Múltiples representaciones reales**. CONFIRMED: AST (`parser.rs`), HIR (`hir.rs`), MIR (`mir.rs`), Valor runtime TW/VM (`valor.rs`), Valor runtime embebido (`runtime.rs`).

## 4. Evaluación de Tree-Walk, HIR, MIR y VM

| Componente | Madurez observada | Evidencia | Riesgos / límites |
|---|---|---|---|
| Tree-Walk (`evaluador.rs`) | Alta relativa en semántica histórica; complejo | 8255 líneas; ejecuta AST, maneja contexto, módulos, concurrencia, stdlib; `ejecutar_programa` (`evaluador.rs:1504`) | Alta complejidad, clones de entorno/captura, locks `unwrap()` (53 ocurrencias), riesgo de ciclos Arc y retención |
| HIR (`hir.rs`) | Implementado, gateado | `HirPrograma`/lowering (`hir.rs:292,3137+`); CLI gate HIR antes de MIR (`cli.rs:2338-2342`) | Representación intermedia grande (4251 líneas); costos de mantenimiento y verificación |
| MIR (`mir.rs`) | Implementado, base de VM/backends | `MirPrograma`/BB/terminadores (`mir.rs:1-7,248`); gate MIR (`cli.rs:2344`) | No bytecode; optimizador no integrado; posible distancia entre capacidades MIR y backends |
| VM (`vm.rs`) | Alta relativa en pipeline actual | Intérprete directo de MIR (`vm.rs:3`); `ejecutar_indice` (`1873`); límites pasos/profundidad/errores tipados (`vm.rs:34-195`); usa `std::sync::mpsc`? no, usa canales/evaluador registries; debug/traza | Interprete recursivo por marcos (comentario alcance), clon de función MIR (`vm.rs:1884`), locks `unwrap()` (16), overhead por dispatch dinámico |
| Optimizador | Experimental/no integrado | Pases de plegado/simplificación/nops (`optimizador.rs:13-28,30-169`) | No mejora el runtime por defecto; riesgo de divergencia si se activa sin cobertura |

## 5. Rendimiento y benchmarks

### 5.1 Evidencia estática

- **CONFIRMED**: no hay `prototipo/benches/`, ni `criterion` en `Cargo.toml`, ni harness de benchmark dedicado. Búsqueda `*bench*` devolvió principalmente docs y archivos de VS Code vendor.
- **CONFIRMED**: existe `optimizador.rs` con pases conservadores, pero **no está conectado al pipeline** principal (`grep` sin usos en `cli/backend/vm`).
- **CONFIRMED**: VM ejecuta MIR por interpretación directa con límites de pasos/profundidad (`vm.rs:3,34-44`), lo cual favorece control/diagnóstico sobre rendimiento máximo.
- **CONFIRMED**: Tree-Walk clona entornos en cierres/lambdas (`evaluador.rs:2352-2361,2742-2751,3743-3749`) y usa `Arc<Mutex<Entorno>>`; VM clona valores/funciones MIR en ejecución (`vm.rs:1884`, grep de clones). Son indicadores de costo, no medición.

### 5.2 Mediciones ejecutadas

| Medición | Resultado | Clasificación |
|---|---|---|
| Comparativa BASILISCO vs Python/Node/Go/Rust | No ejecutada | NOT VERIFIED |
| Benchmarks micro (aritmética, bucles, llamadas, closures, strings, colecciones, objetos, IO, CPU) | No ejecutados | NOT VERIFIED |
| Latencia de inicio CLI | No ejecutada | NOT VERIFIED |
| Memoria RSS/pico bajo carga | No ejecutada | NOT VERIFIED |

**Motivo**: entorno limitado (2 CPU, 3.6 GiB, carga de memoria ya alta), árbol con cambios ajenos no rastreados/modificados, ausencia de benchmarks canónicos en repo, y riesgo de contaminar `target/` o interferir procesos concurrentes. Cualquier compilación `cargo` puede ser costosa; no se realizó para evitar impacto.

### 5.3 Comparativas con otros lenguajes

**NOT VERIFIED**. No se hacen afirmaciones de superioridad/inferioridad. Para una comparación válida se requiere: mismo algoritmo, misma semántica/IO, mismas entradas, optimización equivalente, warmup/iteraciones, mediana/dispersión, hardware/versiones fijadas y artefactos aislados.

## 6. Modelo de memoria

### 6.1 Representación de valores

- **CONFIRMED**: `Valor` en `prototipo/src/valor.rs:30-79` incluye escalares, `Texto(String)`, `Arreglo(Vec<Valor>)`, `Lista(Vec<Valor>)`, `Objeto(BTreeMap<String,Valor>)`, `FechaHora`, `Archivo(Arc<Mutex<ArchivoInterno>>)` (`82-94`), `Modulo(Arc<ModuloCargado>)`, `Funcion`, `FuncionClausura { entorno: Arc<Mutex<Entorno>> }`, `ClausuraMir { capturas: Vec<Valor> }`, `Celda(Arc<Mutex<Valor>>)` y nominales.
- **CONFIRMED**: `Clone` profundo para contenedores/strings/payloads nominales; `Arc::clone` superficial para handles compartidos (`valor.rs:96-141`). `PartialEq` usa identidad para archivo/módulo/celda (`valor.rs:189-192`).

### 6.2 Gestión de memoria real

- **CONFIRMED**: no hay garbage collector propio. Se usa Rust ownership + Arc/Mutex/Condvar/RefCell thread-local. Evidencia: `valor.rs:18`, `evaluador.rs:10,15,280-305`, `vm.rs:239-250`, `ffi.rs:133-137`, `runtime.rs:10,24-25`.
- **CONFIRMED**: `Weak` no aparece en `prototipo/src` (grep sin resultados). Ciclos de `Arc` no son recolectados por Rust.

### 6.3 Áreas de riesgo

| Área | Hallazgo | Clasificación | Evidencia |
|---|---|---|---|
| Ciclos de referencia | Clausura captura `Arc<Mutex<Entorno>>`; entorno puede retener valores/celdas/clausuras que apunten al mismo grafo | CONFIRMED riesgo estructural | `valor.rs:56-60`; `evaluador.rs:2352-2361,2742-2751,3743-3749,1310-1321` |
| Coste de clonación | `Valor::clone` profundo en strings/vec/btreemap/nominales; clones frecuentes en VM/evaluador | CONFIRMED | `valor.rs:96-141`; grep clones en `vm.rs`/`evaluador.rs`; VM clona función MIR (`vm.rs:1884`) |
| Caches globales | Módulos/FFI/caches de importación pueden crecer durante vida del proceso | CONFIRMED | `evaluador.rs:270-272`; `cargador.rs:145-265,386-405`; `ffi.rs:133-137,160-176` |
| Recursos OS | Archivos en `Arc<Mutex<ArchivoInterno>>` con `BufReader/BufWriter`; librerías FFI en Arc; HTTP crea cuerpos string | CONFIRMED | `valor.rs:82-94`; `evaluador.rs:5486-5599`; `ffi.rs:160-176,336-343`; `http.rs:6-25` |
| Poisoning/contención | Uso extendido de `lock().unwrap()` | CONFIRMED | conteo: evaluador 53, vm 16, runtime 2, valor 0 |
| Fugas lógicas bajo carga prolongada | No medido con ejecución prolongada | NOT VERIFIED | falta benchmark/soak test ejecutado en esta auditoría |

## 7. Concurrencia y paralelismo

### 7.1 Modelo real

- **CONFIRMED**: primitivas reales por hilos OS en Tree-Walk y VM. `iniciar_tarea` usa `thread::spawn`; `esperar_tarea` hace `join`; canales con `Arc<(Mutex<CanalEstado>, Condvar)>`, buffer FIFO no acotado, cierre idempotente, recibir bloqueante sobre canal abierto vacío.
- **CONFIRMED**: aislamiento por contexto de ejecución thread-local con RAII (`CTX_CANALES/CTX_TAREAS`, managed/lazy), reemplazo de lazy por contexto fresco en top-level y propagación a tareas hijas/nietas.
- **CONFIRMED**: VM ejecuta tarea con nueva `MaquinaVirtual` y comparte registries/salida según diseño; TW clona entorno para tarea.

Evidencia principal: `evaluador.rs:15,274-367,642-644,6849-7118,8194-8255`; `vm.rs:1564-1661,2317-2507`; `tests/concurrencia_fase10.rs:1-284`; `10-especificacion/concurrencia-fase-10.md:28-112`; `DEVELOPMENT_STATE.md:29,50,61,86-95`.

### 7.2 Garantías y límites

| Aspecto | Estado | Evidencia |
|---|---|---|
| Paralelismo multi-núcleo | PARTIALLY VERIFIED | hilos OS reales permiten ejecución en varios núcleos, pero sin pool/afinidad/work-stealing; no se midió aprovechamiento |
| Determinismo | Parcial por contrato | FIFO/aislamiento/errores normalizados; orden entre productores/planificación OS no determinista (`concurrencia-fase-10.md:112`) |
| Cancelación/timeout | NOT IMPLEMENTED (en alcance Fase 10) | `concurrencia-fase-10.md:88-93,109`; sin API en evaluador/vm |
| Join global al terminar main | NOT IMPLEMENTED | `DEVELOPMENT_STATE.md:29,50`; tests `f10_tarea_sobrevive_fin_main_tw/vm` (`evaluador.rs:8194-8255`) |
| Deadlock/race programático | Riesgo posible | recibir bloqueante sin timeout/cancel; planificación no determinista; locks/condvar correctos pero no eliminan deadlocks lógicos |

### 7.3 Historial de intermitencia

- **CONFIRMED documentado**: Fase 02 registró flakiness previo en canales diferenciales TW/VM por estado global compartido; corregido con contexto aislado RAII. Residual bajo no bloqueante documentado en `DEVELOPMENT_STATE.md:61,86-95`. No se reejecutaron pruebas diferenciales en esta auditoría.

## 8. Sistema de tipos y optimizaciones

- **CONFIRMED**: existe análisis semántico (`semantico.rs`, 7051 líneas) y monomorfización (`monomorfizacion.rs`, 4741 líneas) en pipeline CLI antes de HIR/MIR.
- **CONFIRMED**: gates HIR/MIR en rutas principales (`gate_hir`, `gate_mir`, `PREFIJO_VERIFICACION` en `cli.rs:43-77,2342-2344`; `DEVELOPMENT_STATE.md` Fase 03).
- **CONFIRMED**: HIR/MIR contienen verificadores y estructuras tipadas (ver `hir.rs`, `mir.rs`); Fase 03 cerrada como aprobada con evidencia histórica.
- **PARTIALLY VERIFIED**: garantías semánticas de tipos dependen del alcance cubierto por semántico/verificadores y paridad diferencial; no se revalidó la suite completa en esta auditoría.
- **CONFIRMED**: optimizaciones MIR implementadas en `optimizador.rs` (plegado de constantes, simplificación de ramas, eliminación de NOPs, punto fijo máx. 8 iteraciones) pero no conectadas al pipeline CLI/VM/backends; solo pruebas `prototipo/tests/optimizador.rs` lo usan.

## 9. Backends y portabilidad

| Backend | Estado | Alcance observado | Evidencia | Riesgo |
|---|---|---|---|---|
| VM | CONFIRMED implementado, madurez media-alta relativa | Ejecuta MIR, stdlib registrada, debug/traza, concurrencia TW/VM | `vm.rs:1-4,240,1873`, `cli.rs:2281-2363` | overhead de intérprete; no bytecode |
| Tree-Walk | CONFIRMED implementado, madurez media-alta relativa | Ejecuta AST, fallback/compatibilidad, stdlib/builtins | `evaluador.rs:1243,1504`, `cli.rs:2176-2279` | complejidad alta; clones/ciclos potenciales |
| Nativo | PARTIALLY VERIFIED / acotado | Genera Rust con runtime embebido; soporta subset y rechaza capacidades no soportadas (incl. FFI) | `backend_nativo.rs:1-23,44-118`, `runtime.rs:1-39` | divergencia semántica por runtime duplicado; omisiones por función |
| WASM | PARTIALLY VERIFIED / prototipo acotado | Wrapper sobre `backend_entero`; solo entero/lógico ABI C, omite texto/no soportado | `backend_wasm.rs:1-25`, `backend_entero.rs:1-22,74-79`; tests `backend_wasm.rs` | no paridad general; no es WASM completo del lenguaje |

**Portabilidad**: CONFIRMED que la presencia de backend no implica certificación funcional total. `DEVELOPMENT_STATE.md` registra cierres por alcance con limitaciones (nativo/WASM/FFI/plataformas).

## 10. Estabilidad y estrés

| Área | Evidencia existente | Ejecución en esta auditoría | Estado |
|---|---|---|---|
| Pruebas diferenciales TW/VM | `tests/diferencial_vm.rs`, `concurrencia_fase10.rs` | No ejecutadas | NOT VERIFIED en este run |
| Concurrencia Fase 10 | `tests/concurrencia_fase10.rs` (20 pruebas declaradas en roadmap/estado) | No ejecutadas | PARTIALLY VERIFIED por evidencia documental + inspección |
| Backend WASM | `tests/backend_wasm.rs` verifica generación/compilación/ejecución Node en entorno con deps | No ejecutadas | PARTIALLY VERIFIED por inspección |
| Backend nativo | `tests/backend_nativo.rs` | No ejecutada | NOT VERIFIED |
| Workspace completo | `DEVELOPMENT_STATE.md` reporta PASS histórico bajo condiciones específicas | No ejecutado | NOT VERIFIED (histórico, no reproducido aquí) |
| Cargas prolongadas/memoria/soak | No se identificó suite dedicada | No ejecutadas | NOT VERIFIED / NOT IMPLEMENTED como suite formal visible |

## 11. Hallazgos confirmados

1. **CONFIRMED**. Motor por defecto VM; fallback a Tree-Walk en errores no-verificación. `cli.rs:95-108,2176-2188,1818`.
2. **CONFIRMED**. Pipeline VM real: lexer->parser->semántico->monomorfización->HIR->gate HIR->MIR->gate MIR->VM ejecuta `main`. `cli.rs:2281-2363`.
3. **CONFIRMED**. VM es intérprete directo de MIR, no bytecode. `vm.rs:1-4,14`, `mir.rs:5`.
4. **CONFIRMED**. Existe optimizador MIR con pases conservadores, pero no está integrado al pipeline principal. `optimizador.rs:13-28`; `grep` sin uso en `cli/backend/vm`.
5. **CONFIRMED**. Modelo de memoria sin GC propio; Rust ownership + Arc/Mutex/Condvar. `valor.rs:18,30-79`, `evaluador.rs:15,280-305`, `runtime.rs:10`.
6. **CONFIRMED**. `Valor` clona profundamente contenedores/strings y comparte handles Arc para celda/archivo/módulo/entorno de cierre. `valor.rs:96-141`.
7. **CONFIRMED**. Concurrencia TW/VM usa hilos OS, canales con Mutex+Condvar y contexto aislado por ejecución. `evaluador.rs:274-367,6871-7118`; `vm.rs:1564-1661,2437-2507`.
8. **CONFIRMED**. Limitación aceptada: no hay cancelación/timeout ni join global al terminar main. `10-especificacion/concurrencia-fase-10.md:88-104`; `DEVELOPMENT_STATE.md:29,50`.
9. **CONFIRMED**. Backend WASM es prototipo acotado a entero/lógico vía `backend_entero` y exports `no_mangle`/extern "C". `backend_wasm.rs:1-25`, `backend_entero.rs:74`.
10. **CONFIRMED**. Backend nativo embebe runtime propio y rechaza/omite capacidades fuera de alcance. `backend_nativo.rs:26,44-118`.

## 12. Hallazgos descartados

1. **Descartado: “VM ejecuta bytecode”**. Evidencia indica intérprete directo de MIR; bytecode aparece como futuro. `vm.rs:3,14`, `mir.rs:5`.
2. **Descartado: “Hay GC propio del lenguaje”**. No se halló GC; se observan Arc/Mutex/Rust ownership. `valor.rs`, `evaluador.rs`, `vm.rs`, `runtime.rs`.
3. **Descartado: “Optimizaciones MIR mejoran la ejecución por defecto”**. El módulo existe pero no está cableado en el flujo CLI/VM. `optimizador.rs`, ausencia de llamadas en `cli.rs`.

## 13. Limitaciones no verificables

1. **Rendimiento comparativo** con Python/JS/Go/Rust: NOT VERIFIED (sin harness, sin ejecución controlada).
2. **RSS/memoria pico bajo cargas prolongadas**: NOT VERIFIED (sin soak ejecutado).
3. **Aprovechamiento multi-núcleo real**: NOT VERIFIED (hilos OS existen, pero sin medición).
4. **Ausencia de fugas lógicas en ejecuciones largas**: NOT VERIFIED.
5. **Estado verde actual de suites completas**: NOT VERIFIED en este run; solo hay evidencia histórica en `DEVELOPMENT_STATE.md`.
6. **Paridad total nativo/WASM con TW/VM**: NOT VERIFIED/limitada por alcance documentado.

## 14. Cuellos de botella

| Cuello de botella | Tipo | Evidencia | Impacto |
|---|---|---|---|
| Interpretación MIR en VM | CPU | `vm.rs:1-4` intérprete directo; dispatch por terminadores/sentencias | Overhead frente a bytecode/JIT/nativo |
| Clonado profundo de `Valor` y entornos | CPU/memoria | `valor.rs:96-141`; clones en `vm.rs`/`evaluador.rs`; captura clona `Entorno` | Presión de asignación y latencia |
| Locks `Mutex::lock().unwrap()` en rutas calientes | contención/robustez | evaluador 53, vm 16, runtime 2 | Contención y panic por poisoning |
| Duplicación runtime Valor (intérprete vs embebido) | mantenimiento/semántica | `valor.rs` y `runtime.rs` | Riesgo de divergencia y costo de cambios |
| Canales no acotados y recibir bloqueante sin timeout | concurrencia | `concurrencia-fase-10.md:108-110`, `evaluador.rs:6965-7073` | Uso de memoria/threads bloqueados |
| Optimizador no integrado | rendimiento perdido | `optimizador.rs` sin llamadas en pipeline | Oportunidad no aprovechada |

## 15. Riesgos

1. **Riesgo de retención por ciclos Arc** en cierres/celdas/entornos. Severidad: Media/Alta. Mitigación: auditoría de propiedad, `Weak`, o estrategia de arenas/GC para grafos cíclicos.
2. **Riesgo de escalabilidad de memoria/CPU por clonación**. Severidad: Media. Mitigación: COW/RC inmutable, interning, reducir clones de entorno y MIR.
3. **Riesgo de bloqueo de recursos por tareas sin join global/cancelación**. Severidad: Media (aceptado por contrato actual). Mitigación: timeouts/cancelación/join scoped/structured concurrency.
4. **Riesgo de divergencia semántica entre motores/runtimes**. Severidad: Media. Mitigación: suite diferencial ampliada, generación compartida de semántica, contratos ejecutables.
5. **Riesgo operativo por `unwrap()` en locks**. Severidad: Media. Mitigación: manejo de poisoning, instrumentación, reducción de secciones críticas.

## 16. Recomendaciones técnicas ordenadas por prioridad

| Prioridad | Recomendación | Justificación | Riesgo si se omite | Validación requerida |
|---|---|---|---|---|
| P0 | Definir e implementar estrategia de lifecycle para tareas (join scoped/cancelación/timeout) | Limitación aceptada pero real; puede retener hilos y recursos | leaks lógicos, bloqueos en servicios largos | tests deterministas de cancelación/timeout, soak, no regresión TW/VM |
| P0 | Instrumentar y reducir clonación en hot paths (Valor, entorno, MIR) | Clones profundos visibles en rutas centrales | bajo rendimiento y alto consumo de memoria | microbench aislados antes/después, perfil CPU/alloc |
| P1 | Evaluar activación segura del optimizador MIR en pipeline con flag/evidencia | Existe código pero no aporta al runtime actual | costo de mantenimiento sin beneficio; oportunidades perdidas | pruebas diferenciales TW/VM, negativos, equivalencia semántica |
| P1 | Mitigar ciclos Arc en closures/celdas o documentar contrato de no-ciclos | No hay recolección de ciclos | retención de memoria en programas largos | pruebas de estrés de memoria, inspección de grafos, ASAN/heap profiling donde aplique |
| P1 | Reducir duplicación `valor.rs`/`runtime.rs` con fuente compartida o pruebas de equivalencia generadas | Riesgo de divergencia backend nativo | bugs semánticos sutiles entre backends | differential tests por operación/tipo, golden tests de runtime generado |
| P2 | Introducir benchmarks reproducibles (micro + macro) en `/tmp`/CI aislada | Hoy no hay base de rendimiento verificable | decisiones sin datos | criterio de aceptación con mediana/desviación, hardware fijo, versiones fijadas |
| P2 | Fortalecer observabilidad de contención/poisoning de locks | muchos `unwrap()` | fallos en producción difíciles de diagnosticar | pruebas de estrés concurrente, inyección de fallos, métricas |

## 17. Matriz de capacidades y madurez

| Capacidad | Estado | Madurez | Evidencia |
|---|---:|---:|---|
| Lexer/Parser/AST | CONFIRMED | Alta | `lib.rs`, `cli.rs`, `parser.rs` |
| Semántico + monomorfización | CONFIRMED | Media-Alta | `cli.rs:2203-2325`, `semantico.rs`, `monomorfizacion.rs` |
| HIR lowering + gate | CONFIRMED | Media-Alta | `hir.rs`, `cli.rs:2338-2342` |
| MIR lowering + gate | CONFIRMED | Media-Alta | `mir.rs`, `cli.rs:2343-2344` |
| Optimizaciones MIR en producción | NOT IMPLEMENTED (cableado) | Baja | `optimizador.rs`, sin llamadas pipeline |
| VM MIR-interpreter | CONFIRMED | Media-Alta | `vm.rs:1-4,240,1873` |
| Tree-Walk | CONFIRMED | Media-Alta | `evaluador.rs:1243,1504` |
| Backend nativo general | PARTIALLY VERIFIED | Media-Baja | `backend_nativo.rs`, `runtime.rs` |
| Backend WASM general | PARTIALLY VERIFIED | Baja-Media (subconjunto) | `backend_wasm.rs`, `backend_entero.rs` |
| GC propio | NOT IMPLEMENTED | N/A | ausencia en código; Arc/Mutex |
| Concurrencia OS threads/channels TW/VM | CONFIRMED | Media | `evaluador.rs`, `vm.rs`, tests/spec |
| Cancelación/timeout/join global | NOT IMPLEMENTED | N/A | spec/DEVELOPMENT_STATE |
| Benchmarks reproducibles | NOT IMPLEMENTED | N/A | ausencia de benches/harness |

## 18. Criterios de aceptación para futuras mejoras

1. **Rendimiento**: suite de benchmarks versionada con warmup, >=30 iteraciones, mediana/p95, entorno documentado; comparativas solo con programas equivalentes.
2. **Memoria**: pruebas de soak (>=30 min o equivalente determinista) con seguimiento RSS/pico y verificación de no crecimiento ilimitado en escenarios acotados; prueba específica para ciclos closure/celda.
3. **Concurrencia**: implementar timeout/cancelación/join scoped con pruebas diferenciales TW/VM y pruebas de no-leak de hilos al finalizar.
4. **Optimizador**: integrar detrás de flag; demostrar equivalencia semántica con diferencial completo y no-regresión.
5. **Backends**: matriz explícita “soportado/parcial/no soportado” por feature, con tests automáticos por celda.
6. **Observabilidad**: métricas de tiempo por etapa, asignaciones/clones, contención de locks y estado de tareas/canales.

## 19. Limitaciones de esta auditoría

- No se ejecutaron suites completas ni benchmarks por restricciones de seguridad operativa, costo en máquina pequeña y preservación del worktree sucio.
- Se usó inspección estática con evidencia de archivos/líneas y estado Git. Algunos resultados históricos se citan desde `DEVELOPMENT_STATE.md`/reportes, marcados como históricos.
- La existencia de archivos no rastreados de auditorías previas no fue alterada; este informe es independiente.

## 20. Conclusión

BASILISCO tiene una arquitectura real y sustancial de compilador/intérprete con pipeline HIR/MIR/VM y una ruta Tree-Walk, más concurrencia real por hilos en TW/VM. Sus límites principales no están en ausencia de componentes, sino en madurez operativa: optimizador no integrado, modelo de memoria propenso a clones/ciclos por diseño actual, lifecycle de tareas incompleto, y backends nativo/WASM parciales. La prioridad técnica más valiosa es hacer medible y robusto lo ya existente (benchmarks, lifecycle de concurrencia, control de memoria/clones, equivalencia entre motores) antes de ampliar superficie funcional.