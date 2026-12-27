# Límites Web v1 (async, estado, render)

Estado: propuesta para cierre de Punto 4 (gate framework).

## 1) Async
- **Dentro de BASILISCO (VM/runtime):** ejecución síncrona. No hay `await` dentro del lenguaje.
- **En la frontera JS:** la API web ofrece versiones async (`*_async`) que devuelven Promise.
- **Fetch:** recomendado hacer fetch async en JS y pasar resultado a BASILISCO (`invocar_funcion_con_args_async`). `web_fetch_texto` sync existe como utilidad simple, pero puede congelar UI.
- **No soportado ahora:** suspender VM para esperar Promises.

## 2) Estado
- El estado de UI vive en **JS** (objeto `state`).
- BASILISCO recibe estado como datos (JSON/texto/args simples) y devuelve resultado.
- No hay estado reactivo automático dentro de BASILISCO.
- Mutación de UI/DOM desde BASILISCO solo por host imports explícitos (`web_dom_*`), sin modelo de reactividad.

## 3) Render
- Render recomendado: función BASILISCO pura `render(estado_json) -> texto/html`.
- JS aplica el HTML al DOM (`innerHTML`) y re-enlaza eventos.
- Sin virtual DOM, sin diff fino, sin scheduler.
- Re-render es completo por componente/app (simple, predecible).

## 4) Errores y capacidades
- Errores ABI: JSON con `ok:false` + `error` + `salida`.
- Capacidades host (`web_*`) son explícitas y limitadas; en host normal devuelven `NoSoportado` controlado.
- Sin FFI C en wasm.

## 5) Qué se considera “frágil” (evitar)
- No asumir async dentro de BASILISCO.
- No asumir que fetch sync sirve para todo (CORS/bloqueo UI).
- No meter lógica de eventos dentro de BASILISCO; JS despacha, BASILISCO calcula.
- No usar este modelo como framework completo todavía; es base experimental.

## Demos que respetan estos límites
- `prototipo/web/demo-fetch-async.html` (async en JS, proceso en BASILISCO)
- `prototipo/web/componentes-demo.html` (estado JS, render BASILISCO, eventos JS)
- `prototipo/web/app.html` (invocación simple)
