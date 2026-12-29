# Proyecto backend: Tareas API

API real pequeña con estado en archivo y worker único.

- Estado: `tareas.json` (modelo single-worker).
- Rutas: GET `/salud`, GET `/tareas`, POST `/tareas`.
- Ejecutar: `cd prototipo/proyectos/backend-tareas && cargo run -q --manifest-path ../../Cargo.toml -p basilisco -- run app.bsk`
- Smoke: `bash prototipo/proyectos/backend-tareas/smoke.sh`
