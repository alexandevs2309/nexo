# Plantilla Web BASILISCO (experimental)

Estructura mínima:
- `index.html` — página
- `main.js` — arranque app (JS)
- `app.bsk` — lógica/render BASILISCO
- `framework.js` — runtime puente (copiar desde `prototipo/web/framework.js`)
- `pkg/` — paquete wasm-web (`basilisco.js` + `.wasm`)

## Build (desde repo)
```bash
cd prototipo
wasm-pack build --target web --out-dir web/pkg -- --features wasm-web
```

## Preparar proyecto
```bash
cp -r prototipo/plantillas/web mi-app
cp prototipo/web/framework.js mi-app/framework.js
cp -r prototipo/web/pkg mi-app/pkg
```

## Ejecutar
```bash
cd mi-app
python3 -m http.server 8080 --bind 127.0.0.1
# abrir http://127.0.0.1:8080
```

## Notas
- JS maneja eventos/DOM; BASILISCO maneja lógica/render.
- ABI web v1: ver `10-especificacion/wasm-abi-web-v1.md`.
