# Plantilla Web BASILISCO (experimental)

Plantilla oficial (mini-framework experimental).

## Estructura
- `index.html` — página
- `main.js` — arranque app
- `app.bsk` — lógica/render BASILISCO
- `framework.js` — runtime puente JS <-> BASILISCO
- `pkg/` — paquete wasm-web (copiar/build)

## Usar
```bash
cp -r prototipo/plantillas/web mi-app
cp -r prototipo/web/pkg mi-app/pkg
cd mi-app
python3 -m http.server 8080 --bind 127.0.0.1
```

Abrir `http://127.0.0.1:8080/`.
