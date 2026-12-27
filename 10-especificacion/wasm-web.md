# WASM Web / Host (REC-02+)

Estado: base implementada (REC-02 spike + hardening REC-03). No es Fase 16 ni certificación de estabilidad.

> Gate activo: no avanzar a framework hasta cerrar `10-especificacion/wasm-gate-framework.md`.

## Dos caminos WASM (no confundir)

- **A) WASM codegen (AOT, experimental)**: `backend_wasm.rs` genera Rust desde MIR y compila a `wasm32-unknown-unknown` (subconjunto entero/lógico, export C). Backend de compilación.
- **B) Runtime BASILISCO en wasm32 (este documento)**: la lib `basilisco` compila a `wasm32` y puede ejecutarse en browser/Node mediante `wasm-bindgen` (feature `wasm-web`).

## API JS (feature `wasm-web`, target `wasm32`)

Build:
```bash
cd prototipo
wasm-pack build --target web --out-dir web/pkg -- --features wasm-web
```

API:
- `version() -> string`
- `ejecutar_fuente(codigo: string) -> string` (JSON) — ejecuta `main()`
- `invocar_funcion(codigo: string, nombre: string) -> string` (JSON) — invoca función sin args
- `invocar_funcion_con_args(codigo: string, nombre: string, args_json: string) -> string` (JSON) — args JSON simples (`[1,"hola",true,null]`)
- Versiones async (Promise, misma respuesta JSON): `ejecutar_fuente_async`, `invocar_funcion_async`, `invocar_funcion_con_args_async`
- Contrato ABI v1: `10-especificacion/wasm-abi-web-v1.md` (incluye `resultado_tipo`)
  - ok: `{"ok":true,"salida":"...","resultado":"..."}`
  - error: `{"ok":false,"salida":"...","error":"..."}`

`mostrar`/`mostrar_sin_salto` capturan salida en el resultado (no dependen de stdout host).

## Matriz de capacidades (runtime wasm32)

| Capacidad | Estado wasm32 | Nota |
|---|---|---|
| Lexer/Parser/Semántico/HIR/MIR/VM | Soportado | Núcleo de ejecución |
| `mostrar` / `mostrar_sin_salto` | Soportado | Capturado en salida |
| Matemática/texto/listas/diccionarios/json | Soportado (núcleo puro) | Según soporte existente |
| FS (`leer_archivo`, `escribir_archivo`, `existe_archivo`, `abrir`, `leer_linea`, etc.) | No soportado | Error tipado `NoSoportado` (E*) |
| stdin (`leer`, `leer_entero`, `leer_decimal`, `leer_real`) | No soportado | Error tipado `NoSoportado` |
| Tiempo (`ahora`, `fecha_actual`) | No soportado (temporal) | Requiere host import/feature JS; `formatear_fecha` puro puede mantenerse |
| FFI C (`cargar_ffi`, `llamar_ffi`, `descargar_ffi`) | No soportado | `CausaFfi::NoSoportadoEnBackend` (E1099) |
| Tareas/hilos (`iniciar_tarea`, `esperar_tarea`, `esperar_todas_tareas`) | No soportado | Sin hilos OS en wasm32 |
| Canales | Estructura en memoria; sin modelo web | Sin integración event loop/workers |
| HTTP server / TLS server | No soportado | Host-only |
| Red cliente (`http_*`) | No soportado (actual) | Candidato a host import `fetch` |
| DOM/eventos/storage | No soportado (actual) | Requiere host imports (REC-05) |

## Límites actuales
- Sin sandbox FFI en host nativo (limitación conocida).
- Sin binding DOM/framework; solo ejecución de código fuente.
- ABI JS mínima e inestable (spike).
- Sin job CI dedicado a smoke wasm-pack/navegador (solo build wasm32 target en CI).
