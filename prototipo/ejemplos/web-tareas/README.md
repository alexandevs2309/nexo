# Ejemplo web: tareas (mini-framework v0.2)

Ejemplo real pequeño hecho con la plantilla del mini-framework.

## Ejecutar
```bash
# desde la raíz del repo
cp -r prototipo/ejemplos/web-tareas /tmp/bsk-tareas
cp -r prototipo/web/pkg /tmp/bsk-tareas/pkg
python3 -m http.server 8080 --bind 127.0.0.1 --directory /tmp/bsk-tareas
```
Abrir `http://127.0.0.1:8080/`.
