# Plantilla Backend API (BASILISCO nativo, experimental)

## Archivos
- `app.bsk` — API mínima (importa módulo)
- `util_http.bsk` — librería reusable (`publico funcion`)
- `smoke.sh` — smoke de verificación

## Ejecutar
```bash
cd prototipo/plantillas/backend-api
cargo run -q --manifest-path ../../Cargo.toml -p basilisco -- run app.bsk
```

## Smoke
```bash
bash prototipo/plantillas/backend-api/smoke.sh
```

## Módulos
- Usa `usar "util_http.bsk" como http` y llamadas `http.responder_json(...)`.
- Ver límites: `10-especificacion/modulos-uso-limites.md`.
