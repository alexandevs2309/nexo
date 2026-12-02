# BASILISCO 0.8.0 — Borrador de notas de release

> **Estado:** BORRADOR. No publicado. No autorizado para release/publicación.  
> **Fecha de borrador:** 2026-12-01  
> **Base:** `basilisco 0.7.0` publicada en crates.io.

## Resumen

BASILISCO 0.8.0 es una release 0.x enfocada en madurar la toolchain, la CLI, el sistema de proyectos/paquetes y el hardening operativo. Incluye cambios aditivos y posibles cambios incompatibles de API 0.x; no debe interpretarse como contrato estable 1.x.

## Destacados (candidatos, verificar antes de publicar)

- **CLI/toolchain**: consolidación de comandos y flujos (`bsk`/`basilisco`), diagnóstico, formato, chequeo, docs, test/build según capacidades vigentes.
- **Proyectos y paquetes**: manifiesto `basilisco.toml` canónico, lockfile, flujos de dependencias locales y artefactos BPK.
- **Registry**: flujos de registry verificados en entornos aislados/controlados; autenticidad fail-closed en flujos soportados.
- **Self-update**: mecanismo best-effort con verificación Ed25519, SHA-256 y anti-downgrade semver; requiere configuración explícita; no contacta servidores públicos por defecto.
- **Documentación/contratos**: actualización de README/docs y reportes de readiness/aceptación.

## Compatibilidad / SemVer (0.x)

- Bump propuesto: `0.7.0 -> 0.8.0`.
- **Política A (CLI-first, borrador):** contrato público soportado = CLI/comportamiento/formatos documentados. La API Rust del crate **no se garantiza estable** en 0.x y puede cambiar sin compatibilidad para consumidores externos.
- `cargo-semver-checks v0.51.0` ejecutado: `0 pass / 260 skip`, `Summary no semver update required`. **Resultado inconcluso/informativo** bajo Política A; no se usa como certificación de estabilidad de lib.
- Revisión manual spot-check: cambios mayormente aditivos en módulos/exportaciones públicas; se observaron adiciones de variantes/tipos en enums/estructuras públicas reexportadas (`Expresion`, `Sentencia`, `TipoSem`, etc.), lo que puede romper `match` exhaustivo externo. Se comunica, pero no se garantiza compatibilidad de lib Rust.

## Requisitos y plataformas

- **Rust para compilar desde fuente**: `>= 1.94` (`rust-version` declarada). No certificada por matriz CI.
- **Distribución binaria usuario final**: meta sin Rust/Cargo; certificación inicial documentada **solo Linux x86_64**.
- **No certificadas**: Windows x86_64, macOS Intel/ARM64, Linux ARM64. No anunciar como soportadas/certificadas.

## Limitaciones conocidas (deben aparecer en release)

- Registry remoto **no evidenciado como servicio público productivo** por defecto; verificado en aislamiento.
- `bsk self-update` es **best-effort**: no garantiza recuperación ante corte/interrupción externa; requiere configuración explícita.
- `instalar-remoto` no integra lock/grafo de dependencias del proyecto.
- API pública 0.x en evolución.
- Pruebas E2E de registry aisladas requieren Docker/PostgreSQL y están marcadas `#[ignore]`.

## Validación (referencia, no reejecutada íntegramente en este borrador)

Ver `docs/reports/CRATES_IO_0_8_0_READINESS.md`, `docs/reports/BASILISCO_0_8_0_ACCEPTANCE_AUDIT.md`, `docs/reports/BASILISCO_0_8_0_READINESS_STATUS_2026-12-01.md`.

## Checklist antes de publicar (autorización humana requerida)

- [ ] Revisión humana de diff API/CLI y changelog final.
- [ ] Decisión de claims MSRV/multiplataforma.
- [ ] Validación en copia limpia desde commit/tag candidato.
- [ ] Confirmar que no se incluyen artefactos accidentales en el crate.
- [ ] Autorización explícita para commit, tag, release GitHub y `cargo publish --locked`.
- [ ] No ejecutar publicación sin autorización.
