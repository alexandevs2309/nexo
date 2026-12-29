# Distribución de módulos (Bloque 1)

## Nativo (recomendado ahora)
### Opción A — archivo local (simple, funciona)
- `usar "util_http.bsk" como http`
- Reproducible copiando archivos/versionando en repo.

### Opción B — paquetes con manifiesto/lock (toolchain)
- `bsk init`
- `bsk add <dep> <version>` / `bsk instalar`
- `basilisco.lock` fija resolución.
- El runtime resuelve imports usando lock cuando aplica.

## Web (wasm)
- No hay carga de módulos por FS en navegador.
- Estrategia: empaquetar/bundlear fuentes (concatenar o build step) antes de `ejecutar_fuente`.
- Mantener módulos como archivos fuente, pero generar un "bundle" para web.

## Cierre Bloque 1
- Nativo: import real probado.
- Web: estrategia definida (bundle), no FS runtime.
