# BASILISCO 0.8.0 — Estado actual, checklist de release y nota de pausa

> **Fecha:** 2026-12-02  
> **Propósito:** Cerrar B2-B3-B4 del plan de cimientos. Documento operativo interno; no es autorización de nueva publicación ni cambio de gobernanza de fases.

## B2 — Estado actual (evidencia / no-evidencia)

### Publicado / cerrado (evidencia)

| Ítem | Estado | Evidencia |
|---|---|---|
| BASILISCO 0.8.0 en crates.io | **Publicado** | `cargo publish --locked` PASS para `basilisco 0.8.0` (copia candidata limpia) |
| Tag y release GitHub | **Publicado** | tag `v0.8.0`; release `https://github.com/alexandevs2309/nexo/releases/tag/v0.8.0` |
| Commit release en `main` | **Publicado** | `84a8b3b` en `alexandevs2309/nexo`, push a `origin/main` |
| Web oficial | **Actualizada** | commit `330f308` en `alexandevs2309/alexandevs2309.github.io`, push a `main`; `npm ci && npm run build` PASS antes de push |
| Validación candidata (alcance aprobado) | **PASS** | snapshot `/tmp/bsk08-candidate/prototipo`: `cargo fmt --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --all-targets --locked -- -D warnings`, `cargo test --workspace --locked --no-fail-fast` (71 `test result: ok`, 0 FAILED), `cargo doc --no-deps`, `cargo package --locked --allow-dirty`, `cargo publish --dry-run --locked --allow-dirty` |
| MSRV 1.94 (worktree) | **PASS en worktree** | `cargo +1.94.0 check/fmt/clippy/test --workspace --locked` PASS; no es certificación por matriz CI limpia |
| Fase 15 | **APROBADA/CLOSED** | autorización humana 2026-11-28; dictamen `READY FOR HUMAN CLOSURE` en `docs/reports/FASE_15_CERTIFICACION_INTEGRAL.md` |
| Gobernanza fase 16 | **No iniciada / no autorizada** | sin autorización humana explícita |

### Certificado / comunicable con cautela

| Ítem | Estado | Claim seguro |
|---|---|---|
| Linux x86_64 | Certificación inicial defendible | Única plataforma comunicable como certificada con evidencia previa + smoke 0.8.0 |
| Política API crate 0.x | **Política A aprobada** | Contrato público = CLI/comportamiento/formatos documentados; API Rust del crate no garantizada |

### No certificado / no elevar claim

| Ítem | Estado | Límite |
|---|---|---|
| Windows x86_64 | **NOT VERIFIED** | Sin runner/evidencia reproducible |
| macOS Intel / Apple Silicon ARM64 | **NOT VERIFIED** | Sin runner/evidencia reproducible |
| Linux ARM64 | **NOT VERIFIED** | Sin runner/evidencia reproducible |
| MSRV por matriz CI | **NOT VERIFIED** | Declarada `1.94`, validada en worktree; falta matriz CI limpia/reproducible |
| Semver-checks 0.7.0→0.8.0 | **INCONCLUSO / EVIDENCIA DÉBIL** | `cargo-semver-checks v0.51.0`: 0 pass / 260 skip; no declarar compatibilidad API verificada |
| Registry remoto productivo | **No productivo por defecto** | Verificado en aislamiento; no anunciar servicio público productivo |
| `bsk self-update` | **Best-effort** | Requiere config explícita; Ed25519+SHA256+anti-downgrade; no garantiza recuperación ante interrupción externa |

## B3 — Checklist simple de release (repetible)

Usar antes de cualquier publicación futura. No saltar pasos; no declarar PASS sin evidencia.

### Pre-flight
- [ ] Confirmar autorización humana explícita para el alcance exacto (commit/push/tag/release/publish/deploy).
- [ ] Confirmar alcance: qué entra, qué no entra, qué archivos están protegidos por gobernanza.
- [ ] Revisar `git status`; identificar cambios ajenos/preexistentes; no sobrescribir.

### Candidato limpio
- [ ] Crear snapshot/copia candidata limpia desde el commit/alcance aprobado (no publicar desde worktree sucio).
- [ ] Verificar versión, changelog/notas, README/claims, y metadatos del crate.

### Validación mínima (registrar comandos y resultado)
- [ ] `cargo fmt --check` — PASS
- [ ] `cargo check --workspace --locked` — PASS
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings` — PASS
- [ ] `cargo test --workspace --locked --no-fail-fast` — PASS (registrar conteo)
- [ ] `cargo doc --no-deps` — PASS
- [ ] `cargo package --locked` / `--allow-dirty` solo si la suciedad está justificada y fuera del alcance — PASS
- [ ] `cargo publish --dry-run --locked` — PASS

### Validación adicional según riesgo
- [ ] MSRV: validar con toolchain declarada; si no hay matriz CI, etiquetar como “validado en worktree, no certificado por matriz”.
- [ ] Semver: ejecutar si aplica; si resultado es inconcluso, reportarlo como inconcluso (no como PASS).
- [ ] Smoke de instalación/binario en plataforma objetivo.

### Publicación (solo con autorización explícita)
- [ ] Commit de release en alcance aprobado.
- [ ] Push a rama acordada.
- [ ] Tag/versionar según política.
- [ ] Crear release GitHub con notas honestas.
- [ ] `cargo publish --locked` real solo con autorización explícita.
- [ ] Web/docs: actualizar solo claims verificados; build PASS antes de push/deploy.

### Post-release
- [ ] Confirmar artefactos publicados (crates.io, tag, release, web).
- [ ] Registrar evidencia en `docs/reports/`.
- [ ] Actualizar gobernanza (`DEVELOPMENT_STATE.md`/`ROADMAP_MASTER.md`) solo con decisión explícita.
- [ ] Dejar worktree entendible; separar artefactos locales/no-release.

## B4 — Nota de pausa

### Cerrado por ahora
- BASILISCO **0.8.0** publicada con evidencia y alcance aprobado.
- Web oficial alineada a 0.8.0.
- Repo más ordenado: reportes internos commiteados; `dist/` y `commercium/` ignorados; gobernanza actualizada con publicación 0.8.0.
- Fase 15 sigue cerrada; Fase 16 no iniciada.

### No tocar ahora (sin nueva decisión/autorización)
- No reabrir Fase 15 ni iniciar Fase 16.
- No modificar `DEVELOPMENT_STATE.md` / `ROADMAP_MASTER.md` sin decisión explícita.
- No hacer nuevas publicaciones (crates.io/tag/release/web/deploy) sin autorización explícita.
- No elevar claims de multiplataforma, MSRV certificada por matriz, registry productivo o self-update garantizado sin evidencia nueva.
- No borrar `commercium/`, `dist/` ni trabajo ajeno; son artefactos/locales o pendientes de decisión.

### Próximos bloques cuando se retome (C/D)
- **C (cimientos técnicos):** FFI, concurrencia, I/O/primitivas, stdlib, runtime, tooling; por bloques pequeños con evidencia.
- **D (confianza operativa):** CI/MSRV matriz, certificación multiplataforma, hardening registry/self-update, empaquetado.

**Regla de oro:** mejor lento y sólido que rápido y frágil.