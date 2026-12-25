# FFI / ABI — Fase 11

> **Estado:** IMPLEMENTED + VERIFIED (subconjunto ABI C, Fase 11). READY FOR HUMAN REVIEW en alcance definido.
> **Motores soportados:** Tree-Walk y VM (paridad verificada en subconjunto). Backend nativo/WASM: rechazo explícito BAS-7124.

## 1. Modelo de interoperabilidad

BASILISCO expone un puente FFI C mediante tres primitivas:
- `cargar_ffi(ruta: texto) -> entero` — carga biblioteca dinámica, devuelve id.
- `llamar_ffi(id: entero, simbolo: texto, args: lista, tipo_retorno?: texto) -> valor` — invoca símbolo.
- `descargar_ffi(id: entero) -> nulo` — descarga biblioteca por id.

Implementación: `prototipo/src/ffi.rs` (`libloading` para carga, `libffi` para llamadas). Errores tipados `CausaFfi` integrados en `CausaError::FFIInvalido` (TW) y `ErrorVm::FfiInvalido` (VM).

## 2. Contrato ABI

- **ABI:** C ABI de la plataforma (`extern "C"` en el lado C). Convención de llamada: la provista por libffi para la plataforma/toolchain.
- **Plataforma verificada:** Linux x86_64 (entorno CI/local de desarrollo), compilador `cc` disponible.
- **Bibliotecas:** dinámicas (`.so` Linux, `.dll` Windows, `.dylib` macOS por convención de nombre; verificado en Linux).
- **Símbolos:** resueltos por nombre; el nombre no debe contener byte NUL.
- **Duración:** la biblioteca se mantiene viva por `Arc<Library>` durante la invocación aunque otro hilo la descargue. Tras `descargar_ffi`, el id se invalida; llamadas posteriores producen error.

## 3. Tipos y conversiones

| Valor BASILISCO | Tipo C ABI | Notas |
|---|---|---|
| `entero` | `int64_t` / `long long` | 64 bits con signo |
| `real` | `double` | IEEE 754 64-bit |
| `decimal` | `double` | Escalado BASILISCO /10^9 antes de pasar; retorno `double` reescalado a `decimal`, error si no finito o desborda i128 |
| `texto` | `const char*` | UTF-8 NUL-terminated. Argumento: `CString` propiedad de BASILISCO durante la llamada; callee no debe conservar/liberar. Retorno: BASILISCO copia contenido, no libera puntero; nulo => error. |

| tipo_retorno | Tipo C ABI | Resultado BASILISCO |
|---|---|---|
| `entero` (default) | `int64_t` | `entero` |
| `logico` | `int64_t` | `lógico` (`!= 0`) |
| `real` | `double` | `real` |
| `decimal` | `double` | `decimal` o error de rango |
| `texto` | `const char*` | `texto` (copia) o error si nulo |
| `nulo`/`vacío` | `void` | `nulo` |

No hay conversión silenciosa entre tipos incompatibles. Tipos no admitidos como argumento (`lógico`, colecciones, objetos, etc.) producen `E1077`.

## 4. Firmas y validación

- La firma ABI se expresa por los valores reales pasados y `tipo_retorno`. libffi construye el CIF antes de la llamada.
- No se valida la firma C real del símbolo (limitación ABI C dinámica). Una firma incompatible puede causar UB nativo; el contrato exige que el programa BASILISCO coincida con la firma C.
- `tipo_retorno` desconocido => `E1075`.
- El identificador de biblioteca inválido/descargado => `E1073`/`E1074`.

## 5. Memoria, ownership y seguridad

### 5.1 Limitación wasm32

En `wasm32-unknown-unknown` no hay carga dinámica C ABI ni enlazado `libloading/libffi`. Las primitivas FFI devuelven error tipado/controlado `E1099` (`NoSoportadoEnBackend`) en lugar de panic. El núcleo BASILISCO (léxico/parser/semántica/evaluación/VM) sí compila para ese target; la FFI C queda rechazada hasta un diseño de ABI/host-imports específico.

> **Advertencia:** FFI C ABI es **convencional y no sandbox**. Código nativo erróneo o malicioso puede causar UB, corrupción de memoria, deadlocks o abortar el proceso. No usar con bibliotecas no confiables sin aislamiento por proceso (fuera de alcance).

- **Argumentos texto:** BASILISCO crea un `CString` (UTF-8 NUL-terminated) que vive durante toda la invocación. El callee **no debe** retener, modificar ni liberar ese puntero después de retornar.
- **Retorno texto (`const char*`):** BASILISCO lee con `CStr::from_ptr` y **copia** el contenido a `String`. BASILISCO **no libera** el puntero. Contrato del callee: puntero no nulo, válido, NUL-terminated y legible durante la conversión. Si el callee retorna memoria `malloc` que espera liberar el llamador, habrá fuga (responsabilidad del callee/límite documentado). Puntero nulo => `E1079`.
- **UTF-8 inválido en retorno texto:** política actual de implementación: se copia con `to_string_lossy()` (reemplazo U+FFFD), no se produce error. Esta política es explícita pero puede cambiar en una versión futura si se decide endurecer; no depender de ella para validar datos binarios/opacos.
- **Bibliotecas:** `Arc<Library>` evita descarga efectiva durante una llamada en curso. `descargar_ffi` elimina el id del registro; ids viejos quedan inválidos/descargados.
- **Registro:** por contexto de ejecución BASILISCO. Cada contexto de ejecución (entrada top-level o tarea) tiene su propio espacio de ids de biblioteca, evitando colisiones entre tareas/hilos que comparten el mismo registro. El registro global por proceso se mantiene como fallback para llamadas fuera de un contexto gestionado.
- **Pánico Rust:** llamadas libffi envueltas con `catch_unwind`; pánico no controlado en la frontera => `E1080`. **No** impide abort/segfault/UB nativo.
- **Firma ABI:** BASILISCO no valida la firma C real del símbolo (limitación ABI C dinámica). Una firma incompatible puede causar UB nativo; el programa debe coincidir exactamente con la firma C.

## 6. Errores y diagnósticos

| Código | Causa | Descripción |
|---|---|---|
| E1070 | BibliotecaNoEncontrada | Ruta inexistente/no encontrable |
| E1071 | BibliotecaNoCargable | Existe pero no cargable/incompatible |
| E1072 | SimboloNoEncontrado | Símbolo no resuelto |
| E1073 | IdBibliotecaInvalido | Id no válido en registro |
| E1074 | BibliotecaDescargada | Biblioteca ya descargada / id no presente |
| E1075 | FirmaInvalida | Tipo de retorno/firma inválida |
| E1076 | AridadIncompatible | Reservado (no validable sin metadata C) |
| E1077 | TipoArgumentoIncompatible | Tipo de argumento no admitido/con NUL interno |
| E1078 | ConversionFueraDeRango | Decimal no finito/desbordado |
| E1079 | ResultadoIncompatible | Retorno incompatible (p.ej. texto nulo) |
| E1080 | ErrorInvocacion | Error de invocación/pánico capturado |
| E1081 | EstadoRecursoInvalido | Estado de recurso inválido |
| E1082 | Memoria | Error de memoria controlable |
| E1099 | NoSoportadoEnBackend | Operación FFI no disponible en el backend/target (p. ej. `wasm32`) |

Normalización paridad TW↔VM: categoría `FfiInvalido`, subcausa = código, detalle normaliza ids de runtime.

## 7. Integración por motor

| Motor | Estado | Evidencia |
|---|---|---|
| Tree-Walk | SUPPORTED | `prototipo/tests/ffi.rs` (E2E real con cc/libffi/libloading) |
| VM | SUPPORTED | Mismos casos E2E y paridad TW↔VM |
| Backend nativo | UNSUPPORTED | Rechazo explícito `BAS-7124` al detectar `cargar_ffi/llamar_ffi/descargar_ffi` |
| WASM (backend entero/WASM) | UNSUPPORTED | Rechazo explícito `BAS-7124` en backend entero/WASM; carga dinámica nativa no aplicable |
| Target `wasm32-unknown-unknown` (core lib) | UNSUPPORTED (rechazo tipado/controlado) | `cargar_ffi/llamar_ffi/descargar_ffi` retornan `CausaFfi::NoSoportadoEnBackend` (E1099), sin panic/UB; `cargo build --target wasm32-unknown-unknown -p basilisco` compila (REC-01-WASM) |

## 8. Matriz de compatibilidad

| Dimensión | Valor | Clasificación |
|---|---|---|
| ABI | C ABI plataforma, libffi | SUPPORTED (verificado Linux x86_64) |
| Plataformas | Linux x86_64 verificado; Windows/macOS por diseño libloading/libffi | Linux SUPPORTED, otros UNVERIFIED |
| Tipos args | entero, real, decimal, texto | SUPPORTED |
| Tipos ret | entero, logico, real, decimal, texto, nulo/vacío | SUPPORTED |
| Carga/descarga/símbolos | cargar/descargar/resolver | SUPPORTED |
| Texto NUL interno | rechazado | SUPPORTED |
| Punteros opacos | no expuestos | UNSUPPORTED |
| Structs C | no | UNSUPPORTED |
| Callbacks C→BASILISCO | no | UNSUPPORTED |
| Variádicos C | no | UNSUPPORTED |
| Buffers/memoria raw | no | UNSUPPORTED |
| Aislamiento de código nativo | no | UNSUPPORTED (requiere arquitectura proceso aislado) |

## 9. Ejemplo mínimo (Linux)

```c
// ffi_ejemplo.c
long long sumar(long long a, long long b) { return a + b; }
double al_cuadrado(double x) { return x * x; }
```

```bash
cc -shared -fPIC -o libffi_ejemplo.so ffi_ejemplo.c
```

```bsk
funcion main() -> entero {
  sea lib = cargar_ffi("./libffi_ejemplo.so")
  sea r_entero = llamar_ffi(lib, "sumar", [20, 22], "entero")
  sea r_real = llamar_ffi(lib, "al_cuadrado", [64.0], "real")
  descargar_ffi(lib)
  retornar 0
}
```

> La lista de argumentos es un literal `[...]` de BASILISCO (árreglo/lista). `[64.0]` es una lista válida de un elemento de tipo `real`. La firma BASILISCO debe coincidir exactamente con la firma C. Un mismatch puede causar UB nativo.

## 10. Limitaciones

- **Sin sandbox:** UB/crash nativo puede terminar el proceso. No usar con código nativo no confiable sin aislamiento por proceso.
- **Sin validación de firma C real:** la aridad/tipos ABI se construyen desde los argumentos BASILISCO y `tipo_retorno`; no hay metadata C para validar la firma real.
- **No soportado:** callbacks C→BASILISCO, structs, variádicos, punteros opacos, buffers raw, aislamiento por contexto.
- **Retorno texto:** BASILISCO copia y no libera; puntero nulo rechazado; UTF-8 inválido se reemplaza con `to_string_lossy()` (política actual).
- **Ciclo de vida:** `descargar_ffi` invalida el id; no libera recursos internos del lado C.
- **Registro global por proceso:** no aislado por ejecución/concurrencia lógica de BASILISCO.
- **Plataforma:** verificado en Linux x86_64; otros targets por diseño libloading/libffi, **no certificados** en este reporte.
