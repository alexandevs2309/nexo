# Dogfooding (v2)

## Apps/proyectos (pequeños, reales como prueba)
- Frontend: `prototipo/proyectos/frontend-notas/`, `frontend-notas-pro/`, `ejemplos/web-async/`, `ejemplos/web-tareas-v3/`
- Backend: `prototipo/proyectos/backend-api/`, `prototipo/proyectos/backend-tareas/`
- Fullstack: `prototipo/proyectos/fullstack-hola/`, `prototipo/proyectos/fullstack-kv/` (KV atómico, 2 workers), `prototipo/proyectos/fullstack-tareas/` (KV + API tareas)

## Qué valida
- Render/acciones/estado (web)
- Async frontera JS
- Módulos importables en backend nativo
- Estado + modelo concurrencia (single-worker)
- Smokes repetibles

## Brecha para "grande/serio" completo
- Apps medianas con mantenimiento por versiones/releases
- Auth, validación robusta, observabilidad
- Carga/concurrencia mayor y storage externo real
- Async/módulos más integrados
