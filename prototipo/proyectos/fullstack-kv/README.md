# Fullstack KV (BASILISCO)

Demo fullstack pequeña/real:
- Backend BASILISCO sirve API + estáticos.
- Estado compartido con `kv_sumar/kv_leer` (atómico, 2 workers).
- Frontend HTML+JS consume la API.

## Ejecutar
```bash
cd prototipo/proyectos/fullstack-kv
cargo run -q --manifest-path ../../Cargo.toml -p basilisco -- run app.bsk
```
Abrir: http://127.0.0.1:8080
