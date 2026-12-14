# Registros de medición

Este directorio conserva los registros crudos producidos por el prototipo y los artefactos de análisis derivados. Los CSV originales no deben editarse.

- `measurements_*_rep<N>.csv`: mediciones por callback.
- `measurements_*_rep<N>.metadata.csv`: condiciones reales y contadores de eventos de cada ejecución.
- `run_summaries.csv`: estadísticos de cada repetición, generado por Python.
- `configuration_summaries.csv`: comparación de los resúmenes de las repeticiones, generado por Python.
- `quena_f0_windows.csv`: estimaciones F0 para documentar la fuente de la tabla; no son mediciones de rendimiento.

Para producir resúmenes, desde `pulsetable/` ejecutar `uv run tools/summarize_runs.py 'pulsetable-realtime/results/measurements_*.csv'`. El cálculo se agrupa por ejecución antes de comparar las repeticiones; no trata cada callback como experimento independiente.

## Informe de investigación

El directorio `tesis/` reúne las mediciones del informe, un resumen por ejecución,
un resumen por configuración y la figura de percentiles. El archivo
`mediciones.zip` contiene los CSV crudos y los metadatos del anfitrión.

Para regenerar los resúmenes y la figura, extraer el ZIP a un directorio y,
desde `pulsetable/`, ejecutar:

```bash
uv run tools/report_runs.py /ruta/a/los/csv pulsetable-realtime/results/tesis
```

La figura presenta la mediana de los P99 de las repeticiones para cada
configuración. El resumen tabular incluye además el máximo de trabajo y
el menor margen observado.


El archivo `estadisticos-complementarios.csv` añade la media, la mediana, el
P95 y el P99 de DSP y trabajo, agregados como medianas de las ejecuciones.
El máximo y el margen mínimo son extremos observados. La proporción usa el
total de bloques válidos por configuración. Se incluyen los conteos CPAL y el
primer tipo de error informado en la primera repetición con errores. ND
indica que los CSV del anfitrión no contienen xruns del servidor PipeWire.
