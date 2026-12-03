# BASILISCO C4.1 — Inventario stdlib (módulos prioritarios)

> **Fecha:** 2026-12-03 (actualizado)  
> **Tipo:** inventario inicial (sin cambios de comportamiento)  
> **Alcance:** texto, colecciones, archivos, JSON, numérico, fecha/hora, HTTP, concurrencia, FFI (resumen). Basado en inspección de `prototipo/src/evaluador.rs` y tests `conformidad_*`. No es especificación exhaustiva.

## Leyenda
- **Evidencia:** C = código inspeccionado, T = existe test conformidad/relacionado, P = paridad TW↔VM cubierta en suites diferenciales.
- **Estado:** OK = observado funcional; OBS = observado, falta contrato formal; RIESGO = inconsistencia/smell.

## 1. Texto

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `longitud(x)` | `texto|lista|arreglo|objeto -> entero` | entero | `E1009`, `E1004` | C,T | chars en texto, elementos en colecciones |
| `contiene(x,y)` | `texto,texto -> logico`; `arreglo|lista,valor -> logico` | lógico | aridad/tipo | C,T | |
| `empieza_con(t,sub)` | `texto,texto -> logico` | lógico | aridad/tipo | C,T | |
| `termina_con(t,sub)` | `texto,texto -> logico` | lógico | aridad/tipo | C,T | |
| `es_vacio(x)` | `texto|arreglo|lista -> logico` | lógico | aridad/tipo | C,T,P | Alineado TW↔VM (2026-12-03); docs/stdlib ya lo documentaba para colecciones |
| `mayusculas/minusculas(t)` | `texto -> texto` | texto | aridad/tipo | C,T | Unicode |
| `recortar(t)` | `texto -> texto` | texto | aridad/tipo | C,T | `trim()` |
| `reemplazar(t,buscar,nuevo)` | `texto,texto,texto -> texto` | texto | aridad/tipo | C,T | replace global |
| `subcadena(t,inicio,fin)` | `texto,entero,entero -> texto` | texto | aridad/tipo, `IndiceTextoFueraDeRango` | C,T | `[inicio,fin)` por char |
| `dividir(t,sep)` | `texto,texto -> lista<texto>` | lista | aridad/tipo, `SeparadorVacio` | C,T | |
| `unir(lista,sep)` | `lista<texto>,texto -> texto` | texto | aridad/tipo, conversión si item no texto | C,T | |
| `posicion(x,y)` | `texto,texto -> entero`; `arreglo|lista,valor -> entero` | entero (-1) | aridad/tipo | C,T | |
| `invertir(x)` | `texto|arreglo|lista -> mismo tipo` | mismo tipo | aridad/tipo | C,T | |
| `ordenar(x)` | `texto|arreglo|lista -> mismo tipo` | mismo tipo | aridad/tipo, no ordenables | C,T | |
| `a_entero/a_decimal/a_real(t)` | `texto -> número` | número | aridad/tipo, `ConversionTextoInvalida` | C,T | |
| `texto(v)` | `valor -> texto` | texto | aridad | C,T | |

## 2. Colecciones

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `agregar(c,v)` | `arreglo|lista,valor -> mismo` | copia con elemento | aridad/tipo | C,T | No muta original |
| `eliminar(c,idx)` | `arreglo|lista,entero -> mismo` | copia sin idx | aridad/tipo, `IndiceFueraDeRango` E1057 | C,T | C4.2a normalizado |
| `invertir/ordenar` | ver Texto | copia | tipo/no ordenable | C,T | |
| `map(c,fn)` | `arreglo|lista,funcion -> mismo` | misma familia | aridad/tipo, error callback | C,T,P | |
| `filtrar(c,fn)` | `arreglo|lista,funcion -> mismo` | misma familia | aridad/tipo, callback debe devolver lógico | C,T,P | |
| `reducir(c,fn,acc)` | `arreglo|lista,funcion,valor -> valor` | acumulador | aridad/tipo | C,T,P | |
| `repetir` | `texto,entero -> texto` | texto | aridad/tipo, entero negativo | C,T | TW+VM; n>=0 |

## 3. Archivos / I/O

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `abrir(ruta,modo)` | `texto,texto -> archivo` | archivo | `RutaNoPermitida` (D1-A), `ArchivoNoEncontrado`, `PermisosDenegados`, `ErrorDeArchivo` | C,T | modos `leer, escribir, agregar` |
| `leer_linea(f)` | `archivo -> texto` | texto | cerrado/modo/error | C,T | normaliza newline |
| `leer_todo(f)` | `archivo -> texto` | texto | cerrado/modo/error | C,T | |
| `escribir(f,t)` | `archivo,texto -> nulo` | nulo | cerrado, modo escritura, IO | C,T | |
| `escribir_linea(f,t)` | `archivo,texto -> nulo` | nulo | cerrado, modo escritura, IO | C,T | agrega newline |
| `cerrar(f)` | `archivo -> nulo` | nulo | tipo | C,T | idempotencia no inspeccionada aquí |
| `fin_de_archivo(f)` | `archivo -> logico` | lógico | cerrado/IO | C,T | lectura por `fill_buf().is_empty()` |
| `existe_archivo(ruta)` | `texto -> logico` | lógico | `RutaNoPermitida` | C,T | D1-A |
| `leer_archivo(ruta)` | `texto -> texto` | texto | `RutaNoPermitida`, no encontrado, permisos | C,T | helper |
| `escribir_archivo(ruta,contenido)` | `texto,texto -> nulo` | nulo | `RutaNoPermitida`, permisos/error | C,T | helper |

## 4. JSON

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `json_parsear(texto)` | `texto -> valor` | valor JSON | aridad/tipo, `ErrorJson` E1058 | C,T | `serde_json` |
| `json_serializar(valor)` | `valor -> texto` | texto | aridad/tipo, `ErrorJson` E1058 | C,T | |
| `json_obtener(obj,clave)` | `objeto,texto -> valor|nulo` | valor o nulo | aridad/tipo | C,T | faltante => `Nulo` |

## 5. Numérico

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `abs(x)` | `entero|decimal|real -> mismo` | mismo | overflow entero | C,T | |
| `max(a,b)/min(a,b)` | numéricos compatibles | numérico | tipo | C,T | entero/decimal/real/mixtos |
| `raiz(x)` | `entero|decimal|real -> real` | real | tipo | C,T | `sqrt` |
| `potencia(base,exp)` | numéricos | entero o real | overflow entero, tipo | C,T | entero^entero>=0 intenta entero |
| `piso/techo/redondear(x)` | `entero|decimal|real -> entero` | entero | overflow/rango, tipo | C,T | real valida finito y rango i64 |

## 6. Fecha/hora

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `ahora()` | `() -> entero` | entero | aridad | C,T | delega `crate::fechas::ahora` |
| `fecha_actual()` | `() -> texto` | texto | aridad | C,T | |
| `formatear_fecha(ms,fmt)` | `entero,texto -> texto` | texto | aridad/tipo | C,T | |

## 7. HTTP

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `http_get(url)` | `texto -> texto` | texto | aridad/tipo, `ErrorDeRed` (D2-A, E1039) | C,OBS | bloqueante, ureq, sin headers/status/timeout API |
| `http_post(url,cuerpo)` | `texto,texto -> texto` | texto | aridad/tipo, `ErrorDeRed` (D2-A) | C,OBS | |

## 8. Concurrencia

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `crear_canal()` | `() -> entero` | id canal | — | C,T,P | buffer ilimitado |
| `enviar(c,v)` | `entero,valor -> nulo` | nulo | `CanalInexistente` E1094, `CanalCerrado` E1095 | C,T,P | |
| `recibir(c)` | `entero -> valor` | valor | `CanalInexistente`, `CanalCerradoVacio` E1096 | C,T,P | bloqueante |
| `cerrar_canal(c)` | `entero -> nulo` | nulo | `CanalInexistente` | C,T,P | idempotente observado |
| `iniciar_tarea(nombre)` | `texto -> entero` | id tarea | `TareaFuncionNoEncontrada` E1093, tipo/aridad | C,T,P | hilos OS |
| `esperar_tarea(id)` | `entero -> valor` | valor | `TareaInexistente` E1090, `TareaYaEsperada` E1091, `TareaFallida` E1092 | C,T,P | |

## 9. FFI (resumen)

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `cargar_ffi(ruta)` | `texto -> entero` | id lib | E1070-E1071 | C,T | ver C1 |
| `llamar_ffi(id,sim,args,tipo?)` | `entero,texto,lista,[texto] -> valor` | dinámico | E1072-E1082 | C,T | C ABI, no sandbox |
| `descargar_ffi(id)` | `entero -> nulo` | nulo | E1073-E1074 | C,T | |

## 10. Brechas / siguiente C4

- ~~Completar `repetir`~~ — resuelto 2026-12-03 (handler TW añadido + test).
- ~~Normalizar smell: `eliminar` usa `IndiceTextoFueraDeRango` para colecciones.~~ — resuelto 2026-12-03 (C4.2a: `IndiceFueraDeRango` E1057 en TW/VM/paridad).
- ~~Normalizar errores JSON~~ — resuelto 2026-12-03 (C4.2b: `ErrorJson` E1058 en TW/VM/paridad).
- Añadir inventario de firmas exactas para funciones no inspeccionadas (entrada/salida consola, helpers varios).
- C6.2/C6.3 y D siguen pendientes.

## 11. Entrada/Salida consola

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `leer()` | `() -> texto` | texto | aridad, error lectura stdin | C,OBS | lee línea, recorta \n/\r |
| `leer_entero()` | `() -> entero` | entero | aridad, `EntradaInvalida`, IO | C,OBS | |
| `leer_decimal()` | `() -> decimal` | decimal | aridad, `EntradaInvalida`, IO | C,OBS | |
| `leer_real()` | `() -> real` | real | aridad, `EntradaInvalida`, IO | C,OBS | |
| `mostrar(...)` | sentencia/builtin especial | nulo/efecto | — | C,T | salida stdout |
| `mostrar_sin_salto(...)` | sentencia/builtin especial | nulo/efecto | — | C,T | sin newline |

## 12. Estado C4.1b

- `repetir`: gap TW corregido (2026-12-03).
- Todos los nombres en `es_builtin` (64) tienen handler en `evaluar_builtin` (verificación por script 2026-12-03).
- Pendiente: inventario detallado de funciones no inspeccionadas a fondo (entrada consola edge cases, helpers internos), y normalización de smells (índice colección, errores JSON). MD
