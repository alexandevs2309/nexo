# RFC-RT-002 — HTTP/1.1 server mínimo BASILISCO

> **Fecha:** 2026-12-04 (borrador v2)  
> **Estado:** Aprobado para implementación experimental WS3 (decisión usuario 2026-12-04)  
> **Tipo:** Diseño (sin implementación)  
> **Depende de:** RFC-RT-001 aprobado, D3-A aprobado

## 1. Alcance MVP

- HTTP/1.1 sobre TCP.
- Métodos: GET, POST, HEAD.
- Request: path, query raw, headers, body por `Content-Length`.
- Response: status, headers, body texto.
- Default `Connection: close`.

## 2. Fuera de alcance MVP

TLS, HTTP/2, chunked upload complejo, multipart, websocket, compresión, SSE, keep-alive avanzado.

## 3. Límites por defecto (propuestos)

| Límite | Valor inicial | Motivo |
|---|---:|---|
| Max request line | 8 KB | evitar abuso parser |
| Max headers total | 16 KB | límite memoria |
| Max body | 1 MB | MVP seguro |
| Timeout lectura | 5 s | evitar slowloris simple |
| Timeout escritura | 5 s | evitar conexiones colgadas |
| Max conexiones | 128 | bound de recursos |

## 4. API borrador

```bsk
sea srv = http_escuchar("127.0.0.1", 8080)
mientras verdadero {
  sea req = http_aceptar(srv, 5000)
  si req["metodo"] == "GET" {
    http_responder(req, 200, {"Content-Type": "text/plain"}, "hola")
  } sino {
    http_responder(req, 404, {"Content-Type": "text/plain"}, "no encontrado")
  }
}
```

> Nota: forma exacta de req/res (objeto/mapa/struct) se define al implementar, manteniendo semántica.

## 5. Seguridad mínima obligatoria

- Parseo estricto, rechazo de request malformada (400/413/408/431).
- Nunca ejecutar input; nunca panic por input externo.
- No exponer rutas FS por defecto.
- Logging sin volcar secretos/body completo por defecto.

## 6. Pruebas requeridas

- Unit: parser HTTP, límites, headers inválidos.
- Integración: curl GET/POST, 404, 400, 413, timeout.
- Fuzz: parser/request line/headers.
- TW↔VM: diferencial para builtins nuevas.

## 7. Gate de implementación

Solo iniciar con: RFC-RT-001 aprobado + RFC-RT-002 aprobado + decisión explícita D3-A + plan de pruebas. Implementación en lotes pequeños con evidencia.
