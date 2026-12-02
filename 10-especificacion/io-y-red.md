# I/O y Red — Estado actual (C3.1)

> **Estado:** Subconjunto básico implementado.  
> **Alcance:** I/O de archivos local + cliente HTTP bloqueante mínimo. Sin sockets, sin HTTP server, sin streams de red.

## 1. Archivos

### Primitivas observadas
`abrir`, `leer_linea`, `leer_todo`, `escribir`, `escribir_linea`, `cerrar`, `fin_de_archivo`, `existe_archivo`, `leer_archivo`, `escribir_archivo`.

### Comportamiento esperado (alto nivel)
- `abrir(ruta, modo)` devuelve handle de archivo; modos soportados según implementación (p. ej. lectura/escritura).
- `leer_linea/leer_todo/escribir/escribir_linea` operan sobre handle abierto.
- `cerrar` invalida el handle; uso posterior debe fallar.
- `existe_archivo/leer_archivo/escribir_archivo` son helpers de ruta.

### Límites
- Semántica exacta de modos/encoding/errores debe validarse por tests/código; no asumir paridad completa con otros lenguajes.
- Rutas y permisos dependen del SO/entorno.

## 2. HTTP cliente

### Primitivas
- `http_get(url: texto) -> texto`
- `http_post(url: texto, cuerpo: texto) -> texto`

### Implementación observada
- `prototipo/src/http.rs` usa `ureq` bloqueante.
- Devuelve cuerpo de respuesta como texto.
- Errores actualmente mapeados a `FFIInvalido/ErrorInvocacion` (smell de diagnóstico; pendiente mejora C3.3).

### Límites / no-garantías
- Solo cliente; no hay `http_server`, `listen`, `accept`.
- Sin headers personalizados, status code, streaming, timeout configurable por API BASILISCO.
- Bloqueante: puede bloquear la tarea/hilo llamante.
- Seguridad/red: sujeto a comportamiento de `ureq`/TLS/entorno; no documentado como sandbox de red.

## 3. No soportado (actual)
- Sockets TCP/UDP, DNS bajo nivel.
- HTTP server.
- Streams incrementales de red/archivos con API de streams.
- Async I/O.

## 4. Recomendaciones
- Para frameworks futuros, se requiere diseño de primitivas de red (al menos TCP/streams) y modelo de errores/concurrencia; no asumir que HTTP cliente actual es suficiente.