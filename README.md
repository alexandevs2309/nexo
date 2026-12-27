# BASILISCO

**Estado del código:** el manifiesto `prototipo/Cargo.toml` declara la versión `0.8.2`. Existe tag y GitHub release `v0.8.2`; crates.io publica `0.8.2` como versión por defecto (verificado vía API de crates.io). Verifica siempre el estado de publicación/certificación antes de anunciar disponibilidad por plataforma o canal. La implementación en Rust de `prototipo/` incluye lexer, parser, evaluador/Tree-Walk, HIR/MIR, VM, optimizador, formateador, CLI, módulos/proyectos y gestión de dependencias. La ejecución normal utiliza la VM (MIR) por defecto, con fallback al Tree-Walk (`--motor=arbol`). `analizar` integra validaciones léxicas, sintácticas y el análisis semántico disponible. Incluye backends experimentales nativo/WASM con cobertura limitada. El código se distribuye bajo Apache License 2.0 conforme a `LICENSE`. **Nexo** queda como nombre histórico; la identidad del lenguaje es **BASILISCO**.

> BASILISCO es un **lenguaje y toolchain en desarrollo (0.x)**. No es un prototipo desechable ni un producto 1.x estable: tiene releases públicas y piezas implementadas, pero también cobertura, certificación y garantías limitadas por versión/área.

## Propósito
Preparar una base extensa para desarrollar BASILISCO como lenguaje multipropósito, con una experiencia de programación orientada al español, rigor técnico, interoperabilidad y evolución gradual.

## Sitio oficial y recursos

- **Web oficial:** [https://basilisco.lat/](https://basilisco.lat/) — documentación, ejemplos, estado del proyecto e instaladores.
- **Documentación:** [https://basilisco.lat/docs/intro/](https://basilisco.lat/docs/intro/) · **Ruta de aprendizaje:** [https://basilisco.lat/learn/intro](https://basilisco.lat/learn/intro)
- **Playground (ejecución real con `bsk` 0.8.1):** [https://basilisco.lat/playground](https://basilisco.lat/playground)
- **Descargas e instaladores:** [https://basilisco.lat/install/](https://basilisco.lat/install/) — `curl -fsSL https://basilisco.lat/get-basilisco.sh | bash` (Linux/macOS), `irm https://basilisco.lat/get-basilisco.ps1 | iex` (Windows).
- **Crate:** [https://crates.io/crates/basilisco](https://crates.io/crates/basilisco) · **Documentación del crate:** [https://docs.rs/basilisco](https://docs.rs/basilisco)

> BASILISCO es un proyecto independiente de *Basilisk C* y de *Basilisk (BSK)*.

## Licencia
El código de BASILISCO se distribuye bajo **Apache-2.0**. Consulta el archivo [LICENSE](LICENSE) y [ADR-0016](00-gobernanza/adr/ADR-0016-licencia-apache-2.0.md). La licencia no concede derechos de uso de la marca BASILISCO.

## Implementación actual (`prototipo/`)
- **Validación:** ejecutar `cargo test` y `cargo clippy --all-targets -- -D warnings`.
- **Ejecutar las pruebas y la demo:** `cd prototipo && cargo test && cargo run -- demo`
- **Ejecutar un archivo:** desde `prototipo/`, `cargo run -- run examples/tutorial_inicio.bsk`.
- **CLI actual:** los binarios `basilisco` y `bsk` comparten el punto de entrada. El contrato público soportado es CLI-first (0.x); ambos ofrecen `--help` y `--version`.
- **Extensiones actuales:** `.bsk` es canónica; `.nexo` se acepta como legado; `.nx` no está soportada.
- **Migración aprobada, aún no implementada:** `.bs` será la extensión canónica y `bsk` el comando principal documentado. `.bsk` y `.nexo` deben conservarse durante una transición compatible. Ver [plan de migración](08-plan/migracion-convenciones-basilisco.md).
- **Tutorial verificable:** [prototipo/tutorial/01-primer-programa.md](prototipo/tutorial/01-primer-programa.md).
- **Ejemplos ejecutables actuales:** `prototipo/examples/*.bsk`. La migración a `.bs` no se considera terminada hasta actualizar resolución, imports, formateador, fixtures, ejemplos y pruebas.
- **Perfil v0.4:** [perfil de conformidad](10-especificacion/perfil-de-conformidad-v0.4.md) aprobado como contrato acotado por [ADR-0015](00-gobernanza/adr/ADR-0015-aprobacion-perfil-v0.4.md) sobre un subconjunto verificable. **Verificación sobre el candidato `0.8.2` (`e521ed1`):** las 9 suites de aceptación del §9 del perfil pasan en Linux x86_64 con Rust 1.100.1 (`cargo test --test conformidad --test conformidad_control --test variables --test control_flujo --test conformidad_funciones --test conformidad_texto --test conformidad_arreglos_listas --test cli --test tutorial`: **239 passed, 0 failed**). Esta evidencia cubre las suites nombradas, no declara estabilidad del lenguaje completo ni autoriza por sí sola la publicación; la matriz multiplataforma se verifica en CI.
- **Gobernanza:** documentos y decisiones en `00-gobernanza/`, validación en `07-validacion/` y especificación en `10-especificacion/`.

## Regla fundamental
Completo no significa fingir que todo está decidido. Las decisiones firmes se registran como aprobadas; las cuestiones abiertas incluyen opciones, criterios, riesgos, pruebas y condiciones de cierre. Ninguna tecnología queda aprobada solo por aparecer en estos documentos.

## Cobertura
Visión y requisitos; sintaxis y gramática; semántica; tipos; memoria; funciones y módulos; errores; concurrencia; entrada/salida; versiones; modelos de ejecución; plataformas; seguridad; calidad; CLI; paquetes; IDE; interoperabilidad; documentación; pruebas; riesgos y hoja de ruta. **Especificaciones:** BASILISCO Core 0.3 sigue siendo una propuesta inicial; el perfil v0.4 está aprobado para un subconjunto y no define el lenguaje completo.

## Estados
- Aprobado: decisión explícitamente aceptada.
- Propuesto: dirección de diseño aún revisable.
- Pendiente: requiere evidencia o decisión.
- Exploratorio: posibilidad futura, no compromiso.

## Estado comprobado y limitaciones
- El comando `analizar` integra el análisis semántico existente; no debe interpretarse como garantía de que todas las reglas de tipos y nombres del lenguaje estén cubiertas. La cobertura debe cerrarse con pruebas positivas y negativas.
- Los módulos locales y proyectos funcionan en la implementación actual, pero su semántica y sus garantías siguen evolucionando en 0.x.
- El gestor resuelve dependencias locales desde rutas configuradas, `paquetes/` o `vendor/` y genera `basilisco.lock`. El comando `instalar-remoto` descarga paquetes desde un registro remoto verificando firma Ed25519 y SHA-256. La revisión del código detectó dos parsers manuales distintos para `basilisco.toml`, ambos limitados a subconjuntos diferentes; hasta unificar el esquema y usar un parser TOML conforme, no debe afirmarse compatibilidad completa con TOML. **Registro remoto R6:** implementado y verificado (servidor Axum/SQLx, auth, namespaces, BPK, Ed25519); ver `prototipo/README-registry.md` y `10-especificacion/registro-de-brechas.md`.
- **Concurrencia (Fase 10, READY FOR HUMAN REVIEW):** tareas (`iniciar_tarea`, `esperar_tarea`) y canales FIFO (`crear_canal`, `enviar`, `recibir`, `cerrar_canal`) con paridad TW↔VM en el subconjunto soportado, cierre idempotente, drenado antes de cierre vacío, errores tipados normalizados y aislamiento por contexto de ejecución. Con cancelación cooperativa (`cancelar_tarea`, solo marca), timeout opcional en `recibir` y join explícito (`esperar_todas_tareas`) desde Fase 10.1 (sin cancelación forzosa ni join global implícito); sin canales acotados configurables ni select/multiplexación; ver `10-especificacion/concurrencia-fase-10.md`.
- La biblioteca estándar es pequeña: incluye operaciones de texto y E/S básica. **FFI (Fase 11, READY FOR HUMAN REVIEW):** puente ABI C verificado en TW/VM (`cargar_ffi`/`llamar_ffi`/`descargar_ffi`, tipos escalares/texto, errores E1070-E1082, paridad TW↔VM). Backend nativo/WASM: rechazo explícito BAS-7124. Límites: sin callbacks, structs, variádicos, punteros opacos, buffers raw, sandbox. Ver `10-especificacion/ffi-abi.md`.
- **Tooling Fase 13 (evidencia en repo, no cerrado por este README):** LSP (`basilisco lsp`), DAP/VM Debug (`basilisco dap`), REPL persistente, formateador, CLI y extensión VS Code (`editors/vscode-basilisco`, identificador `alexandevs.basilisco`, versión 0.4.0 publicada en Marketplace, verificada vía API). Capacidades y limitaciones deben leerse en el expediente de cierre y documentación técnica; no declarar publicación ni paridad no verificada.
- **IR y VM (implementadas)**: la toolchain incluye HIR/MIR con CFG y verificador, una máquina virtual (VM) con límites de pasos/profundidad, un optimizador básico, y backends experimentales nativo (Rust) y WASM. El motor por defecto es la VM; el Tree-Walk sigue disponible como fallback (`--motor=arbol`). Los backends nativo/WASM son **experimentales** y tienen cobertura limitada; no asumas paridad completa con VM/TW.
- **WASM — dos caminos distintos (no confundir):**
  - **A) WASM codegen (AOT, experimental):** `backend_wasm.rs` genera Rust desde MIR y lo compila a `wasm32-unknown-unknown` (subconjunto entero/lógico, export C). Es un backend de compilación, no un runtime web.
  - **B) Runtime BASILISCO compilado a `wasm32` (base web/host):** la lib `basilisco` compila a `target wasm32-unknown-unknown` (`cargo build --target wasm32-unknown-unknown -p basilisco`). En este target, FFI C y tareas/hilos OS y servidor HTTP/FS no-portable se rechazan con error tipado/controlado (sin panic). No hay todavía bindings JS/DOM/npm; ese es el camino para web/framework.

Los ejemplos ejecutables actuales están en `prototipo/examples/*.bsk`; los de `ejemplos/` son conceptuales. Consulta el [registro de brechas](10-especificacion/registro-de-brechas.md) y el [plan de migración de convenciones](08-plan/migracion-convenciones-basilisco.md) para prioridades, estado y criterios de aceptación.

## Estado de publicación
- **Versión del manifiesto:** `prototipo/Cargo.toml` declara `0.8.2`.
- **Publicación:** crates.io publica `0.8.2` como versión por defecto (verificado vía API de crates.io, 2026-12-27); GitHub tiene release `v0.8.2` publicada (tag `v0.8.2`, 14 assets). Verifica siempre assets, checksums y notas de la release antes de anunciar canales de instalación.
- **Distribución:** la release `v0.8.2` incluye assets para Linux x86_64/ARM64 (`.deb`/`.tar.gz`), macOS ARM64/x64 (`.tar.gz`) y Windows x86_64 (MSI). La instalación limpia verificada se limita a Linux x86_64; no se declara certificación multiplataforma ni MSI. Instalar desde fuente/crates.io requiere Rust.
- **Gobernanza/estado de fases:** la fuente autoritativa es `DEVELOPMENT_STATE.md` (no modificar sin decisión explícita). Consulte también `ROADMAP_MASTER.md` y `docs/reports/` para evidencia y estado real.
