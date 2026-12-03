# BASILISCO — Proceso de release repetible (D5)

> **Estado:** plantilla operativa interna. No autoriza publicación.  
> **Regla:** sin autorización humana explícita para el alcance exacto, **no** commit de release, push, tag, release GitHub, `cargo publish`, deploy web ni anuncio.

## 1. Pre-flight (autorización y alcance)

- [ ] Autorización humana explícita recibida (qué acciones: commit/push/tag/release/publish/deploy/web).
- [ ] Alcance congelado: qué entra, qué no entra, qué queda diferido.
- [ ] `git status` revisado; cambios ajenos identificados; no sobrescribir.
- [ ] Gobernanza: no reabrir Fase 15 ni iniciar Fase 16; no tocar `DEVELOPMENT_STATE.md`/`ROADMAP_MASTER.md` sin decisión explícita.

## 2. Candidato limpio

- [ ] Snapshot/copia candidata limpia desde commit aprobado (no publicar desde worktree sucio).
- [ ] Versión en `prototipo/Cargo.toml`/lock/metadata consistente.
- [ ] CHANGELOG/notas de release redactadas con claims honestos.
- [ ] README/docs/web alineados a claims verificables.

## 3. Validación mínima (registrar comando + resultado)

- [ ] `cargo fmt --check` — PASS
- [ ] `cargo check --workspace --locked` — PASS
- [ ] `cargo clippy --workspace --all-targets --locked -- -D warnings` — PASS
- [ ] `cargo test --workspace --locked --no-fail-fast` — PASS (conteo)
- [ ] `cargo doc --no-deps` — PASS
- [ ] `cargo package --locked` — PASS
- [ ] `cargo publish --dry-run --locked` — PASS
- [ ] Smoke binario instalado (`basilisco --version`, `bsk --version`, caso mínimo).
- [ ] Artefactos de distribución con `SHA256SUMS`/`.sha256` generados; verificar hash antes de publicar.

## 4. Validación por riesgo

- [ ] MSRV: validar toolchain declarada; si no hay evidencia de matriz CI verde, etiquetar “declarada, no certificada por matriz”.
- [ ] Semver: si se ejecuta, reportar resultado tal cual; inconcluso != PASS.
- [ ] Multiplataforma: solo certificar plataforma con evidencia reproducible. Las demás: NOT VERIFIED.
- [ ] Registry/self-update: no elevar claim a productivo/garantizado sin evidencia.

## 5. Publicación (solo acciones autorizadas)

- [ ] Commit de release.
- [ ] Push rama acordada.
- [ ] Tag `vX.Y.Z`.
- [ ] Release GitHub con notas honestas.
- [ ] `cargo publish --locked` real.
- [ ] Web/docs: build PASS antes de push/deploy.

## 6. Post-release

- [ ] Verificar artefactos publicados (crates.io, tag, release, web).
- [ ] Registrar evidencia en `docs/reports/`.
- [ ] Actualizar gobernanza solo con decisión explícita.
- [ ] Dejar worktree entendible; no borrar artefactos ajenos.

## 7. Plantilla de evidencia (copiar en reporte)

```md
## Evidencia release X.Y.Z
- Alcance autorizado:
- Commit/tag:
- Validación:
  - fmt: PASS/FAIL
  - check: PASS/FAIL
  - clippy: PASS/FAIL
  - test: PASS/FAIL (N passed, 0 failed)
  - doc: PASS/FAIL
  - package: PASS/FAIL
  - publish dry-run: PASS/FAIL
- Claims seguros:
- Claims NO elevados:
- Acciones publicadas:
- Riesgos pendientes:
```