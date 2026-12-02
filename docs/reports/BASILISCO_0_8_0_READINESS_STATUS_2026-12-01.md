# BASILISCO 0.8.0 — Estado de readiness (consolidado)

> **Fecha:** 2026-12-01  
> **Alcance:** consolidación de estado técnico para preparación/publicación 0.8.0. **No es autorización de publicación. No se hizo commit/push/tag/release/cargo publish.**

## Dictamen

**NOT READY FOR PUBLICATION** (pendiente autorización humana y cierres de certificación/gobernanza).

## 1. Semver-checks (0.7.0 → 0.8.0)

| Campo | Valor |
|---|---|
| Herramienta | `cargo-semver-checks` v0.51.0 (`/home/auron/.cargo/bin/cargo-semver-checks`) |
| Comando | `cargo semver-checks semver-checks` en `prototipo/` |
| Baseline / Current | `basilisco v0.7.0` (crates.io) → `basilisco v0.8.0` (local) |
| Resultado | `0 checks: 0 pass, 260 skip`; `Summary no semver update required`; `Finished [758.628s]` |
| Estado | **EJECUTADO — INCONCLUSO / EVIDENCIA DÉBIL** |

**Caveat:** 260 checks omitidos y 0 pass indica que no se aplicaron lints de API pública de forma efectiva. El crate es principalmente binario (`autobins = false`, bins `basilisco/bsk/basilisco-registry`; sin `[lib]` explícito en `Cargo.toml`, aunque existe `src/lib.rs`). No declarar “compatibilidad API verificada por semver-checks”. Si se pretende garantía de API de librería, requiere revisión manual o definición explícita de superficie lib.

## 2. MSRV / Multiplataforma

| Ítem | Estado | Evidencia | Bloqueo |
|---|---|---|---|
| MSRV declarada | `rust-version = "1.94"` | `prototipo/Cargo.toml`, README | Declarada, no certificada por matriz CI |
| Certificación MSRV | **NOT VERIFIED** | No hay matriz CI 1.94+stable documentada | Falta CI/toolchain matrix |
| Linux x86_64 | Certificación inicial documentada | README/readiness previos | Única plataforma comunicable como certificada |
| Windows x86_64 | **NOT VERIFIED** | Sin runner/evidencia | No anunciar como certificada |
| macOS Intel/ARM64 | **NOT VERIFIED** | Sin runner/evidencia | No anunciar como certificada |
| Linux ARM64 | **NOT VERIFIED** | Sin runner/evidencia | No anunciar como certificada |

## 3. Self-update / Registry / Hardening

| Área | Estado | Límites conocidos |
|---|---|---|
| `bsk self-update` | Implementado, best-effort | Requiere config explícita (`BSK_UPDATE_MANIFEST`, clave pública, `BSK_SELF_UPDATE_DEST`); Ed25519+SHA256+anti-downgrade; lock stale heurístico 1800s; backup `.bak`/rollback best-effort; **no garantiza recuperación ante corte/interrupción externa** |
| `instalar-remoto` | Implementado | Fail-closed autenticidad; **no integra lock/grafo de dependencias del proyecto** |
| Registry remoto | Verificado en aislamiento | **No registry público productivo por defecto / no evidenciado** |
| Publish remoto | Flujo existente | No anunciar como operación productiva certificada sin entorno/gobernanza |

## 4. Validaciones previas (referencia)

Ver `docs/reports/CRATES_IO_0_8_0_READINESS.md` y `docs/reports/BASILISCO_0_8_0_ACCEPTANCE_AUDIT.md` para evidencia de fmt/check/clippy/test/doc/package dry-run en copia limpia. No reejecutadas en esta consolidación salvo semver-checks.

## 5. Pendientes antes de cualquier publicación

- [ ] Revisión humana de semver/API (resultado semver-checks inconcluso por skips).
- [ ] Decisión/certificación MSRV por matriz CI.
- [ ] Decisión/certificación multiplataforma (o limitar claim a Linux x86_64).
- [ ] Confirmar alcance/documentación final de self-update/registry.
- [ ] Autorización humana explícita para commit/tag/release/`cargo publish`.
- [ ] No ejecutar `cargo publish` real sin autorización.

## 6. Lo que NO se hizo

- No se modificó `DEVELOPMENT_STATE.md` ni `ROADMAP_MASTER.md`.
- No se hicieron commits, push, tags, releases ni publicación en crates.io.
- No se declaró PASS/certificación sin evidencia.
