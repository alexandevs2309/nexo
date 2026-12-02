# Concurrencia — Modelo actual (Fase 10 / C2.1)

> **Estado:** IMPLEMENTADO en subconjunto (Tree-Walk y VM), paridad cubierta por tests Fase 10.  
> **Alcance:** concurrencia por hilos OS + canales en memoria. **No es async/await ni scheduler verde.**

## 1. Primitivas

| Primitiva | Firma | Resultado | Errores observados |
|---|---|---|---|
| `iniciar_tarea(nombre)` | `texto -> entero` | id de tarea | función inexistente/no soportada |
| `esperar_tarea(id)` | `entero -> valor` | valor retornado por la tarea | tarea inexistente, ya esperada, tarea falló, pánico en tarea |
| `crear_canal()` | `() -> entero` | id de canal | - |
| `enviar(canal, valor)` | `entero, valor -> nulo` | nulo | canal inexistente, canal cerrado |
| `recibir(canal)` | `entero -> valor` | valor FIFO | canal inexistente, canal cerrado y vacío |
| `cerrar_canal(canal)` | `entero -> nulo` | nulo | canal inexistente |

## 2. Garantías (observadas / cubiertas por tests)

- **Aislamiento por ejecución top-level:** `instalar_contexto_ejecucion()` crea contexto fresco gestionado; ejecuciones paralelas no comparten ids/canales/tareas.
- **Propagación a tareas hijas:** tareas del mismo run heredan contexto de canales/tareas.
- **Canal FIFO:** mensajes se drenan en orden de inserción (`remove(0)`).
- **Recibir bloquea:** si buffer vacío y canal abierto, espera (`Condvar::wait`).
- **Cerrar desbloquea:** `cerrar_canal` marca cerrado y hace `notify_all`; receptores bloqueados despiertan y, si vacío, reciben error de canal cerrado y vacío.
- **Drenaje antes de error por cierre:** si hay mensajes en buffer, `recibir` los entrega aunque el canal esté cerrado.
- **Doble cierre:** idempotente (test Fase 10 lo espera).
- **Errores/pánicos de tarea:** `esperar_tarea` propaga fallo/pánico como error.

## 3. No-garantías / límites

- **No async/await:** modelo bloqueante con hilos OS.
- **No cancelación:** no hay API para cancelar tarea en curso.
- **No timeout/select:** `recibir` bloquea sin timeout; no hay select multiplexado.
- **Buffer ilimitado:** `enviar` no aplica backpressure/bounded capacity.
- **Orden entre productores:** no determinista cuando múltiples tareas envían concurrentemente; la suma/contenido puede verificarse, el orden no debe asumirse.
- **Multi-receptor:** varios receptores compiten por mensajes (cada mensaje se entrega a un receptor). No documentar como broadcast.
- **Estado compartido:** globals/salida/canales se comparten según implementación VM/TW. `Valor` clona superficialmente variantes con `Arc` interior (celdas/archivos/entornos de clausura/módulos); mutación concurrente sobre ese estado es avanzada y no endurecida. Usar canales como mecanismo principal de coordinación.
- **Diagnósticos:** varios errores de concurrencia se reportan hoy como `NoSoportado` con mensaje; códigos estables específicos son mejora pendiente (C2.2).
- **Escalabilidad:** cada tarea crea un hilo OS; no apto para miles de tareas livianas.

## 4. Ejemplo mínimo

```bsk
funcion worker() -> entero {
  enviar(0, 42)
  retornar 0
}

funcion main() -> entero {
  sea c = crear_canal()
  sea t = iniciar_tarea("worker")
  sea v = recibir(c)
  esperar_tarea(t)
  retornar v
}
```

## 5. Recomendaciones de uso

- Usar canales para comunicar datos entre tareas; evitar mutación compartida no sincronizada.
- Cerrar canales cuando no haya más productores, para desbloquear receptores.
- Tratar ids de canal/tarea como handles opacos del runtime actual.
- No depender de orden entre productores concurrentes.