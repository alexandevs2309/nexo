# RFC-FW-001 — Microframework web experimental para BASILISCO

> **Fecha:** 2026-12-04  
> **Tipo:** RFC (borrador para revisión)  
> **Estado:** Propuesto / no aprobado  
> **Autores:** pendiente  
> **Depende de:** `BASILISCO_FRAMEWORK_READINESS_PLAN_2026-12-04.md`, aprobación explícita; D3-A para runtime red/HTTP server

## 1. Contexto

BASILISCO 0.8.0 (0.x) tiene lenguaje, VM/TW, stdlib base y tooling, pero carece de runtime HTTP server/sockets aprobado (D3-A diferido). Se propone un microframework web **experimental** para validar DX y requisitos reales, sin declarar productivo.

## 2. Objetivo

Definir el alcance mínimo de un microframework web para BASILISCO que permita construir una API pequeña con evidencia reproducible.

## 3. No-objetivos (explícitos)

- No producción, no SLA, no certificación de seguridad.
- No HTTP/2, WebSockets, TLS nativo completo en MVP.
- No ORM, auth productivo, sesiones distribuidas, cola de trabajos.
- No async/await completo si el modelo IO no está aprobado; MVP puede ser bloqueante con límites.
- No compatibilidad multiplataforma certificada más allá de lo evidenciado.

## 4. Usuarios objetivo

- Contribuidores/core que validan el lenguaje en un caso real.
- Early adopters técnicos en entorno controlado (Linux x64 verificado), con expectativa 0.x.

## 5. API borrador (no estable)

```bsk
importar "web" como web

funcion main() {
  sea app = web.nueva()

  app.get("/hola", funcion(req, res) {
    retornar res.texto(200, "hola")
  })

  app.post("/echo", funcion(req, res) {
    sea datos = req.json()
    retornar res.json(200, datos)
  })

  app.escuchar("127.0.0.1", 8080)
}
```

Alternativa aceptable: API funcional sin objeto app, siempre que sea consistente y documentada.

## 6. Requisitos MVP

### Funcionales
- Rutas GET/POST con path exacto y parámetros simples (fase 2).
- Request: método, path, headers, body texto, `json()` con error controlado.
- Response: status, headers básicos, body texto/JSON.
- 404 por defecto, 500 por error no controlado.
- Logging básico por request (método, ruta, status, duración).

### No funcionales
- Límites: tamaño máximo body, timeout lectura/escritura, max conexiones (configurable).
- Errores diagnósticos claros; sin panic no controlado en ruta normal.
- Tests TW↔VM para el subset de lenguaje usado; tests de integración para runtime.

## 7. Dependencias técnicas

| Dependencia | Estado | Acción |
|---|---|---|
| Sockets TCP/HTTP server | Bloqueado D3-A | RFC-RT-002 + aprobación |
| Modelo IO | No definido | RFC-RT-001 |
| JSON | Existe | validar contrato/errores |
| Tareas/canales | Existe | evaluar integración por conexión |
| Paquetes/registry | Aislado/no productivo | WS5 local primero |

## 8. Criterios de aceptación

- RFC aprobado explícitamente.
- MVP runtime implementado con evidencia (tests, smoke, fuzz básico).
- Microframework ejemplo corre en Linux x64 verificado.
- Docs con límites/preview/no productivo.
- Sin claims de certificación multiplataforma o seguridad productiva.

## 9. Riesgos

- Sobrediseñar API antes de tener runtime.
- Exponer superficie de red insegura.
- Elegir modelo IO incompatible con evolución del lenguaje.

## 10. Preguntas abiertas

1. ¿API orientada a objetos (`app.get`) o funcional?
2. ¿Modelo IO MVP: bloqueante por conexión, tareas/canales, o poll interno?
3. ¿El HTTP server vive en stdlib core o en paquete `web` sobre primitivas bajas?
4. ¿Qué subset de HTTP/1.1 es obligatorio en MVP?
5. ¿Cómo se modelan middlewares y errores en BASILISCO idiomático?

## 11. Siguiente paso

Revisar este RFC, resolver preguntas abiertas y, si se aprueba, avanzar con RFC-RT-001/002 antes de implementación.
