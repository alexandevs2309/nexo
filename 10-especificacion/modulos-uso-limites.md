# Módulos (`usar`/`importar`) — uso y límites (Bloque 1)

## Soporte confirmado (nativo)
- `usar "archivo.bsk" como alias` + `alias.funcion()` funciona (VM/CLI).
- `importar "archivo.bsk" como alias` + `alias_funcion()` funciona (VM/CLI).
- Ejemplo real: `prototipo/plantillas/backend-api/` (`app.bsk` importa `util_http.bsk`).

## Forma recomendada (reusable)
- Poner helpers en archivo `.bsk` con `publico funcion`.
- Importar con `usar "util_http.bsk" como http`.

## Límites actuales
- En web/wasm (navegador) no hay FS para cargar módulos por ruta en runtime: usar patrón de empaquetado (concatenar/copiar código) o bundling en build.
- La ergonomía de paquetes/distribución sigue experimental.
- Evitar asumir soporte completo de módulos en todos los entornos hasta más pruebas de paridad.

## Regla
- Backend nativo: preferir `usar` + módulo reusable.
- Frontend web: patrón empaquetado/bundling (hasta definir cargador).
