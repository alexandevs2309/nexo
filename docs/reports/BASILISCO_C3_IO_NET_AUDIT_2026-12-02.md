# BASILISCO C3 — Auditoría I/O y red (estado actual)

> **Fecha:** 2026-12-02  
> **Bloque:** C3 I/O y red como primitivas (Fase C)  
> **Tipo:** auditoría/inventario, sin cambios de comportamiento en este reporte  
> **Evidencia:** `prototipo/src/http.rs`, `prototipo/src/evaluador.rs`, `prototipo/src/vm.rs`, `prototipo/tests/conformidad_io.rs`, grep en `prototipo/src`.

## 1. Resumen ejecutivo

I/O de archivos existe como primitivas básicas; HTTP existe solo como **cliente bloqueante mínimo** (`http_get`, `http_post`) sobre `ureq`. No hay sockets, HTTP server, streams API, ni abstracciones de red de bajo nivel. Cobertura de tests de I/O/red es limitada.

**Dictamen C3 actual:** **PARCIAL / BÁSICO, NO COMPLETO PARA "cimientos de frameworks"**.

## 2. Inventario observado

### Archivos / I/O
- `abrir`, `leer_linea`, `leer_todo`, `escribir`, `escribir_linea`, `cerrar`, `fin_de_archivo`, `existe_archivo`, `leer_archivo`, `escribir_archivo` (nombres presentes en evaluador/builtins).
- `prototipo/tests/conformidad_io.rs` (3 tests): escribir/leer, abrir inexistente error, cerrar y usar error.

### HTTP cliente
- `prototipo/src/http.rs` (25 líneas): `http_get(url)` y `http_post(url,cuerpo)` usando `ureq`, bloqueante, devuelve cuerpo como `Valor::Texto`.
- Integrado en evaluador y VM como builtins nativos.
- Errores mapeados a `CausaError::FFIInvalido { causa: ErrorInvocacion { detalle } }` (evaluador) / `ErrorVm::FfiInvalido(...)` (VM). **Smell semántico**: error HTTP/red reportado como FFI.

### No observado
- Sockets TCP/UDP.
- HTTP server / listen/accept.
- Streams/lectura incremental de red.
- Timeouts configurables en API BASILISCO.
- TLS/cert policy expuesta al usuario.
- Tests de http (no hay `*http*` tests).

## 3. Hallazgos

### N1 — HTTP muy mínimo (MEDIO)
- Solo GET/POST, solo body texto, sin headers/status/request options/timeout configurables. Suficiente para demos, insuficiente como primitiva general.

### N2 — Error HTTP mapeado a FFIInvalido (MEDIO)
- Confunde diagnóstico: usuario ve FFI cuando el fallo es red/HTTP. Debería ser causa de I/O/red o NoSoportado específico con categoría clara. Cambio sensible por compatibilidad.

### N3 — Sin servidor/sockets (BRECHA C3)
- C3 busca primitivas para que alguien pueda construir un framework simple encima. Sin sockets/server, eso no es posible hoy.

### N4 — Cobertura de tests I/O/red baja (MEDIO)
- 3 tests IO archivo. 0 tests HTTP observados. No timeout/cierre/concurrencia/red.

### N5 — Seguridad/límites no documentados (MEDIO)
- No doc clara sobre bloqueo, DNS/red externo, TLS, timeouts por defecto de ureq, tamaño respuesta, rutas de archivo.

### N6 — Inconsistencia de validación de ruta (MEDIO, observado)
- `abrir` abre rutas directamente sin `validar_ruta_archivo` (observado en `evaluador.rs`), mientras `existe_archivo/leer_archivo/escribir_archivo` sí usan `validar_ruta_archivo`.
- Implicación: política de sandbox de rutas no es uniforme. Corregir requiere decisión de compatibilidad/seguridad (puede romper programas que abren rutas fuera de cwd/root). Documentado como hallazgo; no cambiado en este slice.

## 4. Evaluación C3

| Criterio | Estado |
|---|---|
| Definir primitivas necesarias | **PARCIAL** - archivo básico y HTTP cliente existen; sockets/server ausentes |
| Implementar mínimo útil | **PARCIAL** |
| Pruebas timeout/errores/cierre/concurrencia | **INSUFICIENTE** |
| Documentar seguridad y límites | **INSUFICIENTE** |

## 5. Slices recomendados

1. **C3.1 Doc de I/O y red actual**: inventario, garantías, bloqueos, límites, seguridad, no-garantías.
2. **C3.2 Tests IO deterministas**: más casos de archivo (UTF-8, inexistente, permisos donde seguro, fin_de_archivo, leer_todo). HTTP solo con mock/local server si determinista.
3. **C3.3 Diagnóstico HTTP/red**: separar de FFIInvalido (cambio sensible; planificar).
4. **C3.4 Diseño de primitivas mínimas de red**: decisión explícita si C3 incluirá sockets/TCP server o se difiere. Implementación grande; requiere alcance aprobado.