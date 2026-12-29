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
- Atómicas: `kv_sumar(clave, delta_entero)` (RMW atómico, retorna nuevo valor), `kv_guardar_si_no_existe(clave, valor)` (set-if-absent).
- Estado global en proceso (Mutex), visible entre workers.
- Límite: operaciones compuestas más allá de sumar/set-if-absent siguen siendo no atómicas a nivel BSK.
- Smokes: `prototipo/proyectos/backend-tareas/smoke_kv.sh`, `smoke_kv_atomico.sh`.
