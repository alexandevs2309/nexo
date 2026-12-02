# BASILISCO 0.8.0 — Checklist de hardening: self-update / registry

> **Fecha:** 2026-12-01  
> **Estado:** BORRADOR. No certifica operación productiva.  
> **Regla:** no elevar claims por encima de la evidencia.

## 1. Self-update (`bsk self-update`)

### Estado actual (evidencia observada)

- Verificación de manifiesto/artefacto: firma Ed25519, SHA-256, anti-downgrade semver.
- Requiere configuración explícita (`BSK_UPDATE_MANIFEST`, clave pública, `BSK_SELF_UPDATE_DEST`).
- No contacta servidores públicos por defecto.
- Límite de tamaño, lock con stale heurístico, checks de symlink, backup `.bak`, rollback best-effort.
- **No garantiza** recuperación ante corte de energía/interrupción externa.

### Claim seguro actual

> `bsk self-update` es un mecanismo best-effort con verificación criptográfica. Requiere configuración explícita y no garantiza recuperación ante interrupción externa/corte de energía.

### Para cerrar con rigor (elevar claim)

- [ ] Pruebas de fallo inyectado: corte durante descarga, escritura tmp, rename, rollback, lock stale, permisos, disco lleno.
- [ ] Pruebas en Windows/macOS/Linux (si se reclama multiplataforma).
- [ ] Política de claves: rotación, revocación, confianza.
- [ ] Modelo de amenaza documentado.
- [ ] Procedimiento de recuperación manual documentado.
- [ ] Evidencia reproducible en CI/entorno controlado.
- [ ] Decisión explícita: “best-effort verificado” vs “garantizado” (garantizado requiere diseño transaccional fuerte).

## 2. `instalar-remoto`

### Estado actual

- Descarga/verifica metadata+artefacto, fail-closed autenticidad, anti-replay por nonce en almacén local.
- **No integra** lock/grafo de dependencias del proyecto.

### Claim seguro

> `instalar-remoto` instala artefactos verificados, pero no se integra con el lock/grafo de dependencias del proyecto. No debe presentarse como gestor de dependencias del proyecto.

### Para cerrar

- [ ] Decidir alcance: utilidad separada vs integración con PM.
- [ ] Si se integra: actualizar `basilisco.toml`/`basilisco.lock`, resolución, tests.
- [ ] Documentar modelo de confianza de claves/nonces.

## 3. Registry remoto

### Estado actual

- Flujos verificados en entornos aislados/controlados.
- **No evidenciado** como servicio público productivo por defecto.

### Claim seguro

> El registry remoto ha sido verificado en entornos aislados. No hay evidencia de un registry público productivo administrado por defecto; no anunciar operación productiva sin evidencia.

### Para cerrar como “productivo”

- [ ] Infra operada (hosting, backups, monitoreo, alertas, SLO).
- [ ] Seguridad operativa: gestión de claves, revocación, auditoría, rate limits, abuso.
- [ ] Runbooks de incidente/recuperación.
- [ ] E2E contra entorno real autorizado.
- [ ] Política de retención/inmutabilidad/publicación.
- [ ] Documentación pública de estado/alcance.

## 4. Cierre del bloqueante (para 0.8.0)

Para 0.8.0, el cierre realista con rigor es:

- [ ] Claims seguros aplicados en README, release notes, docs web.
- [ ] Limitaciones visibles y no ambiguas.
- [ ] Evidencia de lo verificado (aislado/E2E) referenciada.
- [ ] Nada marcado como productivo/certificado sin evidencia.

**No cerrado como “productivo/hardened completo”** salvo que se complete la evidencia anterior.
