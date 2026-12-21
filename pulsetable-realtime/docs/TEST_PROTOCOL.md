# Protocolo de pruebas preliminares

Para la segunda serie, consultar el [protocolo de validación](../../VALIDACION.md).
## Condiciones

- Compilación del prototipo en modo release.
- Frecuencia solicitada: 48 kHz.
- Host CPAL PipeWire nativo; quantum 1024 solo como dato de configuración del servidor.
- Dispositivo previsto: AMD ALC256 integrado.
- Tabla cargada antes de iniciar el flujo.
- Sin filtro ni otras etapas DSP en el experimento principal.

## Matriz

| Instancias / frames | 128 | 256 | 512 | 1024 |
| --- | --- | --- | --- | --- |
| 1 | C1 | C2 | C3 | C4 |
| 8 | C5 | C6 | C7 | C8 |
| 32 | C9 | C10 | C11 | C12 |

Cada celda corresponde a tres ejecuciones completas, cada una con cinco
segundos de calentamiento y 30 segundos de medición. Las ejecuciones, no los
callbacks individuales, son las repeticiones experimentales.

## Procedimiento

Ejecutar las combinaciones desde el workspace `pulsetable/`:

```bash
for instances in 1 8 32; do
  for block in 128 256 512 1024; do
    cargo run --release -p pulsetable-realtime -- \
      --table pulsetable-realtime/data/quena_pulse_table.wav \
      --table-frequency 519.22 --sample-rate 48000 \
      --buffer-size "$block" --instances "$instances" \
      --frequency 519.22 --amplitude 0.25 --warmup 5 --duration 30 \
      --repetitions 3
  done
done
```

La aplicación selecciona el host nativo PipeWire. Si el host rechaza frecuencia
o tamaño solicitado, la configuración no se sustituye silenciosamente. Se
registran frecuencia real, frames efectivos, canales, host, backend, formato,
dispositivo y contadores de errores CPAL. Los xruns de PipeWire se documentan
con evidencia del servidor por separado.

## Mediciones y análisis

El CSV crudo guarda `dsp_us`, `work_us`, frames, canales y frecuencia real. El
intervalo `work_us` cubre la lectura de parámetros y la generación/conversión
hasta llenar el búfer. Excluye el cálculo del registro y su publicación en el
ring buffer; no representa la duración integral del callback. Su comparación
con el presupuesto es un indicador operacional, no una prueba concluyente de
cumplimiento total.

Después de ejecutar la matriz, analizar los CSV desde `pulsetable/`:

```bash
uv run tools/summarize_runs.py 'pulsetable-realtime/results/measurements_*.csv'
```

El script calcula estadísticas dentro de cada ejecución y después compara los
resúmenes entre las tres repeticiones. Los errores CPAL, sus errores tipo Xrun y
los registros de telemetría descartados se conservan en los archivos
`*.metadata.csv`. Los xruns de PipeWire son otra fuente y no se infieren a
partir de esos contadores.

La ausencia de intervalos que alcancen el presupuesto, o de eventos informados,
no garantiza tiempo real bajo otras cargas o condiciones del sistema. Los
resultados describen solo el prototipo, el equipo y las configuraciones
ensayadas.
