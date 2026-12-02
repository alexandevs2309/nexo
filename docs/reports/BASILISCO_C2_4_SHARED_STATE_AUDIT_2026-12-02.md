# BASILISCO C2.4 — Auditoría de estado compartido en concurrencia

> **Fecha:** 2026-12-02  
> **Tipo:** auditoría (sin cambios de comportamiento)  
> **Evidencia:** `prototipo/src/vm.rs`, `prototipo/src/evaluador.rs`, `prototipo/src/valor.rs`, `prototipo/tests/concurrencia_fase10.rs`

## Hallazgos

### S1 — Globals clonados por valor, pero valores con Arc son compartidos (MEDIO)
- `MaquinaVirtual::iniciar_tarea` hace `let globals = self.globals.clone();` y pasa a VM hija. `globals` es `Vec<Valor>`.
- `Valor::clone()` es superficial para variantes con `Arc`: `Archivo(Arc<Mutex<...>>)`, `Modulo(Arc<...>)`, `Clausura { entorno: Arc<Mutex<Entorno>>, .. }`, `Celda(Arc<Mutex<Valor>>)` (ver `valor.rs`).
- **Implicación:** tareas obtienen copia del vector de globals, pero celdas/archivos/entornos capturados por Arc pueden compartirse. Mutaciones concurrentes sobre `Celda`/`Archivo` dependen de sincronización interna (`Mutex`) y de la semántica del lenguaje.
- **Riesgo:** carreras lógicas a nivel programa; posible contención/deadlock si se componen locks. No observado crash en pruebas actuales.

### S2 — Canales/tareas son contexto compartido del run (ESPERADO)
- Tareas instalan registros compartidos via `instalar_registros(canales_ctx, tareas_ctx)`. Esto es intencional para comunicación.
- Canales usan `Arc<(Mutex<CanalEstado>, Condvar)>` - sincronización presente.

### S3 — Salida compartida (BAJO/MEDIO)
- `vm.salida = std::sync::Arc::clone(&self.salida);` en tareas VM. Salidas concurrentes pueden entrelazarse; aceptable si se documenta.

### S4 — Diagnósticos de concurrencia genéricos (C2.2 diferido)
- Errores como canal/tarea inexistente, cerrado, tarea falló/pánico, ya esperada usan `CausaError::NoSoportado { mensaje }`.
- Mejora recomendada: causas/códigos específicos. **Diferido** por ser cambio sensible de compatibilidad de diagnósticos/matches; requiere inventario de matches y decisión de política.

## Conclusión C2.4
- No se encontró evidencia de data race UB en Rust (uso de Mutex/Arc/Condvar). 
- Sí hay **riesgo de semántica de compartición** por `Valor` con Arc interior. Debe documentarse como límite: primitivas de canal son el mecanismo seguro de comunicación; mutación compartida por celdas/estado Arc entre tareas es comportamiento avanzado no endurecido.
- C2 queda **parcialmente cerrado** en lo práctico (C2.1 doc, C2.3 hardening, C2.4 audit). C2.2 queda diferido con justificación.