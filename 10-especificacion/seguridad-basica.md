# Seguridad básica (mínimo)

## Backend
- Validar input (body JSON, query params) antes de usar.
- Limitar tamaño/forma en reverse proxy (recomendado).
- CORS/headers: definir según despliegue (no abrir `*` en producción sensible).
- Sin auth integrada: agregar en capa app/proxy.
- FFI no es sandbox.

## Frontend
- Escapar HTML (`escaparHtml`) al renderizar listas/datos.
- No usar `innerHTML` con datos no confiables sin escapar.

## Límites
- No hay hardening completo ni auditoría de seguridad.
