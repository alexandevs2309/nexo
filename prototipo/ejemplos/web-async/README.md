# Ejemplo web async (frontera JS)

JS hace fetch async; BASILISCO procesa/formatea el resultado.

## Ejecutar
```bash
cp -r prototipo/ejemplos/web-async /tmp/bsk-async
cp -r prototipo/web/pkg /tmp/bsk-async/pkg
python3 -m http.server 8080 --bind 127.0.0.1 --directory /tmp/bsk-async
```
