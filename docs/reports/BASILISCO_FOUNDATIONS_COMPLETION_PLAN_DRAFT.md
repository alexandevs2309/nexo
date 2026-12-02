# BASILISCO — Plan borrador para cerrar cimientos (desglosado)

> **Fecha:** 2026-12-02  
> **Estado:** BORRADOR para revisión humana. No es aprobación de fase, no es autorización de publicación.  
> **Objetivo:** llegar a cimientos sólidos (~75%) sin meter web/desktop en el núcleo. Web/desktop se delegan a frameworks futuros.

## Punto de partida

- Publicado: **0.7.0**. En preparación: **0.8.0** (no publicada).
- Estimación actual de cimientos: **~52%** (45–60%).
- Meta: **~75%** para considerar cimientos sólidos.
- Punto de descanso recomendado: **terminar Fase A + Fase B**.

---

## Fase A — Cerrar 0.8.0 con evidencia

**Meta:** salir de la duda. O 0.8.0 está lista con evidencia, o se decide no sacarla así.  
**Duración esperada:** 1–3 sesiones enfocadas (depende de disco/validación/revisión).

### A1. Congelar alcance
- [ ] Tomar como base `BASILISCO_0_8_0_RELEASE_SCOPE_PROPOSAL_2026-12-01.md`.
- [ ] Confirmar lista final “entra / no entra / cautela”.
- [ ] Confirmar que `commercium/`, `dist/`, reportes internos y cambios de gobernanza protegida no entran en el release.
- [ ] Decidir explícitamente qué hacer con `DEVELOPMENT_STATE.md` y `ROADMAP_MASTER.md`.
**Hecho cuando:** hay una lista final aprobada por ti.

### A2. Armar candidato limpio
- [ ] Crear copia limpia desde HEAD en carpeta nueva.
- [ ] Aplicar solo cambios aprobados.
- [ ] Verificar que no haya basura (tmp, dist, logs, credenciales, artefactos).
- [ ] Confirmar que el árbol coincide con el alcance aprobado.
**Hecho cuando:** la copia limpia contiene solo lo aprobado.

### A3. Validar candidato limpio
- [ ] Asegurar espacio en disco suficiente (recomendado: 15+ GB libres).
- [ ] Ejecutar: `cargo fmt --check`
- [ ] Ejecutar: `cargo check --workspace --locked`
- [ ] Ejecutar: `cargo clippy --workspace --all-targets --locked -- -D warnings`
- [ ] Ejecutar: `cargo test --workspace --locked --no-fail-fast`
- [ ] Ejecutar: `cargo doc --no-deps`
- [ ] Ejecutar: `cargo package --locked`
- [ ] Ejecutar: `cargo publish --dry-run --locked`
- [ ] Repetir validación clave en MSRV 1.94 (al menos check/fmt/clippy/test).
**Hecho cuando:** todos los comandos pasan en copia limpia, o los fallos quedan documentados y resueltos.

### A4. Cerrar claims y documentos
- [ ] Actualizar release notes finales (no borrador).
- [ ] Confirmar claims seguros: Linux x86_64 defendible; Windows/macOS/ARM64 no certificados; self-update best-effort; registry no productivo por defecto.
- [ ] Confirmar Política A: CLI contrato público; lib Rust no garantizada.
- [ ] Revisar README del crate para que no prometa de más.
- [ ] Revisar que semver-checks quede reportado como informativo/inconcluso, no como certificado.
**Hecho cuando:** docs dicen exactamente lo que la evidencia soporta.

### A5. Decisión humana de release
- [ ] Revisar diff final.
- [ ] Revisar evidencia de validación.
- [ ] Decidir: **publicar / no publicar / partir en otro release**.
- [ ] Solo si autorizas: commit, tag, GitHub release, `cargo publish --locked`.
**Hecho cuando:** hay decisión explícita tuya. Sin autorización, no se publica.

---

## Fase B — Orden y estabilidad mínima (punto de descanso)

**Meta:** que el proyecto deje de sentirse pesado y confuso.  
**Duración esperada:** 1–2 sesiones.

### B1. Limpiar el worktree
- [ ] Separar cambios aprobados de los no aprobados.
- [ ] Sacar `commercium/` y `dist/` del flujo de release (mantenerlos fuera o moverlos donde corresponda).
- [ ] Revisar reportes internos: conservar evidencia útil, archivar lo viejo.
- [ ] Eliminar basura temporal segura.
**Hecho cuando:** `git status` es entendible y no hay mezcla rara.

### B2. Alinear la verdad del proyecto
- [ ] Actualizar docs internos con decisión explícita (especialmente gobernanza protegida).
- [ ] Dejar un “estado actual” corto y visible: versión publicada, versión en preparación, qué está certificado, qué no.
- [ ] Alinear web si el estado cambió.
**Hecho cuando:** cualquiera puede leer el estado sin adivinar.

### B3. Dejar reglas simples para no volver al caos
- [ ] Checklist de release repetible en docs.
- [ ] Regla: toda claim pública necesita evidencia.
- [ ] Regla: copia limpia antes de publicar.
- [ ] Regla: no mezclar validaciones locales (`commercium`, `dist`) con release.
**Hecho cuando:** el siguiente release no depende de memoria tribal.

### B4. Pausa consciente
- [ ] Hacer nota corta: “qué quedó cerrado / qué quedó pendiente / qué no tocar ahora”.
- [ ] Congelar prioridades.
**Hecho cuando:** puedes parar sin sentir que todo se va a perder.

---

## Fase C — Cimientos técnicos (después del descanso)

**Meta:** subir de ~52% a ~65%.  
**Orden recomendado:** C1 → C2 → C3 → C4 → C5 → C6.

### C1. FFI madura
- [ ] Definir alcance FFI soportado (C ABI, tipos, ownership, errores).
- [ ] Casos reales: llamar C simple, callbacks si aplica, structs/strings/buffers definidos.
- [ ] Pruebas de seguridad: punteros inválidos, tamaños, lifetime, fallos.
- [ ] Documentación clara con ejemplos pequeños.
**Hecho cuando:** se puede integrar C básico con confianza, sin comportamiento mágico.

### C2. Concurrencia/async clara
- [ ] Definir modelo: qué significa concurrente en BASILISCO, qué garantiza, qué no.
- [ ] Pruebas de carreras, deadlocks, cancelación/errores.
- [ ] API pequeña y clara (mejor poca y confiable que mucha confusa).
- [ ] Documentar límites.
**Hecho cuando:** un usuario entiende qué puede esperar y no se encuentra sorpresas.

### C3. I/O y red como primitivas (para frameworks futuros)
- [ ] Definir primitivas necesarias: sockets/HTTP cliente-servidor/streams según prioridad.
- [ ] Implementar lo mínimo útil, no un framework completo.
- [ ] Pruebas de timeout, errores, cierre, concurrencia.
- [ ] Documentar seguridad y límites.
**Hecho cuando:** alguien podría construir un framework simple encima, sin hacks raros.

### C4. Stdlib consistente
- [ ] Inventariar stdlib actual: qué hay, qué falta, qué es inestable.
- [ ] Normalizar nombres, errores, tipos de retorno.
- [ ] Completar huecos básicos (archivos, texto, colecciones, tiempo, JSON ya existente, etc.).
- [ ] Docs y tests por módulo.
**Hecho cuando:** la stdlib se siente predecible.

### C5. Runtime/VM confiable
- [ ] Lista de bugs/bordes conocidos de VM/Tree-Walk.
- [ ] Pruebas de paridad donde importe.
- [ ] Mejoras de diagnóstico y errores.
- [ ] Medir rendimiento/memoria solo donde haya evidencia de problema.
**Hecho cuando:** menos “funciona en un modo, raro en otro”.

### C6. Tooling confiable
- [ ] CLI: comandos, ayuda, códigos de salida, errores.
- [ ] `fmt/check/test/doc/doctor`: comportamiento estable.
- [ ] LSP/DAP: smoke tests y casos básicos.
- [ ] Mensajes de error accionables.
**Hecho cuando:** usar BASILISCO día a día no se siente frágil.

---

## Fase D — Confianza y distribución (acercarse a 75%)

**Meta:** subir de ~65% a ~75%.

### D1. CI/MSRV matriz
- [ ] Job MSRV 1.94 en CI.
- [ ] Stable en CI.
- [ ] fmt/check/clippy/test/doc mínimos.
- [ ] Artefactos/logs claros cuando falla.
**Hecho cuando:** el CI protege lo que prometes.

### D2. Multiplataforma con evidencia
- [ ] Definir nivel N0-N3 por plataforma.
- [ ] Linux x86_64: mantener/revalidar N3.
- [ ] Windows/macOS/ARM64: certificar o marcar “no certificado”.
- [ ] Empaquetado/smoke de instalación limpia por plataforma certificada.
**Hecho cuando:** ninguna plataforma está “medio prometida”.

### D3. Registry con confianza
- [ ] Decidir alcance: local/aislado vs productivo.
- [ ] Si productivo: operación, monitoreo, backups, claves, revocación, runbooks.
- [ ] Si no: claims claros y consistentes en todos lados.
**Hecho cuando:** no hay confusión sobre qué tan real es el registry.

### D4. Self-update endurecido
- [ ] Pruebas de fallo inyectado (corte, disco lleno, permisos, lock, rollback).
- [ ] Documentar recuperación manual.
- [ ] Decidir alcance por plataforma.
- [ ] Mantener claim “best-effort” hasta tener evidencia fuerte.
**Hecho cuando:** actualizar no es una caja negra peligrosa.

### D5. Proceso de release repetible
- [ ] Plantilla de release candidate.
- [ ] Checklist única: alcance, copia limpia, validación, claims, autorización.
- [ ] Registro de evidencia por release.
- [ ] Regla: sin autorización humana explícita, no publicar.
**Hecho cuando:** sacar una versión no se siente como una emergencia.

---

## Definición de “cimientos sólidos” (~75%)

Puedes decir que los cimientos están sólidos cuando:

- 0.8.x está cerrada con evidencia o el estado es claro.
- La release es repetible.
- FFI, concurrencia, I/O/primitivas, stdlib y tooling son confiables en lo básico.
- Las promesas públicas coinciden con la realidad.
- Lo no certificado está dicho sin maquillaje.
- Un framework futuro puede construirse encima sin pelearse con el núcleo todos los días.

## Siguiente paso único

**A1 + A2 + A3**: congelar alcance, armar copia limpia, validar con espacio suficiente.  
Cuando eso esté verde y A/B cerradas: pausa real.
