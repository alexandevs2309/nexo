# WASM Host Imports (REC-05) — ADR/Spec mínima

Estado: borrador implementado (mínimo). Sin Fase 16.

## Objetivo
Permitir que programas BASILISCO ejecutados en wasm32 (feature `wasm-web`) llamen capacidades del host JS de forma explícita y controlada.

## Modelo de capacidades
- **Sin acceso implícito** a DOM/red/FS/tiempo por defecto fuera del núcleo.
- Cada capacidad se expone como builtin explícito `web_*` disponible solo en `wasm32 + feature wasm-web`.
- El host (JS) provee la implementación; BASILISCO solo declara la importación.
- Errores de host se devuelven como `NoSoportado`/error tipado (sin panic).

## Capacidades implementadas (spike)
| Builtin | Firma | Host | Estado |
|---|---|---|---|
| `web_consola_log(texto)` | texto -> nulo | `console.log` | Implementado |
| `web_ahora_ms()` | () -> entero | `Date.now()` | Implementado |
| `web_storage_leer(clave)` | texto -> texto | `localStorage.getItem` | Implementado (sync) |
| `web_storage_guardar(clave, valor)` | texto,texto -> nulo | `localStorage.setItem` | Implementado (sync) |
| `web_dom_obtener_texto(id)` | texto -> texto | `document.getElementById(...).textContent` | Implementado (sync) |
| `web_dom_poner_texto(id, valor)` | texto,texto -> nulo | `document.getElementById(...).textContent=` | Implementado (sync) |
| `web_fetch_texto(url)` | texto -> texto | `XMLHttpRequest` sync (GET) | Implementado (sync, limitado CORS/hilo UI) |

## Capacidades planificadas (no implementadas)
| Capacidad | Builtin candidato | Nota |
|---|---|---|
| fetch async | `web_fetch_texto_async(url)` | Versión async real (Promise) requiere API async/await en runtime |
| timers/eventos | `web_set_timeout` etc. | Requiere integración con event loop (REC-06) |
| DOM avanzado | `web_dom_*` (eventos/attrs/nodos) | Requiere modelo de handles/seguridad |

## Seguridad
- Solo capacidades explícitas `web_*`.
- Sin FFI C en wasm.
- Sin FS/hilos OS en wasm.
- Futuro: tabla de capacidades habilitadas por el host.
