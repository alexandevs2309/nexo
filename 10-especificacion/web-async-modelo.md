# Modelo Async Web (Bloque 2)

Estado: mínimo viable (frontera explícita).

## Decisión
- La VM sigue síncrona (no suspensión).
- Async se hace en JS (frontera explícita), luego BASILISCO procesa el resultado.

## Patrón
1. JS hace `await obtenerJson(...)` / `fetch(...)`.
2. JS pasa resultado a BASILISCO con `invocar`/`invocar_funcion_con_args_async`.
3. Estado se actualiza y se re-renderiza.

## Helpers framework
- `obtenerJson(url, opciones?)`
- `accionAsync(app, clave, fn)` (helper opcional)

## Ejemplo
- `prototipo/ejemplos/web-async/`

## Límite
- No hay `await` dentro de BASILISCO.
- Errores de red/CORS se manejan en JS.
