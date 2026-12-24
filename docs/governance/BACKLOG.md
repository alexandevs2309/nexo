# Backlog BASILISCO

Las ideas se registran aquí para no interrumpir la tarea activa. No autorizan implementación.

| ID | Idea | Beneficio | Dependencias | Fase probable | Prioridad | Estado |
|---|---|---|---|---|---|---|

Estados: CAPTURED, TRIAGED, READY, DROPPED. Pasar a READY requiere decisión del responsable.
| BL-001 | Cerrar divergencias `analizar` vs `run` (ISS-001..005) con contrato claro | Más confianza estática y menos sorpresas en ejecución | Decidir si semántico compartido aplica en gate de run/VM o solo en `analizar` | 01+ (mantenimiento P1) | P1 | TRIAGED |
| BL-002 | Modelo formal de memoria/recursos (GAP-011) | Base para multipropósito y FFI/IO segura | ADR + spec | 06+ | P1 | CAPTURED |
| BL-003 | Stdlib multipropósito estable (fs/red/proceso/json/colecciones) con API documentada | Usabilidad real | Semántica/tipos estables | 09+ | P1 | CAPTURED |
| BL-004 | Madurar tooling (LSP/DAP/linter/debugger) | DX de producción | Núcleo estable | 13+ | P2 | CAPTURED |
