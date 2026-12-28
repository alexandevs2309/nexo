# ABI Web v1 (BASILISCO wasm-web) — contrato

Estado: **CONGELADA (v1)**. Feature: `wasm-web`.

Regla de compatibilidad: no romper nombres, parámetros ni forma del JSON en v1. Cualquier cambio incompatible requiere nueva versión (v2) y nota de migración.

## Funciones exportadas (JS)
- `version() -> string`
- `ejecutar_fuente(codigo: string) -> string(JSON)`
- `invocar_funcion(codigo: string, nombre: string) -> string(JSON)`
- `invocar_funcion_con_args(codigo: string, nombre: string, args_json: string) -> string(JSON)`
- Async (Promise, mismo JSON): `ejecutar_fuente_async`, `invocar_funcion_async`, `invocar_funcion_con_args_async`

## Entrada
- `codigo`: fuente BASILISCO completa.
- `nombre`: nombre de función a invocar.
- `args_json`: arreglo JSON de argumentos simples. Soportado: `null`, boolean, number, string, array. Objeto JSON no soportado como argumento directo.

## Salida (JSON string)
Éxito:
```json
{"ok":true,"salida":"...","resultado":"...","resultado_tipo":"entero|real|logico|texto|lista|nulo|..."}
```
Error:
```json
{"ok":false,"salida":"...","error":"..."}
```

Reglas:
- `ok`: boolean.
- `salida`: texto capturado de `mostrar`/`mostrar_sin_salto`.
- `resultado`: representación textual del valor retornado por la función (o `nulo`).
- `resultado_tipo`: nombre de tipo BASILISCO del valor retornado.
- `error`: mensaje de error (lexer/parser/semántico/runtime).
- `salida` puede contener texto aunque haya error.

## Límites
- Ejecución síncrona dentro del runtime (no suspende VM).
- Sin fetch async dentro de BASILISCO (ver decisión en wasm-host-imports).
- API de host (`web_*`) disponible solo en wasm32+wasm-web.
