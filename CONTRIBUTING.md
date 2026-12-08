# Contribuir a BASILISCO

Gracias por querer contribuir.

## Antes de empezar
- Lee el README y la documentación del proyecto.
- Para cambios grandes, abre primero un issue o discusión para alinearlo.
- No incluyas secretos, credenciales ni datos sensibles en issues/PRs.

## Reportar bugs
Incluye:
- versión (`bsk --version`)
- sistema operativo/arquitectura
- pasos mínimos para reproducir
- resultado esperado vs actual
- logs/salida relevante

## Proponer cambios
1. Haz fork y crea una rama.
2. Haz cambios pequeños y enfocados.
3. Ejecuta validaciones locales cuando aplique:
   - `cargo fmt --check` (en `prototipo/`)
   - `cargo clippy --all-targets --all-features -- -D warnings`
   - `cargo test --workspace --verbose`
4. Abre PR con descripción clara y evidencia.

## Alcance
- No cambies contratos/roadmap/gobernanza sin discusión previa.
- Evita cambios no relacionados en el mismo PR.

## Licencia
Al contribuir, aceptas que tu aporte se licencie bajo la licencia del repositorio (Apache-2.0).
