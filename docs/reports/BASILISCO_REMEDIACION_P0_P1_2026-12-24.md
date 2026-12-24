# BASILISCO — Remediación P0/P1 (estado local 2026-12-24)

**Base:** rama `main`, HEAD `08319b9`, árbol local con cambios sin commitear.  
**Alcance:** P0 BL-001 (`analizar`/`run`), separación de CI y distribución, coherencia de versión/documentación, y verificación de contratos P1 de concurrencia y FFI.  
**Restricciones respetadas:** sin commits/push/tags/releases/deploys; sin inicio de Fase 16; `DEVELOPMENT_STATE.md` y `.github/workflows/ci-multiplataforma.yml` intactos; sin cambios de comportamiento de concurrencia ni de FFI.

## 1. BL-001 — coherencia `analizar` / `run`

### Implementación local

- `prototipo/src/semantico.rs`
  - `modo_estricto_analizar` activa chequeos que solo son válidos en la ruta `analizar` (p. ej. división/módulo por cero literal), sin alterar el pipeline compartido de `run`.
  - `validar_builtin_basico` valida de forma conservadora aridad y tipos de builtins con firma clara:
    - texto: `mayusculas`, `minusculas`, `recortar`, `empieza_con`, `termina_con`, `reemplazar`, `subcadena`, `dividir`, `unir`, `a_entero`, `a_decimal`, `a_real`, `texto`, `posicion`;
    - colecciones: `longitud`, `es_vacio`, `contiene`, `contar`, `map`, `filtrar`, `reducir`, `agregar`, `eliminar`, `invertir`, `ordenar`;
    - matemáticas/fechas: `abs`, `max`, `min`, `raiz`, `potencia`, `piso`, `techo`, `redondear`, `ahora`, `fecha_actual`, `formatear_fecha`;
    - archivos: `existe_archivo`, `leer_archivo`, `escribir_archivo`, `abrir`, `leer`, `leer_entero`, `leer_decimal`, `leer_real`, `leer_linea`, `leer_todo`, `escribir`, `escribir_linea`, `cerrar`, `fin_de_archivo`;
    - JSON/FFI/concurrencia: `json_parsear`, `json_intentar_parsear`, `json_serializar`, `json_obtener`, `cargar_ffi`, `descargar_ffi`, `llamar_ffi`, `iniciar_tarea`, `esperar_tarea`, `crear_canal`, `enviar`, `recibir`, `cerrar_canal`.
  - Los tipos `Desconocido`/nominales o formas no demostrables se mantienen permisivos para no introducir falsos positivos.
- `prototipo/src/cli.rs`
  - El comando `analizar` activa `set_modo_estricto_analizar(true)`; `run` conserva el modo normal.
- `prototipo/tests/semantico.rs`
  - Regresiones añadidas para ISS-001..005 y BL-001, incluyendo aridad/tipos inválidos de builtins, y una prueba de usos válidos sin falsos positivos.

### Evidencia de comportamiento

- Smoke local `analizar` vs `run` sobre casos de builtins (tipos/aridad inválidos y usos válidos): el analizador rechaza los casos inválidos probados y acepta los válidos; sin divergencias en el conjunto probado.
- Nota de contrato: los modos válidos de `abrir` son `"leer"`, `"escribir"` y `"agregar"`; un modo inválido como `"w"` falla en ejecución, no es una divergencia de `analizar`.

### Límites

- La matriz BL-001 es conservadora, no exhaustiva para toda la stdlib/HTTP/backends.
- Los cambios BL-001 están en el árbol local; no están integrados en HEAD ni publicados.

## 2. CI y distribución separados (P0)

### `.github/workflows/ci.yml`

- Solo validación: `build` (matriz `ubuntu-latest`, `ubuntu-24.04-arm`, `macos-latest`, `windows-latest`), `msrv` y `e2e-postgres`.
- Eliminados los trabajos de distribución/empaquetado y la referencia obsoleta a `macos-13`.
- Concurrencia explícita por PR/ref con `cancel-in-progress: true`, independiente de distribución.
- Permisos de solo lectura (`contents: read`) y timeouts por job.

### `.github/workflows/release-artifacts.yml`

- Triggers: `workflow_dispatch`, tags `v*` y push a `main`.
- Concurrencia propia con `cancel-in-progress: false` para no cancelar publicaciones/artefactos en curso.
- Jobs: `dist-unix` (Linux ARM64, macOS ARM64, macOS x64 con `macos-15-intel`), `dist-linux-x64` y `dist-windows-x64`.
- Permisos de solo lectura a nivel workflow; solo `dist-unix` recibe `contents: write` para subida a GitHub Release.
- La subida a GitHub Release queda condicionada a tag `v*` o `inputs.upload_release == 'true'`; un push normal a `main` solo genera artefactos de workflow.
- MSI se mantiene como preview no certificante.

### Validación y estado

- Parseo YAML correcto de `ci.yml`, `release-artifacts.yml` y `ci-multiplataforma.yml` mediante PyYAML.
- `ci-multiplataforma.yml` no fue modificado.
- `actionlint` no está instalado en el entorno.
- **No ejecutado ni certificado en GitHub Actions** tras estos cambios; se requiere autorización para push/dispatch.

## 3. Versión y documentación (P0, estado)

- `prototipo/Cargo.toml` declara `0.8.1`; el release/tag `v0.8.1` existe y HEAD `08319b9` es posterior al tag.
- `README.md` (ya modificado localmente antes de esta pasada) distingue versión del manifiesto `0.8.1` de la publicación histórica `0.8.0`; no se tocó en esta pasada.
- `DEVELOPMENT_STATE.md` no se modificó; conserva el registro histórico de la publicación `0.8.0`. Cualquier alineación adicional requiere autorización explícita.

## 4. Contratos P1 verificados

### Concurrencia

Referencias formales: `10-especificacion/concurrencia-fase-10.md` y `10-especificacion/concurrencia.md`.

- **Garantías actuales:** tareas con `iniciar_tarea`/`esperar_tarea` (join por tarea), canales FIFO en memoria, cierre con desbloqueo, drenaje previo al error de cierre, aislamiento de contexto por ejecución y herencia en tareas hijas, paridad TW↔VM en el subconjunto cubierto.
- **Límites explícitos:** sin cancelación, sin timeout, sin `select`, sin backpressure (buffer no acotado), sin join global al terminar `main`; tareas bloqueadas o largas pueden dejar hilos vivos hasta el fin del proceso; estado compartido con `Arc` interior no está endurecido para mutación concurrente.
- **Evidencia local:** `cargo test --test concurrencia_fase10` → 26 passed, 0 failed.

### FFI

Referencia formal: `10-especificacion/ffi-abi.md`.

- **Alcance:** ABI C vía `libloading` + `libffi`; argumentos `entero`/`real`/`decimal`/`texto`; retornos escalares, `texto` y `nulo`; errores E1070–E1082.
- **Seguridad/riesgo:** no es sandbox; código nativo erróneo o malicioso puede causar UB, corrupción de memoria o abortar el proceso; no hay validación de la firma C real; retorno `texto` se copia sin liberar el puntero; UTF-8 inválido se sustituye con `to_string_lossy()`; registro de bibliotecas global por proceso; `Arc<Library>` mantiene la biblioteca viva durante una llamada.
- **No soportado:** callbacks C→BASILISCO, structs, variádicos, punteros opacos, buffers/raw pointers y aislamiento por contexto. Plataforma verificada Linux x86_64; otros targets no certificados.
- **Evidencia local:** `cargo test --test ffi` → 30 passed, 0 failed.

## 5. Validaciones ejecutadas (2026-12-24, local)

| Comando | Resultado |
|---|---|
| `cargo fmt --check` (`prototipo/`) | PASS |
| `cargo clippy --all-targets --all-features -- -D warnings` (`prototipo/`) | PASS |
| `cargo test --workspace --no-fail-fast` (`prototipo/`) | PASS; sin `FAILED`; ignorados esperados (p. ej. `registry_integration` dependiente de PostgreSQL) |
| `cargo test --test semantico` | 122 passed, 0 failed |
| `cargo test --test cli` | 54 passed, 0 failed |
| `cargo test --test concurrencia_fase10` | 26 passed, 0 failed |
| `cargo test --test ffi` | 30 passed, 0 failed |
| Parseo YAML de workflows | PASS |

## 6. Pendiente de autorización humana

1. Push/ejecución real de workflows en GitHub para certificar CI y distribución (no reclamado en este informe).
2. Decisión sobre alineación de versión/documentación en archivos protegidos (`README.md`/`DEVELOPMENT_STATE.md` según corresponda).
3. Cualquier cambio de comportamiento en concurrencia (cancelación/timeout/join global) o FFI (sandbox/ABI/firma) requiere diseño y autorización específicos.
4. Integración/commit de los cambios locales BL-001 y de los informes asociados cuando se autorice.
