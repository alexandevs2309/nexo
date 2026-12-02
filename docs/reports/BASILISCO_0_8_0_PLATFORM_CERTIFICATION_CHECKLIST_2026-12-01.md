# BASILISCO 0.8.0 — Checklist de certificación por plataforma

> **Fecha:** 2026-12-01  
> **Estado:** BORRADOR operativo. No certifica plataformas.  
> **Regla:** *CI build PASS* no equivale a *certificación de distribución*. Una plataforma solo se anuncia como certificada con evidencia reproducible en esa plataforma.

## 1. Niveles de evidencia

| Nivel | Significado | Se puede anunciar |
|---|---|---|
| **N0 - Sin evidencia** | No probado | “No certificado / pendiente de certificación” |
| **N1 - CI build/test** | Compila y tests pasan en CI | “CI verde en plataforma X (no certificación de distribución)” |
| **N2 - Smoke binario** | Binario generado ejecuta `--version`, `--help`, caso simple | “Smoke verificado en X” |
| **N3 - Instalación limpia certificada** | Instalación sin Rust/Cargo, smoke funcional, artefacto reproducible | “Certificado para distribución inicial en X” |

Para claim público fuerte, exigir **N3**.

## 2. Checklist por plataforma

### Linux x86_64 (objetivo: N3)

- [ ] Build release: `cargo build --release --bin basilisco --bin bsk` (o binario principal según packaging).
- [ ] Test: `cargo test --workspace --locked` (o evidencia CI equivalente).
- [ ] Empaquetado: tarball/artefacto con binarios + install script + checksums.
- [ ] Instalación limpia: máquina/contenedor sin Rust/Cargo en PATH.
- [ ] Smoke: `basilisco --version`, `bsk --version`, `bsk --help`, `bsk run hola.bsk`, `bsk check`, `bsk fmt` en caso simple.
- [ ] Verificar dependencias dinámicas (`ldd` o equivalente) y documentarlas.
- [ ] Registrar artefacto: nombre, SHA256, fecha, commit/tag, entorno.
- [ ] Resultado: PASS/FAIL con log.

### Linux ARM64

- [ ] Runner/VM ARM64 real (no emulación como única evidencia para N3, salvo decisión explícita).
- [ ] Mismos pasos que Linux x86_64.
- [ ] Documentar si es nativo o emulado.

### macOS x86_64 (Intel)

- [ ] Runner macOS Intel real.
- [ ] Build release + tests.
- [ ] Empaquetado (`.tar.gz`/`.pkg` solo si verificado).
- [ ] Instalación limpia sin Rust/Cargo.
- [ ] Smoke CLI.
- [ ] Verificar Gatekeeper/firma/notarización si se distribuye fuera de cargo (si aplica; si no, declarar no firmado/notarizado).
- [ ] Evidencia N3.

### macOS ARM64 (Apple Silicon)

- [ ] Runner Apple Silicon real.
- [ ] Mismos pasos que macOS x86_64.
- [ ] Confirmar binario arm64 (`file`/`lipo`/`uname -m`).

### Windows x86_64

- [ ] Runner Windows x86_64 real.
- [ ] Build release + tests.
- [ ] Empaquetado (`.zip`/installer solo si verificado).
- [ ] Instalación limpia sin Rust/Cargo.
- [ ] Smoke en PowerShell/CMD: `basilisco.exe --version`, `bsk.exe --version`, `bsk run hola.bsk`.
- [ ] Verificar PATH/install script.
- [ ] Evidencia N3.

## 3. Evidencia mínima a guardar por plataforma

- Commit/tag candidato.
- Fecha y entorno (OS, arch, runner/VM, versión).
- Comandos ejecutados.
- Logs/salida resumida.
- SHA256 del artefacto.
- Resultado PASS/FAIL.
- Limitaciones observadas.

## 4. Texto seguro de claims (para README/release)

### Conservador (recomendado ahora)

> **Plataformas:** certificación inicial documentada para Linux x86_64. Windows x86_64, macOS (Intel/Apple Silicon) y Linux ARM64 están pendientes de certificación y no deben asumirse como soportadas para distribución binaria 0.8.0.

### Si se logra N3 en otra plataforma

> **Plataformas certificadas (0.8.0):** Linux x86_64, <otra>. Otras plataformas: pendientes de certificación.

### Lo que NO decir

- “Soporta Windows/macOS/ARM64” sin evidencia N3.
- “CI verde” como sinónimo de “certificado para usuarios finales”.
- “Instalador disponible” si no existe artefacto verificado.

## 5. Cierre del bloqueante multiplataforma

El bloqueante se cierra cuando:
- [ ] Cada plataforma tiene nivel N0-N3 explícito.
- [ ] Claims públicos coinciden con el nivel real.
- [ ] Evidencia guardada para plataformas N3.
- [ ] Plataformas no certificadas quedan claramente marcadas.
