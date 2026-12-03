# BASILISCO C4.1 — Inventario stdlib (módulos prioritarios)

> **Fecha:** 2026-12-03  
> **Tipo:** inventario inicial (sin cambios de comportamiento)  
> **Alcance:** texto, colecciones, archivos, JSON. Basado en inspección de `prototipo/src/evaluador.rs` y tests `conformidad_*`. No es especificación exhaustiva.

## Leyenda
- **Evidencia:** C = código inspeccionado, T = existe test conformidad/relacionado, P = paridad TW↔VM cubierta indirectamente en suites diferenciales (no detallado aquí).
- **Estado:** OK = observado funcional; OBS = observado, falta doc/contrato formal; RIESGO = inconsistencia/smell.

## 1. Texto

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `longitud(x)` | `texto|lista|arreglo|objeto -> entero` | entero | `E1009` aridad, `E1004` tipo | C,T | Cuenta chars en texto, elementos en colecciones |
| `contiene(x,y)` | `texto,texto -> logico`; `arreglo|lista,valor -> logico` | lógico | aridad/tipo | C,T | Texto usa substring; colecciones usan igualdad |
| `empieza_con(t,sub)` | `texto,texto -> logico` | lógico | aridad/tipo | C,T | |
| `termina_con(t,sub)` | `texto,texto -> logico` | lógico | aridad/tipo | C,T | |
| `es_vacio(t)` | `texto -> logico` | lógico | aridad/tipo | C,T | Solo texto en handler inspeccionado |
| `mayusculas(t)` | `texto -> texto` | texto | aridad/tipo | C,T | Unicode upper |
| `minusculas(t)` | `texto -> texto` | texto | aridad/tipo | C,T | Unicode lower |
| `recortar(t)` | `texto -> texto` | texto | aridad/tipo | C,T | `trim()` |
| `reemplazar(t,buscar,nuevo)` | `texto,texto,texto -> texto` | texto | aridad/tipo | C,T | `replace` global |
| `subcadena(t,inicio,fin)` | `texto,entero,entero -> texto` | texto | aridad/tipo, `IndiceTextoFueraDeRango` | C,T | Índices por char, rango `[inicio,fin)` |
| `dividir(t,sep)` | `texto,texto -> lista<texto>` | lista | aridad/tipo, `SeparadorVacio` | C,T | sep vacío error |
| `unir(lista,sep)` | `lista<texto>,texto -> texto` | texto | aridad/tipo, error conversión si item no texto | C,T | Items deben ser texto |
| `posicion(x,y)` | `texto,texto -> entero`; `arreglo|lista,valor -> entero` | entero (-1 si no) | aridad/tipo | C,T | Índice por char en texto |
| `invertir(x)` | `texto|arreglo|lista -> mismo tipo` | mismo tipo | aridad/tipo | C,T | Texto invierte chars |
| `ordenar(x)` | `texto|arreglo|lista -> mismo tipo` | mismo tipo | aridad/tipo, valores no ordenables | C,T | Ordena in-place copia; texto por chars |
| `a_entero(t)` | `texto -> entero` | entero | aridad/tipo, `ConversionTextoInvalida` | C,T | `trim().parse::<i64>()` |
| `a_decimal(t)` | `texto -> decimal` | decimal | aridad/tipo, `ConversionTextoInvalida` | C,T | `Valor::decimal_desde_lexema` |
| `a_real(t)` | `texto -> real` | real | aridad/tipo, `ConversionTextoInvalida` | C,T | `trim().parse::<f64>()` |
| `texto(v)` | `valor -> texto` | texto | aridad | C,T | `to_string()` del valor |

## 2. Colecciones

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `longitud(c)` | ver Texto | entero | tipo | C,T | También lista/arreglo/objeto |
| `contiene(c,v)` | ver Texto | lógico | tipo | C,T | |
| `posicion(c,v)` | ver Texto | entero | tipo | C,T | -1 si no |
| `agregar(c,v)` | `arreglo|lista,valor -> mismo tipo` | nueva colección | aridad/tipo | C,T | No muta original; devuelve copia con elemento |
| `eliminar(c,idx)` | `arreglo|lista,entero -> mismo tipo` | nueva colección | aridad/tipo, índice fuera de rango | C,T | idx >= 0; usa `IndiceTextoFueraDeRango` (smell de nombre) |
| `invertir(c)` | ver Texto | mismo tipo | tipo | C,T | |
| `ordenar(c)` | ver Texto | mismo tipo | tipo/no ordenable | C,T | |
| `map(c,fn)` | `arreglo|lista,funcion -> mismo tipo` | misma familia | aridad/tipo, errores del callback | C,T,P | `llamar_por_valor` por elemento |
| `filtrar(c,fn)` | `arreglo|lista,funcion -> mismo tipo` | misma familia | aridad/tipo, callback debe devolver lógico | C,T,P | |
| `reducir(c,fn,acc)` | `arreglo|lista,funcion,valor -> valor` | acumulador | aridad/tipo | C,T,P | `fn(acc,item)` |
| `repetir(...)` | (no inspeccionado en este slice) | | | T? | Verificar firma/semántica |

**Smells C4:** `eliminar` usa `IndiceTextoFueraDeRango` para colecciones (nombre engañoso); `agregar/eliminar/invertir/ordenar` devuelven copia (bien) pero contrato debe ser explícito.

## 3. Archivos / I/O

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `abrir(ruta,modo)` | `texto,texto -> archivo` | archivo | aridad/tipo, `RutaNoPermitida` (D1-A), `ArchivoNoEncontrado`, `PermisosDenegados`, `ErrorDeArchivo` | C,T | Modos observados: `leer, escribir, agregar` |
| `leer_linea(f)` | `archivo -> texto` | texto | archivo cerrado, modo, EOF/error | C,T | normaliza \n/\r |
| `leer_todo(f)` | `archivo -> texto` | texto | cerrado/modo/error | C,T | |
| `escribir(f,...)` / `escribir_linea` | inspección parcial | | | C,T | Validar firmas exactas en C4.1b |
| `cerrar(f)` | `archivo -> nulo` | nulo | ya cerrado? | C,T | |
| `fin_de_archivo(f)` | `archivo -> logico` | lógico | | OBS | Verificar |
| `existe_archivo(ruta)` | `texto -> logico` | lógico | `RutaNoPermitida`, aridad/tipo | C,T | valida ruta (D1-A) |
| `leer_archivo(ruta)` | `texto -> texto` | texto | `RutaNoPermitida`, no encontrado, permisos, error | C,T | helper de ruta |
| `escribir_archivo(ruta,contenido)` | `texto,texto -> nulo`? | nulo | `RutaNoPermitida`, permisos/error | C,T | helper de ruta |

**Riesgo:** antes de D1-A `abrir` no validaba ruta; ya unificado. Confirmar cobertura para `fin_de_archivo`, `escribir`, `escribir_linea`.

## 4. JSON

| Función | Firma observada | Retorno | Errores observados | Evidencia | Notas |
|---|---|---|---|---|---|
| `json_parsear(texto)` | `texto -> valor` | objeto/lista/valor | aridad/tipo, `AsignacionIncompatible` con detalle JSON inválido | C,T | Usa `serde_json` |
| `json_serializar(valor)` | `valor -> texto` | texto | aridad/tipo, no serializable | C,T | |
| `json_obtener(obj,clave)` | `objeto,texto -> valor|nulo` | valor o nulo | aridad/tipo | C,T | falta clave => `Nulo` |

**Smells C4:** errores JSON usan `AsignacionIncompatible` (semánticamente impreciso). Mejorable bajo D2-like o mapeo específico futuro.

## 5. Brechas / siguientes slices C4

1. Completar firmas exactas de `escribir`, `escribir_linea`, `fin_de_archivo`, `repetir`.
2. Normalizar nombres de error para índices de colección (no `IndiceTextoFueraDeRango`).
3. Documentar contrato de mutabilidad/copia para colecciones.
4. Revisar errores JSON/red/concurrencia para consistencia (D2 ya avanzó en red/concurrencia).
5. Generar inventario similar para numérico, fecha/hora, HTTP, concurrencia, FFI (FFI ya en C1).