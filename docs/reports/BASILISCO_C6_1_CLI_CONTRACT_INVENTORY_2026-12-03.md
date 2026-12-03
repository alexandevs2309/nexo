# BASILISCO C6.1 — Inventario de contrato CLI

> **Fecha:** 2026-12-03  
> **Tipo:** inventario basado en `prototipo/src/cli.rs` y `prototipo/tests/cli.rs` (1754 líneas).  
> **Estado:** Inventario operativo; no sustituye especificación formal. Validar antes de declarar contrato estable.

## 1. Códigos de salida (observados)

| Código | Significado | Evidencia |
|---:|---|---|
| `0` | Éxito | múltiples tests `status.success()` |
| `1` | Error de ejecución/validación/archivo/semántica/runtime | tests archivo inexistente, lex/sint/sem/runtime, build inexistente, probar fallido, etc. |
| `2` | Uso inválido / argumentos incorrectos | `cli_rechaza_uso_invalido_exit_2`, `build a b`, `depurar` sin args |

## 2. Matriz comando × caso (observada)

| Comando | Caso | Exit esperado | Evidencia (tests/cli.rs) |
|---|---|---:|---|
| `version` / `--version` / `-V` | muestra versión BASILISCO | 0 | `version_identifica_basilisco` |
| `ayuda` / `--help` / `-h` | muestra ayuda | 0 | `ayuda_muestra_run` |
| `run/ejecutar/r <archivo>` | `.bsk` válido | 0 | `ejecuta_extension_canonica` |
| `run` | `.basilisco` legado válido | 0 | `ejecuta_extension_legado` |
| `run` | `.nx` | !=0 (1) | `rechaza_nx` |
| `run` | extensión desconocida | !=0 (1) | `rechaza_extension_desconocida` |
| `run` | sin extensión | !=0 (1) | `rechaza_archivo_sin_extension` |
| `run` | archivo inexistente | 1 | `archivo_inexistente_falla`, `cli_archivo_inexistente_exit_1` |
| `run` | sin archivo (uso inválido) | 2 | `run_sin_archivo_es_error_de_uso` / uso inválido |
| `run` | error léxico/sintáctico/semántico/runtime | 1 | `cli_errores_lex_sint_sem_ejecucion` |
| `analizar/check` | archivo válido | 0 | `analizar_archivo_valido` |
| `analizar/check` | archivo inválido | 1 | `analizar_archivo_invalido` |
| `analizar` | archivo inexistente | 1 | `cli_archivo_inexistente_exit_1` |
| `build/compilar` | invalido/uso | 2 | `build a b` |
| `build` | archivo inexistente | 1 | `build no.bsk` |
| `inicializar/init` | nuevo proyecto | 0 | `cli_inicializar_y_probar_contrato` |
| `inicializar/init` | proyecto ya existe | 1 | `cli_inicializar_y_probar_contrato` |
| `probar/test <dir>` | tests pasan | 0 | `cli_inicializar_y_probar_contrato` |
| `probar/test <dir>` | hay fallos | 1 | `cli_inicializar_y_probar_contrato` |
| `probar/test <dir>` | dir vacío/sin casos válidos | 1 | `cli_inicializar_y_probar_contrato` |
| `depurar` | sin args/uso inválido | 2 | observado en suite CLI (caso uso) |
| `nuevo` | crea proyecto/archivo | 0 | `nuevo_crea_hola_bsk_y_se_ejecuta` |
| `nuevo` | nombre existente/rechazado | !=0 | `nuevo_con_nombre_conserva_bsk_y_no_sobrescribe`, `nuevo_rechaza_extension_distinta` |
| `fmt/formatear` | formato ok | 0 | casos CLI |
| `repl` | sesión interactiva | 0 | `repl_persistencia_sesion_vm`, `repl_inicializadores_no_replay`, `repl_multilinea_y_recuperacion` |
| `lsp` | arranque/protocolo | 0 (proceso servidor) | `tests/lsp.rs` (suite separada) |
| `doctor` | diagnóstico | 0/1 según entorno | verificar contrato detallado |
| `self-update` | actualización | 0/1 según config/entorno | verificar contrato detallado |

## 3. Gaps / siguientes pasos

- Completar matriz exacta para `doctor`, `self-update`, `bpk`, `depurar`, `paquete`, flags.  
- Convertir filas “observadas” en tabla de contrato estable con mensaje/categoría mínima.  
- Añadir pruebas de contrato solo donde falte (evitar duplicar 1754 líneas existentes).
- Alinear docs de usuario con códigos 0/1/2.