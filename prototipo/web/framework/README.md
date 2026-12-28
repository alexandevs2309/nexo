# Mini-framework BASILISCO Web (experimental)

Frontend navegador (WASM). Experimental.

## Qué hace
- BASILISCO: lógica y render (funciones puras).
- JS: estado, eventos y DOM.

## API mínima
- `crearRuntime({ pkgUrl })`
- `crearApp({ mod, root, source, state, render, actions })`

## Uso rápido
```bash
cp -r prototipo/plantillas/web mi-app
cp -r prototipo/web/pkg mi-app/pkg
cd mi-app
python3 -m http.server 8080 --bind 127.0.0.1
```

## Límites
- Sin async dentro de BASILISCO (VM síncrona).
- Sin reactividad automática ni virtual DOM.
- JS maneja eventos/DOM; BASILISCO calcula/renderiza.
- API puede cambiar.
