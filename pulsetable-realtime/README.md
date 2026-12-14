# pulsetable-realtime

Integración del núcleo DSP con CPAL para las pruebas de audio. Rust solicita una configuración, procesa bloques y registra mediciones crudas; las estadísticas se calculan después con Python y `uv`.

## Opciones principales

```
--table <ruta>            WAV mono de un periodo ya preparado
--synthetic               tabla sintética
--table-frequency <Hz>    frecuencia de referencia [440]
--frequency <Hz>          frecuencia de salida [440]
--amplitude <0..1>        amplitud lineal [0.25]
--sample-rate <Hz>        frecuencia solicitada [48000]
--buffer-size <frames>    bloque solicitado [128]
--instances <n>           osciladores simultáneos [1, 8 o 32]
--duration <s>            medición por ejecución [30]
--warmup <s>              calentamiento [5]
--repetitions <n>         repeticiones [1]
--csv <ruta>              prefijo para CSV de registros
```

La preparación y extracción de la tabla se realiza con `uv run tools/extract_pulse.py` desde el directorio `pulsetable/`. El análisis estadístico se realiza con `uv run tools/summarize_runs.py`.

## Registros

Cada ejecución produce un CSV crudo (`dsp_us`, `work_us`, `frames`, `channels`, `sample_rate`) y un CSV de metadatos con frecuencia real, host, backend, dispositivo, errores CPAL, errores CPAL tipo `Xrun` y registros descartados. El nombre incluye la frecuencia y el tamaño solicitados, las instancias y la repetición. Los xruns de PipeWire requieren observación externa; no se infieren de CPAL.

## Interpretación de tiempos

| Medición | Alcance |
| --- | --- |
| `dsp_us` | Generación y suma de muestras del núcleo. |
| `work_us` | Desde la lectura de parámetros hasta el llenado/conversión del búfer. Excluye la construcción del registro y su publicación en el ring buffer. |
| Presupuesto | `frames / sample_rate`, calculado después del experimento. |

`work_us` es un intervalo instrumentado parcial, no el tiempo integral del callback. Su comparación con el presupuesto es solo descriptiva y no demuestra por sí sola que el callback completo haya terminado dentro del plazo.

El callback no asigna memoria, no usa mutex, no imprime ni escribe archivos. El ring buffer SPSC preasignado lleva las mediciones al hilo registrador.

## Protocolo

Ver `docs/TEST_PROTOCOL.md`. El experimento cruza 1, 8 y 32 instancias con 128, 256, 512 y 1024 frames, con tres ejecuciones por configuración.
