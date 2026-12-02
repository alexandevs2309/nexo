# BASILISCO 0.8.0 — Borrador de plan de certificación (MSRV / multiplataforma / hardening)

> **Fecha:** 2026-12-01  
> **Estado:** BORRADOR de plan. No certifica nada. No autoriza publicación.  
> **Principio:** cero atajos; evidencia reproducible antes de ampliar claims.

## 1. Objetivo

Cerrar los bloqueos de confianza de 0.8.0 antes de cualquier publicación: semver/API entendido, MSRV certificada o acotada, plataformas certificadas o acotadas, self-update/registry con límites explícitos.

## 2. Matriz de certificación propuesta

### 2.1 Rust / build

| Dimensión | Estado actual | Objetivo mínimo 0.8.0 | Evidencia requerida | Bloqueante |
|---|---|---|---|---|
| Rust estable actual | CI/build observado | PASS en CI | log CI + comando | Sí |
| MSRV 1.94 | Declarada en `Cargo.toml` | PASS `fmt/check/clippy/test` con toolchain 1.94 | job CI dedicado o log local reproducible | Sí para claim MSRV |
| `cargo fmt --check` | PASS previo | PASS en matriz | CI | Sí |
| `clippy -D warnings` | PASS previo | PASS en matriz | CI | Sí |
| `cargo test --workspace` | PASS previo | PASS en matriz soportada | CI/log | Sí |
| `cargo doc --no-deps` | PASS previo | PASS | CI/log | Sí |
| `cargo package --locked` limpio | PASS en copia limpia previa | PASS desde commit candidato limpio | log | Sí |
| `cargo publish --dry-run --locked` limpio | PASS previa | PASS desde commit candidato limpio | log | Sí |
| semver-checks | Ejecutado, 0 pass/260 skip | Revisión humana + política API 0.x documentada; opcional check lib si se expone lib intencional | reporte + decisión | Sí (decisión) |

### 2.2 Plataformas

| Plataforma | Claim actual permitido | Certificación objetivo | Evidencia mínima |
|---|---:|---|---|
| Linux x86_64 | Certificación inicial documentada | Mantener/revalidar 0.8.0 | build+test+install limpio sin Rust/Cargo + smoke CLI |
| Linux ARM64 | No certificada | Opcional 0.8.x | runner/VM + smoke |
| macOS x86_64 | No certificada | Opcional | runner + smoke |
| macOS ARM64 | No certificada | Opcional | runner + smoke |
| Windows x86_64 | No certificada | Opcional | runner + smoke |

**Regla:** no anunciar plataforma como soportada/certificada sin evidencia reproducible en esa plataforma.

### 2.3 Self-update / registry

| Área | Estado | Criterio para elevar claim |
|---|---|---|
| Self-update | Best-effort, verificación crypto, config explícita | Pruebas de fallo inyectado (corte/interrupción/symlink/lock/permisos), procedimiento de recuperación documentado, alcance explícito |
| Registry remoto | Verificado en aislamiento, no productivo por defecto | Entorno operado, SLO/observabilidad, política claves/revocación, runbooks, e2e contra entorno real autorizado |
| `instalar-remoto` | No integra lock/grafo proyecto | Decidir si se integra o se documenta como utilidad separada |

## 3. Propuesta de CI (borrador, no aplicado)

### 3.1 Job MSRV

Añadir job `msrv`:

```yaml
msrv:
  name: MSRV 1.94
  runs-on: ubuntu-latest
  steps:
    - uses: actions/checkout@v4
    - uses: dtolnay/rust-toolchain@1.94.0
      with:
        components: rustfmt, clippy
    - run: cargo fmt --check
      working-directory: prototipo
    - run: cargo clippy --all-targets --all-features -- -D warnings
      working-directory: prototipo
    - run: cargo test --workspace --verbose
      working-directory: prototipo
```

**Nota:** validar que dependencias y lockfile compilan con 1.94; si no, ajustar MSRV declarada o resolver deps. No subir MSRV sin decisión.

### 3.2 Multiplataforma

- Mantener build/test/smoke en Linux/macOS/Windows.
- Separar claramente: **CI build PASS** != **certificación de distribución**.
- Smoke de instalación limpia sin Rust/Cargo debe ser requisito para claim “certificado”.

## 4. Plan de ejecución (riguroso)

1. **Congelar alcance 0.8.0**: inventario worktree, diff revisado, exclusiones claras.
2. **Copia limpia desde commit candidato**: ejecutar validaciones completas.
3. **MSRV**: job 1.94 en verde o bajar claim.
4. **Plataformas**: certificar solo las que tengan evidencia; resto explícitamente no certificadas.
5. **Semver/API**: decisión humana documentada; release notes con cambios 0.x.
6. **Hardening**: no ampliar claim de self-update/registry más allá de evidencia.
7. **Autorización humana**: commit/tag/release/publish.

## 5. Criterio de “listo”

0.8.0 solo se considera listo para publicación cuando:
- Validaciones de copia limpia pasan.
- Claims públicos coinciden exactamente con evidencia.
- Worktree/artefactos auditados.
- Existe autorización humana explícita.

De lo contrario: **NOT READY FOR PUBLICATION**.
