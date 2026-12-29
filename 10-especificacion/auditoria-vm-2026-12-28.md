# Auditoría VM (2026-12-28)

Objetivo: identificar brechas reales de VM para el objetivo “framework grande/serio”.

## Evidencia
- Prueba manual (VM, `--motor=vm`): `usar "lib.bsk" como lib` + `lib.doble()` funciona.
- Prueba manual (VM): `importar "lib.bsk" como lib` + `lib_doble()` funciona.
- `prototipo/tests/modulos_e2e.rs` pasa para casos de alias (CLI/VM por defecto).
- `prototipo/src/vm.rs` implementa HTTP (`http_escuchar`, `http_servir`, etc.) y `web_*` en wasm32+wasm-web.
- No hay suspensión async dentro de VM (frontera JS para web async).
- Nota en `prototipo/tests/diferencial_vm.rs`: harness diferencial omite módulos file-based (limitación del harness, no evidencia de falta total en VM).

## Hallazgos (brechas)
1. **Módulos/import en VM: PARCIAL (no crítico total)**
   - Casos básicos funcionan.
   - Falta consolidar: DX, resolución/paquetes, importable real como librería, paridad completa y docs.
2. **Async/suspensión en VM: NO CERRADO (crítico frontend)**
   - Impide integración async nativa dentro de BASILISCO.
3. **Concurrencia/estado compartido (modelo claro): NO CERRADO**
   - HTTP server existe, falta modelo seguro/ergonómico para estado compartido.
4. **Paridad/contrato VM vs árbol en capacidades avanzadas: PARCIAL**
5. **DX de errores/firmas (HTTP/API): PARCIAL**

## No hallazgos (base presente)
- VM soporta módulos básicos (`usar`/`importar`) en casos probados.
- VM tiene HTTP nativo.
- VM tiene builtins web (`web_*`) para wasm32+wasm-web.
- ABI web v1 congelada.

## Prioridad recomendada
P0: módulos como librería reusable real + distribución/paquetes (DX).  
P0: modelo async (o frontera explícita estable) para frontend.  
P1: concurrencia/estado compartido backend.  
P1: tooling/pruebas/deploy.
