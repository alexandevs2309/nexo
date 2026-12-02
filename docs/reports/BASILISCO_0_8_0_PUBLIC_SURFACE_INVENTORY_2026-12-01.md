# BASILISCO 0.8.0 — Inventario de superficie pública (lib)

> **Fecha:** 2026-12-01  
> **Fuente:** `prototipo/src/lib.rs` y conteo de `pub` items por módulo (heurístico por regex; requiere revisión humana).  
> **Uso:** soporte a Política API A (CLI-first, lib Rust 0.x no garantizada).

## 1. Resumen

- `pub mod`: **30**
- `pub use`: **8** grupos de reexport
- Total ítems `pub` (heurístico en módulos de primer nivel): **413** aprox. (suma de conteos por módulo)

## 2. Módulos públicos (`src/lib.rs`)

| Módulo | Pub items (heurístico) | Observación |
|---|---:|---|
| `backend_entero` | 2 | Backend interno |
| `backend_nativo` | 4 | Backend interno |
| `backend_wasm` | 1 | Backend interno |
| `cargador` | 11 | Carga/imports; potencialmente interno |
| `cli` | 8 | CLI; contrato real por binario, no por lib Rust |
| `cliente_remoto` | 6 | Remoto/instalación; sensible |
| `dap` | 3 | Tooling |
| `diagnostico` | 6 | Diagnóstico |
| `evaluador` | 22 | Núcleo runtime; muchos tipos reexportados |
| `fechas` | 3 | Stdlib |
| `ffi` | 5 | FFI; sensible |
| `formateador` | 1 | Tooling |
| `hir` | 21 | IR interna |
| `http` | 2 | Stdlib |
| `lexer` | 5 | Frontend |
| `lsp` | 9 | Tooling |
| `mir` | 23 | IR interna |
| `optimizador` | 2 | IR interna |
| `paquetes` | 52 | PM/registry; superficie grande |
| `paridad` | 26 | Testing/normalización; reexportada en lib |
| `parser` | 17 | Frontend; reexportada parcialmente |
| `proyecto` | 8 | Proyecto/manifiesto |
| `runtime` | 31 | Runtime |
| `semantico` | 43 | Semántica/tipos; superficie grande |
| `servidor` | 8 | Registry/server |
| `simbodo` | 18 | Tabla símbolos |
| `token` | 3 | Frontend |
| `valor` | 18 | Runtime |
| `vm` | 40 | VM |
| `monomorfizacion` | 35 | Compilación/genéricos |

## 3. Reexports (`pub use`)

- `evaluador::{CausaError, Entorno, ErrorEjecucion, evaluar}`
- `lexer::Lexer`
- `paridad::{Backend, Capacidad, ClasificacionMulti, Comparacion, EfectosObservables, EjecucionBackend, ResultadoNormalizado, SoporteBackend, ValorNormalizado, capacidades_backend, clasificar_multibackend, comparar_semantica, normalizar_error_tw, normalizar_error_vm, normalizar_valor, resultado_desde_salida_simple}`
- `parser::{ErrorSintactico, Expresion, Parser, Sentencia}`
- `semantico::ContextoSemantico`
- `simbodo::{AmbitoId, CategoriaSimbodo, GestorAmbitos, Simbodo, SimbodoId, TablaSimbodo}`
- `token::{ErrorLexico, TipoToken, Token}`
- `valor::{ESCALA_DECIMAL, MotivoAritmetico, PRECISION_DECIMAL, Valor}`

## 4. Riesgos observados

- **Superficie amplia**: 30 módulos públicos y 413+ items públicos heurísticos; alto riesgo de romper consumidores Rust aunque no sean objetivo.
- **Enums públicos reexportados** (`Expresion`, `Sentencia`, `TipoToken`, etc.): agregar variantes rompe `match` exhaustivo externo.
- **Módulos internos expuestos** (`hir`, `mir`, `optimizador`, `runtime`, `vm`, `monomorfizacion`): deberían considerarse internos bajo política A.
- **Semver-checks inconcluso**: no valida esta superficie de forma útil en el estado actual.

## 5. Recomendación bajo Política A

1. Documentar explícitamente “lib Rust no estable”.
2. No prometer compatibilidad de estos módulos/items.
3. En fase posterior (con pruebas), reducir visibilidad (`pub(crate)`) y minimizar `pub use`.
4. Mantener contrato real en CLI/manifiestos/formatos documentados.
