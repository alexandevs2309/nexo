# Fullstack Tareas (BASILISCO)

App fullstack pequeña:
- Backend BASILISCO (API + estáticos), 1 worker.
- Estado en KV (`kv_sumar` para IDs, lista en KV).
- Frontend HTML+JS.

## Ejecutar
```bash
cd prototipo/proyectos/fullstack-tareas
cargo run -q --manifest-path ../../Cargo.toml -p basilisco -- run app.bsk
```
Abrir: http://127.0.0.1:8080
