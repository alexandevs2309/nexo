# BASILISCO 0.8.0 — Política de API (Opción A, borrador)

> **Fecha:** 2026-12-01  
> **Estado:** BORRADOR para revisión humana. No publicado.  
> **Decisión seleccionada:** A — contrato público = CLI/comportamiento documentado; lib Rust 0.x no garantizada.

## 1. Declaración de política

BASILISCO 0.8.x se distribuye principalmente como **herramienta/CLI** (`basilisco`, `bsk`). 

- **Contrato público soportado:** CLI, códigos de salida documentados, formato de manifiesto/lockfile/artefactos documentados, y comportamiento del lenguaje documentado según evidencia/certificación.
- **Contrato NO garantizado:** la API Rust interna/externa del crate `basilisco` (`pub mod`, `pub use`, structs/enums/fn públicas) **no es estable**. Puede cambiar en cualquier release 0.x, incluso minor/patch, sin compromiso de compatibilidad para consumidores Rust externos.
- **SemVer del crate:** 0.x indica evolución rápida. Los bumps deben comunicar cambios relevantes, pero no se promete estabilidad de lib Rust.

## 2. Implicaciones

| Área | Política |
|---|---|
| CLI flags/comandos | Contrato público documentado; cambios incompatibles se documentan en release notes. |
| Códigos de salida | Contrato público cuando estén documentados. |
| `basilisco.toml` / `basilisco.lock` / BPK | Contrato documentado; cambios incompatibles requieren migración/notas. |
| Crate Rust (`use basilisco::...`) | **No garantizado**. Sin soporte para consumidores externos salvo decisión futura. |
| Enums/structs públicas reexportadas | Pueden agregar variantes/campos o cambiar forma en 0.x. |
| Módulos internos expuestos como `pub mod` | Exposición actual no implica compromiso de estabilidad. |

## 3. Comunicación requerida

- README del crate: incluir sección “Estabilidad de API Rust: no garantizada (0.x, CLI-first)”.
- Release notes: incluir “Cambios potencialmente incompatibles en API Rust interna/pública del crate”.
- docs.rs/crate metadata: no anunciar API estable.

## 4. Acciones técnicas recomendadas (por fases, revisión humana)

### Fase A1 — Documentación (bajo riesgo)
- [ ] Actualizar `prototipo/README.md` con política A explícita.
- [ ] Añadir nota en release notes draft.
- [ ] Añadir nota en readiness/certification reports.

### Fase A2 — Reducción de superficie (riesgo medio, requiere pruebas)
- [ ] Revisar `pub mod` en `src/lib.rs`: mantener solo lo necesario para bins/tests internos.
- [ ] Convertir módulos internos a `pub(crate)` donde sea posible.
- [ ] Limitar `pub use` a lo estrictamente necesario.
- [ ] Añadir `#[doc(hidden)]` en items públicos inevitables pero no soportados.

### Fase A3 — Gate CI (medio)
- [ ] No usar semver-checks como gate de lib estable mientras aplique política A.
- [ ] En su lugar, documentar resultado semver-checks como informativo y mantener revisión manual de diff público.
- [ ] Si se reduce superficie, considerar semver-checks informativo sobre la superficie intencional.

## 5. Criterio de cierre Semver/API (Opción A)

- [ ] Política A aprobada por humano.
- [ ] README/release notes/docs actualizados.
- [ ] Inventario de superficie pública registrado.
- [ ] Decisión documentada sobre si se reduce superficie ahora o se difiere (con riesgo aceptado).
- [ ] Semver-checks: resultado registrado como informativo/inconcluso bajo política A, no como certificación de estabilidad lib.
