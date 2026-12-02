# BASILISCO C1 — Auditoría FFI (estado actual)

> **Fecha:** 2026-12-02  
> **Bloque:** C1 FFI madura (Fase C, plan de cimientos)  
> **Tipo:** auditoría/inventario, **sin cambios de comportamiento**  
> **Alcance:** implementación, integración por motor, tests, docs, riesgos y huecos.

## 1. Resumen ejecutivo

FFI C ABI existe como **subconjunto funcional** en Tree-Walk y VM, con rechazo explícito en backend nativo/WASM. La base es real y probada en Linux x86_64 para casos básicos, pero **no está “madura”** para el criterio C1: faltan contrato de seguridad más fuerte, cobertura de casos límite/hostiles, claridad de modelo de ownership/memoria en bordes, y validación multiplataforma/CI.

**Dictamen C1 actual:** **PARCIAL / NOT MATURE**.

## 2. Inventario de implementación

| Componente | Archivo | Estado | Evidencia |
|---|---|---|---|
| Núcleo FFI | `prototipo/src/ffi.rs` (363 líneas) | IMPLEMENTADO | `CausaFfi` (E1070-E1082), registro global `HashMap<i64, Arc<Library>>`, `AtomicI64` ids, `cargar_libreria`, `descargar_libreria`, `llamar_funcion` |
| Dependencias | `prototipo/Cargo.toml` | PRESENTES | `libffi = "5.2"`, `libloading = "0.9"` |
| Tree-Walk / evaluador | `prototipo/src/evaluador.rs` | INTEGRADO | builtins `cargar_ffi`/`descargar_ffi`/`llamar_ffi` (~7119-7255); `CausaError::FFIInvalido { causa }`; código usa `causa.codigo()` |
| VM | `prototipo/src/vm.rs` | INTEGRADO | maneja `cargar_ffi`/`llamar_ffi`/`descargar_ffi` por nombre builtin; mapea a `crate::ffi::*`; `ErrorVm::FfiInvalido` |
| Paridad/normalización | `prototipo/src/paridad.rs` | PRESENTE | categoría `FfiInvalido`, normalización de detalle/ids |
| Backend nativo | `prototipo/src/backend_nativo.rs` | RECHAZO EXPLÍCITO | detecta FFI y emite `BAS-7124` (`no soportada; usar Tree-Walk o VM`) |
| Backend entero/WASM | `prototipo/src/backend_entero.rs` | RECHAZO EXPLÍCITO | `BAS-7124` para `cargar_ffi/llamar_ffi/descargar_ffi` |
| Tests E2E FFI | `prototipo/tests/ffi.rs` (684 líneas) | PRESENTES | compila C fixture con `cc`, omite si no hay compilador; cubre enteros, real, decimal, texto, nulo, errores, paridad TW↔VM, ciclo de vida, NUL, boundaries |
| Fixtures C | `prototipo/tests/fixtures-ffi/ejemplo_ffi.c` | PRESENTE | fixture C (directorio existe) |
| Spec | `10-especificacion/ffi-abi.md` (111 líneas) | PRESENTE | contrato ABI C, tipos, errores E1070-E1082, matriz compatibilidad, limitaciones |
| Semántico | `prototipo/src/semantico.rs` | **SIN MENCIONES FFI** (grep) | no se observaron referencias a `cargar_ffi/llamar_ffi/descargar_ffi`; riesgo de tipado/diagnóstico tardío o inconsistente según ruta |

## 3. Superficie soportada hoy

### API expuesta a BASILISCO
- `cargar_ffi(ruta: texto) -> entero`
- `llamar_ffi(id: entero, simbolo: texto, args: lista, tipo_retorno?: texto) -> valor`
- `descargar_ffi(id: entero) -> nulo`

### Tipos de argumento soportados
`entero` (i64), `real` (f64), `decimal` (f64 escalado `/10^9`), `texto` (`CString`, NUL-terminated, vida durante llamada).

### Tipos de retorno soportados
`entero`, `logico` (i64 != 0), `real`, `decimal` (f64 reescalado, valida finito/rango), `texto` (copia desde `*const c_char`, rechaza nulo), `nulo`/`vacío`.

### Errores tipados
E1070 biblioteca no encontrada, E1071 no cargable, E1072 símbolo no encontrado, E1073 id inválido, E1074 descargada, E1075 firma/tipo retorno inválido, E1076 aridad incompatible (reservado), E1077 tipo argumento incompatible/NUL interno, E1078 conversión fuera de rango, E1079 resultado incompatible, E1080 error invocación/pánico capturado, E1081 estado recurso inválido, E1082 memoria.

## 4. Integración por motor

| Motor | Estado | Observación |
|---|---|---|
| Tree-Walk | **SUPPORTED** | Integrado en evaluador; tests E2E reales |
| VM | **SUPPORTED** | Integrado por nombre builtin; tests de paridad TW↔VM |
| Backend nativo | **UNSUPPORTED (rechazo explícito)** | `BAS-7124` |
| WASM/entero | **UNSUPPORTED (rechazo explícito)** | `BAS-7124`; carga dinámica nativa no aplicable |

## 5. Cobertura de pruebas observada

**Observado en `prototipo/tests/ffi.rs`:**
- Compilación de biblioteca C real con `cc -shared -fPIC`; skip con aviso si no hay compilador.
- Rutas Windows escapadas como literales BASILISCO.
- Enteros, lógico desde entero C, reales, mixtos, decimal escalado, texto, nulo.
- Errores: ruta inexistente, símbolo inexistente, tipo retorno inválido, descargar y llamar, id inválido, tipo argumento no aceptado, texto nulo retorno, decimal NaN/Inf/grande, texto con NUL interno, símbolo con NUL.
- Ciclo de vida: descargar/recargar genera nuevo id; estado dentro de biblioteca.
- Roundtrip/boundaries: `i64::MIN`, eco texto.
- Paridad TW↔VM: casos básicos y errores tipados.
- Código diagnóstico E10xx presente en mensaje.

**No observado / huecos de cobertura:**
- Windows/macOS/ARM64.
- Concurrencia: llamadas FFI simultáneas, descarga mientras otra llamada usa id (hay `Arc<Library>` pero falta prueba dirigida).
- Firmas incompatibles reales C vs llamada BASILISCO (spec advierte UB; no hay prueba de “rechazo seguro” porque no es validable sin metadata).
- Punteros inválidos devueltos por C para `texto` (solo nulo cubierto; UTF-8 inválido se copia con `to_string_lossy` por implementación, no hay test explícito).
- Fugas de recursos del lado C tras `descargar_ffi` (límite documentado).
- Stress/límites: muchas libs cargadas, ids, símbolos largos, args grandes.
- Integración con semántico (diagnóstico antes de ejecución).
- Aislamiento por proceso/sandbox (fuera de alcance, pero debe quedar explícito).

## 6. Hallazgos y riesgos (C1)

### R1 — Modelo de seguridad FFI es inherentemente inseguro por diseño C ABI (ALTO, conocido)
- **Evidencia:** spec §5/§9; `llamar_funcion` usa libffi y confía en que la firma C coincide.
- **Impacto:** firma incompatible, puntero inválido, o UB en C puede corromper/abortar proceso.
- **Estado:** documentado; no mitigado por sandbox. Aceptable solo como FFI convencional con advertencia clara.

### R2 — Registro FFI global por proceso, no por contexto (MEDIO)
- **Evidencia:** `static LIBRERIAS_FFI: LazyLock<Mutex<HashMap<i64, Arc<Library>>>>`.
- **Impacto:** ids compartidos globalmente; posibles fugas si no se descarga; acoplamiento entre ejecuciones en mismo proceso.
- **Mitigación actual:** `Arc<Library>` mantiene lib viva durante llamada; `descargar_ffi` elimina id.

### R3 — Retorno `texto` no libera puntero del callee (MEDIO, contractual)
- **Evidencia:** `ffi.rs` lee `CStr::from_ptr` y copia; spec §5 dice “no libera puntero”.
- **Impacto:** fuga si callee retorna `malloc` y espera que BASILISCO libere. Contrato debe ser muy explícito.

### R4 — `to_string_lossy` en retorno texto (BAJO/MEDIO)
- **Evidencia:** `ffi.rs` usa `to_string_lossy().into_owned()`.
- **Impacto:** UTF-8 inválido no falla; se reemplaza silenciosamente. Puede ocultar corrupción de datos.
- **Decisión necesaria:** ¿es contrato deseado o debe ser error?

### R5 — Semántico sin conocimiento FFI explícito (MEDIO, a confirmar)
- **Evidencia:** grep en `prototipo/src/semantico.rs` no mostró `cargar_ffi/llamar_ffi/descargar_ffi`.
- **Impacto:** validaciones de firma/tipos pueden llegar tarde (runtime) en vez de diagnóstico temprano; depende de cómo semántico trate builtins desconocidos.
- **Siguiente paso:** confirmar comportamiento con prueba dirigida.

### R6 — `E1076 AridadIncompatible` reservado/no validable (BAJO)
- **Evidencia:** spec §6 lo marca reservado; no se observa validación de aridad real C.
- **Impacto:** mismatch de aridad puede caer en UB nativo. Límite ABI C dinámica.

### R7 — Cobertura multiplataforma no verificada (MEDIO)
- **Evidencia:** spec dice Linux x86_64 verificado; Windows/macOS por diseño libloading/libffi.
- **Impacto:** no se puede afirmar soporte multiplataforma FFI.

### R8 — Sin callbacks/structs/punteros opacos/buffers (LÍMITE DE ALCANCE)
- **Evidencia:** spec §8 marca UNSUPPORTED.
- **Impacto:** limita casos reales C; no es bug, es alcance. Debe mantenerse explícito.

## 7. Evaluación contra C1 (“FFI madura”)

| Criterio C1 | Estado | Nota |
|---|---|---|
| Definir alcance FFI soportado (C ABI, tipos, ownership, errores) | **PARCIAL** | Spec existe; faltan decisiones explícitas en bordes (UTF-8 inválido, ownership texto retornado, modelo de proceso/global). |
| Casos reales: llamar C simple, callbacks si aplica, structs/strings/buffers definidos | **PARCIAL** | C simple + strings básicos OK. Callbacks/structs/buffers/punteros opacos fuera de alcance. |
| Pruebas de seguridad: punteros inválidos, tamaños, lifetime, fallos | **PARCIAL** | Hay NUL, nulo, NaN/Inf, ids inválidos, descarga. Faltan concurrencia, stress, puntero texto inválido (riesgo UB), lifecycle más duro. |
| Documentación clara con ejemplos pequeños | **PARCIAL** | `ffi-abi.md` existe; faltan ejemplos de usuario “cómo compilar C y llamar desde bsk” y advertencias de seguridad visibles. |

## 8. Slices siguientes recomendados (pequeños, con evidencia)

1. **C1.1 Contrato y docs de seguridad** (bajo riesgo, sin cambio de comportamiento): endurecer `ffi-abi.md` + docs usuario con advertencias UB/sandbox/ownership; decidir política UTF-8 inválido en retorno texto.
2. **C1.2 Pruebas de hardening**: concurrencia (llamadas simultáneas + descarga), stress de ids/libs, símbolos largos, argumentos grandes; solo tests donde sea seguro/determinista.
3. **C1.3 Semántico/builtins FFI**: confirmar y, si falta, registrar firmas conocidas para mejor diagnóstico temprano; con tests.
4. **C1.4 Decisión de alcance 0.x**: declarar explícitamente “FFI C ABI subset, convencional, no sandbox” como límite de producto; no prometer callbacks/structs hasta diseño aprobado.
5. **C1.5 Multiplataforma** (costoso): validar Linux/macOS/Windows en CI cuando haya runners.

## 9. Fuera de alcance inmediato (no hacer sin diseño)

- Callbacks C→BASILISCO.
- Structs/layout C, punteros opacos, buffers raw, variádicos.
- Sandbox/proceso aislado para código nativo no confiable.
- Soporte WASM/backend nativo para FFI dinámico.

## 10. Evidencia usada

- Código: `prototipo/src/ffi.rs`, `prototipo/src/evaluador.rs`, `prototipo/src/vm.rs`, `prototipo/src/paridad.rs`, `prototipo/src/backend_nativo.rs`, `prototipo/src/backend_entero.rs`, `prototipo/Cargo.toml`.
- Tests: `prototipo/tests/ffi.rs`, `prototipo/tests/fixtures-ffi/`.
- Docs: `10-especificacion/ffi-abi.md`.
- Búsqueda: `grep` por `cargar_ffi/llamar_ffi/descargar_ffi/ffi` en `prototipo/src` y repo.