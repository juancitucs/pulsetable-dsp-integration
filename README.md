# Síntesis por pulsetables en tiempo real

El proyecto separa el procesamiento medido de las tareas de preparación y análisis:

| Parte | Lenguaje | Motivo |
| --- | --- | --- |
| Núcleo DSP, callback CPAL y host PipeWire | Rust | Es el objeto cuyo comportamiento temporal se mide y el callback requiere trabajo acotado. |
| Extracción de ciclos, análisis de grabación y estadística de CSV | Python con `uv` | Son tareas fuera de línea; conviene usar NumPy/Matplotlib y scripts reproducibles. |
| Plugin VST3/CLAP y GUI | Rust | Reutiliza el DSP y depende de NIH-plug/VIZIA. |

## Requisitos

- Rust 1.85 o superior.
- Python 3.11 o superior y `uv`.
- Linux con PipeWire y un dispositivo de salida para las mediciones.
- Herramientas C/C++ y dependencias de VIZIA solo para compilar el plugin.

## Preparar entorno Python

Desde `pulsetable/`:

```bash
uv sync
uv run tools/extract_pulse.py QUENA.wav pulsetable-realtime/data/quena_pulse_table.wav \
  --frequency 519.22 --periods 8
uv run tools/analyze_quena.py
```

La extracción promedia ciclos alineados respecto del periodo estimado y guarda un WAV mono PCM. El análisis genera el registro de frecuencia por ventana y una figura del periodo y la tabla. No participa del callback ni de las mediciones de rendimiento.

## Compilar y medir

En Linux se necesitan las cabeceras de PipeWire y ALSA, `pkg-config`, un
compilador de C y libclang para generar los enlaces Rust. Si hay varias
versiones de libclang instaladas, se puede elegir una con `LIBCLANG_PATH`.
La compilación de la serie del informe se verificó con libclang 21 y
PipeWire 1.6.12.


```bash
cargo build --release --manifest-path Cargo.toml -p pulsetable-realtime
cargo run --release --manifest-path Cargo.toml -p pulsetable-realtime -- \
  --table pulsetable-realtime/data/quena_pulse_table.wav \
  --table-frequency 519.22 --frequency 519.22 --sample-rate 48000 \
  --buffer-size 128 --instances 1 --duration 30 --warmup 5 --repetitions 3
```

Los CSV crudos y sus archivos de metadatos quedan en `pulsetable-realtime/results/`, con nombres que incluyen frecuencia solicitada, frames, instancias y repetición. Después de recopilar las pruebas, calcular estadísticas con:

```bash
uv run tools/summarize_runs.py 'pulsetable-realtime/results/measurements_*.csv' \
  --output pulsetable-realtime/results/run_summaries.csv \
  --configuration-output pulsetable-realtime/results/configuration_summaries.csv
```

Se resumen primero los bloques de cada ejecución y después se comparan las repeticiones. La estadística de Python queda fuera de Rust y no afecta al tiempo del callback.

## Workspace Rust

- `pulsetable-dsp`: núcleo DSP desacoplado de la interfaz de audio.
- `pulsetable-realtime`: integración CPAL/PipeWire y captura de registros crudos.
- `pulsetable-vst`: plugin complementario VST3/CLAP con GUI, no medido en el informe.
- `xtask`: empaquetado requerido por NIH-plug.

La captura del callback sigue en Rust porque es la implementación experimental. La preparación del WAV y el análisis estadístico se hacen en Python.


## Datos del informe

El [protocolo de pruebas](pulsetable-realtime/docs/TEST_PROTOCOL.md) documenta
las doce configuraciones. El [directorio de resultados](pulsetable-realtime/results/)
incluye el archivo de mediciones y los resúmenes de la tesis. Las nuevas
mediciones locales quedan excluidas de Git por defecto.

## Licencia del código

El código se distribuye bajo [MIT](LICENSE-MIT) o [Apache 2.0](LICENSE-APACHE),
según elijas, tal como declara el workspace en `Cargo.toml`.

## Evaluación del rendimiento temporal

El [protocolo de validación](VALIDACION.md) fija el criterio del 80 % y
documenta las capturas interrumpidas. El primer conjunto se analiza por
separado porque la hipótesis se formuló después de conocer esos datos.
Para reproducir las tablas de máximos basta Python 3.11 o posterior.

```bash
python -m unittest discover -s tools
python tools/evaluar_serie.py pulsetable-realtime/results/tesis/mediciones.zip preliminar.csv
python tools/evaluar_serie.py pulsetable-realtime/results/validacion/mediciones.zip validacion.csv
```

Cada ZIP contiene 36 CSV de bloques y 36 de metadatos. El programa exige
los doce pares de carga y sus tres repeticiones. Comprueba los frames
recibidos, la tasa, los canales y la cobertura del registro. Calcula el
porcentaje por bloque antes de buscar el máximo. La columna `agotados`
cuenta intervalos con uso de al menos el 100 %. La columna `cpal` resume
notificaciones de la biblioteca. Ninguna mide xruns del servidor.

Para obtener otra serie, compila el anfitrión en modo release y ejecuta
`bash tools/validar.sh results-validacion` desde la raíz del proyecto.
El proceso dura unos 21 minutos y modifica temporalmente el quantum de
todo el servidor PipeWire. Evita grabar o reproducir audio durante la prueba.
Para empaquetar una serie verificada usa
`zip -j mediciones.zip results-validacion/*.csv` con un nombre de archivo nuevo.
