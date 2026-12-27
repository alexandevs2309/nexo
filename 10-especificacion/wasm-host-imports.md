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

## Capacidades planificadas (no implementadas)
| Capacidad | Builtin candidato | Nota |
|---|---|---|
| fetch | `web_fetch_texto(url)` | Requiere diseño async/sync (fetch es Promise) |
| storage | `web_storage_leer/claves/escribir` | Requiere política de permisos |
| DOM | `web_dom_*` | Requiere modelo de handles/seguridad |
| timers/eventos | `web_set_timeout` etc. | Requiere integración con event loop (REC-06) |

## Seguridad
- Solo capacidades explícitas `web_*`.
- Sin FFI C en wasm.
- Sin FS/hilos OS en wasm.
- Futuro: tabla de capacidades habilitadas por el host.
