# Modelo mínimo de eventos/componentes (web) — v0

Estado: puente formal mínimo (Punto 2 gate framework).

## Modelo (puente formal)
- **BASILISCO**: lógica pura. Funciones reciben estado/entrada y retornan texto/resultado.
- **JS (runtime web)**: posee DOM, escucha eventos, mantiene estado de UI y llama a BASILISCO por ABI (`invocar_funcion_con_args_async`).
- **No** hay callbacks DOM dentro de BASILISCO (limitación actual). Los eventos se registran en JS y se despachan a funciones BASILISCO.

## Contrato de componente mínimo
Un componente/app se define con:
- `source`: código BASILISCO.
- `state`: estado JS inicial.
- `render(state) -> texto`: función BASILISCO que devuelve HTML/texto de vista.
- `actions`: mapa `nombreAccion -> (state, payload) => newState` (JS) o acción que llama a BASILISCO.
- bindings: elementos con `data-bsk-action="accion"` y opcional `data-bsk-payload`.

## Flujo
1. JS renderiza llamando `render(state)` en BASILISCO.
2. JS conecta eventos DOM (`click`, `input`) a acciones.
3. Acción actualiza estado (y puede llamar función BASILISCO).
4. JS vuelve a renderizar.

## Límite
- Sin reactividad automática dentro de BASILISCO.
- Sin virtual DOM; re-render simple.
- Sin async dentro de VM (fetch async se hace en JS y se pasa a BASILISCO).
