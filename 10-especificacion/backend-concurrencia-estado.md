# Backend: concurrencia y estado (Bloque 4)

## Modelo actual
- `http_servir` atiende conexiones con workers (pool).
- Sin primitivas seguras de estado mutable compartido entre workers en BASILISCO.

## Regla segura (v0)
- Para estado en memoria: usar `max_workers = 1` (o modo single worker).
- Para concurrencia real: usar almacenamiento externo (DB/archivo/servicio) o diseñar primitivas seguras (futuro).

## Ejemplo
- `prototipo/proyectos/backend-tareas/` usa estado en memoria con 1 worker.

## Primitiva KV compartida (nuevo, mínimo)
- `kv_guardar(clave, valor_texto)` / `kv_leer(clave)` / `kv_existe(clave)` / `kv_borrar(clave)` / `kv_claves()`
- Estado global en proceso (Mutex), visible entre workers.
- Límite: RMW no atómico a nivel BSK (leer-modificar-guardar son 2 llamadas). Para contadores/colas usar storage externo o futura primitiva atómica.
- Smoke: `prototipo/proyectos/backend-tareas/smoke_kv.sh`.
