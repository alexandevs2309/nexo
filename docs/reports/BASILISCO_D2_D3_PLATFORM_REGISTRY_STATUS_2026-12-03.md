# BASILISCO D2/D3 — Estado de plataformas y registry/self-update

> **Fecha:** 2026-12-03  
> **Tipo:** estado honesto (no certificación nueva).  
> **Regla:** no elevar claim sin evidencia reproducible.

## D2 — Plataformas

| Plataforma | Nivel | Estado | Evidencia / límite |
|---|---:|---|---|
| Linux x86_64 | N3 objetivo | **Certificación inicial defendible** | CI ubuntu-latest build/fmt/clippy/test; dist Linux x64 clean install smoke; release 0.8.0 publicada; binario `basilisco-0.8.0-linux-x86_64.tar.gz` + `.sha256` adjuntos a GitHub Release (smoke verificado 2026-12-03). Revalidar en cada release. |
| Windows x86_64 | N1/N2 parcial | **NOT CERTIFIED** | CI build/test en windows-latest y dist build artifact; sin smoke de instalación limpia certificado como claim de release. |
| macOS ARM64 | N1/N2 parcial | **NOT CERTIFIED** | CI build/test en macos-latest y dist build; sin smoke/certificación de instalación limpia. |
| macOS x86_64 | N1 parcial | **NOT CERTIFIED** | CI dist build (runner macos-13 históricamente); disponibilidad de runner y evidencia pueden variar. No certificar sin smoke reproducible. |
| Linux ARM64 | N0 | **NOT VERIFIED** | Sin runner/evidencia reproducible. |

### Claims seguros
- Linux x86_64 es la plataforma inicial con mejor evidencia.
- Otras plataformas pueden compilar en CI, pero no están certificadas al mismo nivel salvo evidencia explícita.

### Para certificar una plataforma
- [ ] Runner/entorno reproducible documentado.
- [ ] Build release PASS.
- [ ] Test suite relevante PASS.
- [ ] Smoke de instalación limpia PASS (sin toolchain de desarrollo, según política).
- [ ] Evidencia archivada en `docs/reports/`.

## D3 — Registry

| Alcance | Estado | Claim seguro |
|---|---|---|
| Flujo local/aislado/E2E controlado | **Verificado** | E2E Postgres en CI (`e2e-postgres` job) y tests de integración controlados. |
| Servicio público productivo por defecto | **NO CERTIFICADO** | No anunciar operación productiva sin monitoreo, backups, claves, revocación, runbooks y evidencia operativa. |

### Para cerrar como “productivo”
- [ ] Entorno/despliegue documentado.
- [ ] Gestión de claves/secretos.
- [ ] Backups y restauración probada.
- [ ] Monitoreo/alertas.
- [ ] Runbooks de incidentes/revocación.
- [ ] Evidencia de operación real o ensayo controlado documentado.

## D4 — Self-update

| Área | Estado | Nota |
|---|---|---|
| Configuración explícita | OK | No hay canal implícito. |
| Manifest firmado Ed25519 + SHA256 | OK | Verificación implementada. |
| Anti-downgrade semver | OK | Rechaza downgrade/no comparable. |
| Límites de tamaño | OK | Manifest/artifact acotados. |
| Recuperación ante fallo externo | **Best-effort** | Corte de red/disco/permisos/lock: documentar recuperación manual; no garantizar atomicidad total sin evidencia. |

### Recuperación manual (documentar en docs de usuario)
1. Verificar versión instalada: `bsk --version`.
2. Si la actualización falló, reinstalar desde release oficial/tarball verificado.
3. Verificar SHA256/firma del artefacto antes de instalar.
4. No usar manifests no confiables ni desactivar verificación de firma.