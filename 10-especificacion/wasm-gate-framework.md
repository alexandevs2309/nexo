# Gate Web → Framework (orden de proyecto)

Estado: **CERRADO** (orden explícita del usuario, 2026-12-27; 4/4 puntos cerrados).

## Orden
**No avanzar a “framework” hasta cerrar estos 4 puntos.**

## Puntos obligatorios (pendientes de cierre)

1. **Conexión web aún básica (pulirla)** — **CERRADO (2026-12-27)**
   - Cerrar: ABI web estable y documentada (ejecutar/invocar, args, errores, salida), pruebas de contrato, sin comportamiento ambiguo.
   - Evidencia: `10-especificacion/wasm-abi-web-v1.md`; smoke `SMOKE ABI OK` (`prototipo/web/smoke-abi.mjs`); demo `prototipo/web/index.html` (WASM cliente) ejecutada OK; CI en verde (confirmado por usuario).

2. **No hay sistema de eventos/componentes dentro del lenguaje; hoy JS hace de puente** — **CERRADO (2026-12-27)**
   - Cerrar: definir e implementar un modelo mínimo de eventos/componentes (o puente formal) con contrato claro.
   - Evidencia: `10-especificacion/wasm-eventos-componentes.md`; runtime `prototipo/web/framework.js`; demo interactiva `prototipo/web/componentes-demo.html` (confirmada por usuario).

3. **No hay estructura de proyecto web (plantilla, build, organización)** — **CERRADO (2026-12-27)**
   - Cerrar: plantilla de proyecto web, comando/flujo de build, estructura de carpetas y guía de uso.
   - Evidencia: `prototipo/plantillas/web/` (index.html, main.js, app.bsk, framework.js, build.sh, README.md); verificación local por usuario (plantilla copiada y ejecutada).

4. **Falta definir bien límites (async, estado, render) para que no salga frágil** — **CERRADO (2026-12-27)**
   - Cerrar: documento de límites y decisiones (async, estado, render, errores, capacidades host).
   - Evidencia: `10-especificacion/wasm-limites-v1.md`; demos `prototipo/web/demo-fetch-async.html`, `prototipo/web/componentes-demo.html`, `prototipo/web/app.html` (confirmación de cierre por usuario).

## Regla
- Se puede seguir con trabajo base web (compatibilidad, docs, demos, empaquetado, CI) solo si no se presenta como “framework”.
- “Framework” se considera iniciado/comunicado solo cuando los 4 puntos tengan evidencia.
