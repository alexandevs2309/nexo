# BASILISCO — Remediación P0/P1 (estado integrado 2026-12-24)

**Base:** rama `main`, commit de código `78bc43d` integrado y publicado en `origin/main`; incluye el commit documental de usuario `5a641d4` (crates.io publica 0.8.1).
**Alcance:** P0 BL-001 (`analizar`/`run`), separación de CI y distribución, coherencia de versión/documentación, y verificación de contratos P1 de concurrencia y FFI.
**Restricciones respetadas:** sin inicio de Fase 16; `ci-multiplataforma.yml` intacto; sin cambios de comportamiento de concurrencia ni de FFI; push/dispatch, alineación documental y commit ejecutados con autorización humana explícita.

## 1. BL-001 — coherencia `analizar` / `run`

### Implementación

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
- Los cambios BL-001 están integrados en `78bc43d` y publicados en `origin/main`.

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

### Validación y estado en GitHub Actions

- Parseo YAML correcto de `ci.yml`, `release-artifacts.yml` y `ci-multiplataforma.yml` mediante PyYAML.
- `ci-multiplataforma.yml` no fue modificado.
- `actionlint` no está instalado en el entorno.
- **Build Release Artifacts** — run [51558281764](https://github.com/alexandevs2309/nexo/actions/runs/51558281764): **success**; 5 jobs de distribución en verde y artefactos de workflow generados. Sin subida a release (push a `main`); la release `v0.8.1` permanece con 14 assets.
- **CI Multiplataforma** — run [51558281969](https://github.com/alexandevs2309/nexo/actions/runs/51558281969): **success**; `ubuntu-latest`, `ubuntu-24.04-arm`, `windows-latest` y `macos-latest` en verde (smoke web solo en Linux; resto omitidos por condición).
- **CI** — run [51558281867](https://github.com/alexandevs2309/nexo/actions/runs/51558281867): `E2E PostgreSQL`, `MSRV 1.94 (ubuntu-latest)`, `ubuntu-latest`, `ubuntu-24.04-arm` y `windows-latest` en verde. `macos-latest` quedó **cancelled** tras tres intentos (09:43–09:58, 09:59–10:14 y 10:15–10:30 UTC) sin ejecutar ningún step, con anotación de GitHub: *"The job was not acquired by Runner of type hosted even after multiple attempts"* y aviso de capacidad de runners macOS arm64. Es un bloqueo externo de capacidad de GitHub, no un fallo de compilación/pruebas; no se reclama certificación completa del workflow `CI` en este run.

## 3. Versión y documentación (P0)

- `prototipo/Cargo.toml` declara `0.8.1`; el release/tag `v0.8.1` existe (tag `08de5bf5`, 2026-12-04, 14 assets) y crates.io publica `0.8.1` como versión por defecto desde 2026-12-24 (verificado vía API; `0.8.0` permanece como versión histórica). El commit de código `78bc43d` es posterior al tag.
- `README.md` actualizado: distingue manifiesto `0.8.1`, release GitHub `v0.8.1` y publicación en crates.io `0.8.1` por defecto (`0.8.0` histórica); aclara distribución por plataforma e instalación limpia verificada solo en Linux x86_64; no declara certificación multiplataforma ni MSI.
- `DEVELOPMENT_STATE.md` actualizado con nota de coherencia de versión 0.8.1, preservando el cierre formal de Fase 15 y sin modificar estados de fase ni autorizar Fase 16.

## 4. Contratos P1 verificados

### Concurrencia

Referencias formales: `10-especificacion/concurrencia-fase-10.md` y `10-especificacion/concurrencia.md`.

- **Garantías actuales:** tareas con `iniciar_tarea`/`esperar_tarea` (join por tarea), canales FIFO en memoria, cierre con desbloqueo, drenaje previo al error de cierre, aislamiento de contexto por ejecución y herencia en tareas hijas, paridad TW↔VM en el subconjunto cubierto.
- **Límites explícitos:** sin cancelación, sin timeout, sin `select`, sin backpressure (buffer no acotado), sin join global al terminar `main`; tareas bloqueadas o largas pueden dejar hilos vivos hasta el fin del proceso; estado compartido con `Arc` interior no está endurecido para mutación concurrente.
- **Evidencia local:** `cargo test --test concurrencia_fase10` → 26 passed, 0 failed.
- **Cambio de comportamiento:** no implementado en esta pasada; cualquier ampliación de garantías requiere diseño y autorización específicos.

### FFI

Referencia formal: `10-especificacion/ffi-abi.md`.

- **Alcance:** ABI C vía `libloading` + `libffi`; argumentos `entero`/`real`/`decimal`/`texto`; retornos escalares, `texto` y `nulo`; errores E1070–E1082.
- **Seguridad/riesgo:** no es sandbox; código nativo erróneo o malicioso puede causar UB, corrupción de memoria o abortar el proceso; no hay validación de la firma C real; retorno `texto` se copia sin liberar el puntero; UTF-8 inválido se sustituye con `to_string_lossy()`; registro de bibliotecas global por proceso; `Arc<Library>` mantiene la biblioteca viva durante una llamada.
- **No soportado:** callbacks C→BASILISCO, structs, variádicos, punteros opacos, buffers/raw pointers y aislamiento por contexto. Plataforma verificada Linux x86_64; otros targets no certificados.
- **Evidencia local:** `cargo test --test ffi` → 30 passed, 0 failed.
- **Cambio de comportamiento:** no implementado en esta pasada; sandbox/ABI/firma requieren diseño y autorización específicos.

## 5. Validaciones ejecutadas (2026-12-24)

| Comando / run | Resultado |
|---|---|
| `cargo fmt --check` (`prototipo/`) | PASS |
| `cargo clippy --all-targets --all-features -- -D warnings` (`prototipo/`) | PASS |
| `cargo test --workspace --no-fail-fast` (`prototipo/`) | PASS; sin `FAILED`; ignorados esperados (p. ej. `registry_integration` dependiente de PostgreSQL) |
| `cargo test --test semantico` | 122 passed, 0 failed |
| `cargo test --test cli` | 54 passed, 0 failed |
| `cargo test --test concurrencia_fase10` | 26 passed, 0 failed |
| `cargo test --test ffi` | 30 passed, 0 failed |
| Parseo YAML de workflows | PASS |
| GitHub Actions `Build Release Artifacts` (51558281764) | SUCCESS (5/5 jobs) |
| GitHub Actions `CI Multiplataforma` (51558281969) | SUCCESS (4/4 jobs) |
| GitHub Actions `CI` (51558281867) | 5/6 jobs SUCCESS; `macos-latest` CANCELLED por capacidad de runner GitHub en 3 intentos; workflow no totalmente certificado |

## 6. Estado de los pasos autorizados (2026-12-24)

1. **Push/ejecución real de workflows:** ejecutado con `78bc43d`. Distribución y CI Multiplataforma certificados en runs reales; `CI` parcialmente bloqueado por capacidad externa de `macos-latest` (3 intentos cancelados sin asignar runner). No se reclama certificación completa de `CI`.
2. **Alineación versión/documentación:** ejecutada en `README.md` y `DEVELOPMENT_STATE.md`; coherencia con manifiesto `0.8.1`, release `v0.8.1`, crates.io `0.8.1` por defecto (`0.8.0` histórica) y commit de código posterior al tag.
3. **Cambios de comportamiento concurrencia/FFI:** no ejecutados; se mantienen los contratos verificados y documentados. Cancelación/timeout/join global y sandbox/ABI/firma FFI requieren diseño y autorización específicos.
4. **Integración/commit de cambios locales:** ejecutada en `78bc43d` y publicada en `origin/main`; este informe se actualiza en un commit documental posterior.
