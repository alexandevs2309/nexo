# Límites de runtime (C5.1)

> **Estado:** Documentación de límites observados/implementados. No es contrato exhaustivo; verificar contra código/tests para casos críticos.

## 1. Ejecución

| Límite | Valor/Comportamiento observado | Evidencia |
|---|---:|---|
| Iteraciones `mientras` | `100_000` (`LIMITE_ITERACIONES`) | `prototipo/src/evaluador.rs` constante y chequeos |
| Recursión/stack | Dependiente de host/runtime Rust; no hay límite BASILISCO explícito documentado aquí | comportamiento de ejecución |
| Tiempo de ejecución | Sin timeout global por defecto en runtime | no observado timeout global |

## 2. Concurrencia

| Área | Límite/Comportamiento | Nota |
|---|---|---|
| Tareas | Hilos OS (`std::thread::spawn`) | No apto para miles de tareas livianas |
| Canales | Buffer `Vec` en memoria, sin bound/backpressure | Puede crecer con productores rápidos |
| `recibir` | Bloqueante sin timeout | No hay select/timeout |
| Cancelación | No soportada | esperar/join o cierre de canal según patrón |

## 3. I/O y red

| Área | Límite/Comportamiento | Nota |
|---|---|---|
| Archivos | Depende de SO/permisos; validación de ruta inconsistente (`abrir` vs helpers) | ver N6 |
| HTTP cliente | `ureq` bloqueante; sin timeout/status/headers configurables por API BASILISCO | C3 |
| Tamaño respuesta/cuerpo | No limitado explícitamente por API BASILISCO; depende de memoria/ureq | riesgo de memoria |

## 4. FFI

| Área | Límite/Comportamiento | Nota |
|---|---|---|
| ABI | C ABI, sin sandbox | UB/crash nativo posible |
| Tipos | Subconjunto (entero/real/decimal/texto; retornos limitados) | ver `ffi-abi.md` |
| Firma | No validada contra símbolo C real | mismatch => UB |

## 5. Recomendación operativa

- Tratar límites como reales: validar entradas, evitar bucles no acotados, limitar concurrencia y tamaño de datos.
- Antes de elevar claims de producción, agregar pruebas de estrés/límites por dominio.