# BASILISCO 0.8.0 — Propuesta de alcance de release (higiene)

> **Fecha:** 2026-12-01  
> **Estado:** PROPUESTA para revisión humana. No es commit, no es publicación.  
> **Regla:** no incluir cambios ajenos/no revisados. Copia limpia antes de tag/publish.

## 1. Objetivo

Definir un candidato 0.8.0 limpio: solo cambios entendidos, validados y autorizados.

## 2. Clasificación propuesta

### INCLUIR (candidato 0.8.0 core) — tras revisión humana

| Ruta | Motivo | Revisión requerida |
|---|---|---|
| `prototipo/Cargo.toml` | versión/metadata/MSRV/deps | confirmar bump 0.8.0, rust-version, deps, bins |
| `prototipo/Cargo.lock` | coherencia lock | regenerar en copia limpia |
| `prototipo/README.md` | claims/instalación/limitaciones | verificar claims seguros |
| `prototipo/src/cli.rs` | CLI/self-update/registry/contrato | revisión seguridad/UX/contrato |
| `prototipo/src/evaluador.rs` | runtime/semántica | regresión |
| `prototipo/src/paquetes.rs` | manifiesto/paquetes | compatibilidad/formato |
| `prototipo/src/proyecto.rs` | proyecto/manifiesto | compatibilidad |
| `prototipo/src/semantico.rs` | semántica | regresión |
| `prototipo/tests/bpk.rs` | cobertura BPK | ejecutar |
| `prototipo/tests/cli.rs` | cobertura CLI | ejecutar |
| `prototipo/tests/proyectos.rs` | cobertura proyectos | ejecutar |
| `prototipo/tests/manifiesto_unificado.rs` | contrato manifiesto | ejecutar |
| `prototipo/tests/self_update_e2e.rs` | self-update E2E | ejecutar |
| `prototipo/tests/vm_debug_control.rs` | fix clippy/assertion | confirmar intención (cambio hecho en sesión actual) |
| `prototipo/tests/_tmp_dbg_sols.rs` (D) | eliminar junk | confirmar |

### INCLUIR CON CAUTELA (revisar alcance)

| Ruta | Motivo | Riesgo |
|---|---|---|
| `.github/workflows/ci.yml` | CI/dist/MSRV | ya modificado; validar jobs, claims, costos |
| `scripts/install.sh`, `scripts/package-linux-x64.sh`, `scripts/test-install-clean-linux.sh`, `scripts/test-registry-integration.sh` | dist/install/e2e | revisar seguridad/shell/portabilidad |
| `docs/PROJECT_SYSTEM.md`, `docs/TEMPLATE_SYSTEM.md` | contratos de proyecto/template | alinear con código real |
| `prototipo/tests/registry_cli_e2e.rs` | e2e registry | puede requerir infra/ignore |
| `editors/vscode-basilisco/test/suite/e2e.test.js` | tooling editor | puede ser fuera de alcance 0.8.0 core |

### NO INCLUIR EN RELEASE 0.8.0 (separar)

| Ruta | Motivo |
|---|---|
| `commercium/` | validación local, no producto release |
| `dist/` | artefactos locales |
| `docs/reports/BASILISCO_0_8_0_*`, `CRATES_IO_0_8_0_READINESS.md`, etc. | evidencia interna; decidir si van a repo docs, no al crate |
| `docs/reports/BASILISCO_ECOSYSTEM_FORENSIC_AUDIT.md` etc. | auditorías internas; revisar por separado |

### REQUIERE DECISIÓN HUMANA EXPLÍCITA (gobernanza protegida)

| Ruta | Motivo |
|---|---|
| `DEVELOPMENT_STATE.md` | protegida por gobernanza; no modificar sin instrucción explícita |
| `ROADMAP_MASTER.md` | protegida por gobernanza; no modificar sin instrucción explícita |

## 3. Proceso recomendado (sin ejecutar automáticamente)

1. **Revisión humana** de cada archivo en INCLUIR/CAUTELA.
2. Crear rama/copia limpia desde base acordada.
3. Aplicar solo cambios aprobados.
4. En copia limpia ejecutar:

```bash
cargo fmt --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked --no-fail-fast
cargo doc --no-deps
cargo package --locked
cargo publish --dry-run --locked
```

5. Repetir MSRV 1.94 en copia limpia.
6. Verificar claims README/release/web contra evidencia.
7. Solo con autorización humana explícita: commit/tag/release/publish.

## 4. Criterio de salida

Listo para pedir autorización de release solo cuando:
- alcance aprobado,
- copia limpia verde,
- claims honestos,
- gobernanza respetada,
- sin artefactos accidentales.
