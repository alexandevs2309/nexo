# App web real pequeña (framework realista)

Ejemplo con 2 pantallas (Inicio/Tareas y Acerca), estado, formulario/lista y router hash.

## Ejecutar
```bash
cp -r prototipo/ejemplos/web-app-real /tmp/bsk-app-real
cp -r prototipo/web/pkg /tmp/bsk-app-real/pkg
python3 -m http.server 8080 --bind 127.0.0.1 --directory /tmp/bsk-app-real
```
Abrir `http://127.0.0.1:8080/`.
