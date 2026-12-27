# Gate Web → Framework (orden de proyecto)

Estado: **ACTIVO** (orden explícita del usuario, 2026-12-27).

## Orden
**No avanzar a “framework” hasta cerrar estos 4 puntos.**

## Puntos obligatorios (pendientes de cierre)

1. **Conexión web aún básica (pulirla)**
   - Cerrar: ABI web estable y documentada (ejecutar/invocar, args, errores, salida), pruebas de contrato, sin comportamiento ambiguo.
   - Evidencia mínima: spec estable + smoke/tests + demo funcionando con ABI documentada.

2. **No hay sistema de eventos/componentes dentro del lenguaje; hoy JS hace de puente**
   - Cerrar: definir e implementar un modelo mínimo de eventos/componentes (o puente formal) con contrato claro.
   - Evidencia mínima: spec del modelo + implementación mínima + demo interactiva reproducible.

3. **No hay estructura de proyecto web (plantilla, build, organización)**
   - Cerrar: plantilla de proyecto web, comando/flujo de build, estructura de carpetas y guía de uso.
   - Evidencia mínima: plantilla en repo + build reproducible + README/guía.

4. **Falta definir bien límites (async, estado, render) para que no salga frágil**
   - Cerrar: documento de límites y decisiones (async, estado, render, errores, capacidades host).
   - Evidencia mínima: spec/ADR con decisiones explícitas y demos que respeten esos límites.

## Regla
- Se puede seguir con trabajo base web (compatibilidad, docs, demos, empaquetado, CI) solo si no se presenta como “framework”.
- “Framework” se considera iniciado/comunicado solo cuando los 4 puntos tengan evidencia.
