# BASILISCO C2 — Auditoría de concurrencia/async (estado actual)

> **Fecha:** 2026-12-02  
> **Bloque:** C2 Concurrencia/async clara (Fase C)  
> **Tipo:** auditoría/inventario, **sin cambios de comportamiento**  
> **Evidencia base:** `prototipo/src/evaluador.rs`, `prototipo/src/vm.rs`, `prototipo/tests/concurrencia_fase10.rs`, búsqueda en `prototipo/src`.

## 1. Resumen ejecutivo

BASILISCO tiene un **modelo de concurrencia básico por hilos OS + canales en memoria**, expuesto como builtins: `iniciar_tarea`, `esperar_tarea`, `crear_canal`, `enviar`, `recibir`, `cerrar_canal`. Existe paridad TW↔VM en casos cubiertos y pruebas Fase 10. No hay async/await, scheduler propio, cancelación, ni modelo de memoria formal documentado para usuarios.

**Dictamen C2 actual:** **PARCIAL / FUNCIONAL BÁSICO, NO MADURO**.

## 2. Modelo implementado (observado)

| Primitiva | Firma observada | Semántica observada |
|---|---|---|
| `iniciar_tarea` | `(nombre_funcion:texto) -> entero` | Lanza función MIR/nombre en `std::thread::spawn` con VM/entorno propio; registra handle por id; comparte contexto de canales/tareas del run |
| `esperar_tarea` | `(id:entero) -> valor` | `join`; devuelve valor; error si inexistente, ya esperada, tarea falló o pánico |
| `crear_canal` | `() -> entero` | Crea canal con `Mutex<Vec<Valor>> + Condvar`, `cerrado=false` |
| `enviar` | `(id_canal, valor) -> nulo` | Push en buffer; `notify_one`; error si canal inexistente o cerrado |
| `recibir` | `(id_canal) -> valor` | Bloquea mientras buffer vacío y no cerrado; drena FIFO; si cerrado y vacío => error |
| `cerrar_canal` | `(id_canal) -> nulo` | Marca cerrado, `notify_all`; idempotente en observación de test? (test `f10_canal_cerrar_idempotente` espera OK en doble cierre) |

### Implementación
- **Canal:** `CanalEstado { buffer: Vec<Valor>, cerrado: bool }`, `type Canal = Arc<(Mutex<CanalEstado>, Condvar)>`.
- **Contexto:** thread-local gestionado/lazy (`CTX_CANALES`, `CTX_TAREAS`) con `instalar_contexto_ejecucion()` RAII; tareas hijas instalan registros compartidos del run.
- **Aislamiento:** entradas top-level reemplazan contexto lazy con fresco; tests de aislamiento existen.
- **VM:** tareas crean VM nueva con mismo programa, comparten globals/canales/salida; `inicializado=true` evita reinit.

## 3. Evidencia de pruebas

`prototipo/tests/concurrencia_fase10.rs` (284 líneas): tareas básica, dos resultados, inexistente, doble espera, función inexistente; canal FIFO, productor-consumidor, cerrar idempotente, enviar cerrado, recibir cerrado vacío, drenar antes de cerrar, ids inexistentes; tarea anidada, determinismo repetido, error propagado, multi-productor/un-consumidor suma, aislamiento ejecuciones, cerrar desbloquea receptor. Usa `assert_parity` TW↔VM y `instalar_contexto_ejecucion()`.

## 4. Hallazgos / huecos C2

### H1 — Modelo no documentado para usuario (MEDIO)
- No hay spec de usuario clara sobre garantías: FIFO por canal, bloqueo, cierre, idempotencia de cierre, doble espera, propagación de error/pánico, orden entre productores.
- Riesgo: usuarios asumen garantías no ofrecidas.

### H2 — Errores de concurrencia mapeados como `NoSoportado`/mensajes genéricos (MEDIO)
- Evaluador usa `CausaError::NoSoportado { mensaje: ... }` para canal/tarea inexistente, cerrado, tarea falló, pánico, ya esperada. Dificulta manejo programático y diagnóstico estable.

### H3 — Sin cancelación / timeout / select (LÍMITE, esperado)
- No hay cancelar tarea, timeout en recibir, select entre canales. Aceptable si se documenta como no soportado.

### H4 — Posible competencia multi-receptor no especificada (MEDIO)
- `recibir` hace `remove(0)` bajo lock; varios receptores pueden competir. Comportamiento puede ser válido pero no está documentado como MPMC/competing consumers.

### H5 — `cerrar_canal` idempotente: observar semántica (BAJO)
- Test espera doble cierre OK. Confirmar que sea intencional y documentarlo (muchos APIs lo permiten; otros no).

### H6 — Backpressure / capacidad de canal ausente (LÍMITE)
- Canales son ilimitados en buffer (`Vec::push`). Puede causar crecimiento de memoria. No es bug, pero debe documentarse.

### H7 — Tareas comparten globals/salida/canales (RIESGO DE DISEÑO)
- VM comparte `globals` y `salida` con `Arc`/clonado según implementación. Puede haber carreras de datos a nivel de runtime si globals mutables no están sincronizados. Necesita auditoría específica de seguridad de memoria/estado.

### H8 — No hay async/await (LÍMITE)
- Concurrencia es por hilos OS bloqueantes, no async. Nombrar C2 como “concurrencia/async” en plan requiere aclarar alcance real: hoy concurrencia por hilos/canales.

### H9 — Pruebas de estrés/carreras limitadas (MEDIO)
- Hay determinismo repetido y multi-productor, pero faltan pruebas de alta contención, muchos canales/tareas, cierre bajo carrera, recibir concurrente, fuga de handles.

## 5. Evaluación contra C2

| Criterio C2 | Estado | Nota |
|---|---|---|
| Definir modelo: qué garantiza, qué no | **PARCIAL** | Modelo existe en código/tests; falta doc usuario clara |
| Pruebas de carreras, deadlocks, cancelación/errores | **PARCIAL** | Hay errores básicos y algo de repetición; faltan stress/carreras dirigidas |
| API pequeña y clara | **PARCIAL** | API pequeña sí; semántica/errores no totalmente claros/estables |
| Documentar límites | **PARCIAL** | Límites no están bien expuestos al usuario |

## 6. Slices recomendados

1. **C2.1 Doc de modelo de concurrencia**: garantías, no-garantías, bloqueo, FIFO, cierre, errores, aislamiento, límites (sin async, sin cancelación, buffer ilimitado, OS threads).
2. **C2.2 Diagnósticos de concurrencia**: evaluar códigos/causas específicas en vez de `NoSoportado` genérico (cambio cuidadoso por compatibilidad).
3. **C2.3 Tests de hardening**: muchos productores/receptores, cierre bajo contención, recibir concurrente, tareas que fallan, doble esperar, stress con aislamiento.
4. **C2.4 Auditoría de seguridad de estado compartido**: globals/salida/canales bajo tareas VM/TW; confirmar invariantes.

## 7. Fuera de alcance inmediato

- Async/await, scheduler, green threads.
- Cancelación cooperativa/preemptiva, timeouts, select.
- Canales tipados/bounded formales con API nueva.