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

## Series anteriores de rendimiento temporal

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

## Evaluación retrospectiva del plan

Ejecuta `python tools/verificar_hipotesis.py` desde la raíz del repositorio.
Lee el ZIP histórico, muestra las doce configuraciones, identifica la línea
del máximo y los archivos con errores y evalúa ambos criterios sin redondear.
Si el proyecto Typst está en la carpeta superior, también coteja las doce
filas con `assets/resultados/validacion.csv`, fuente de la tabla 7 y la figura 5.
El comando funciona sin dispositivo de audio y sin dependencias externas.

La entrega usa la serie completa de `validacion/` con el instrumento de
`1fe40b0`, cuyo cronometraje terminaba al llenar el búfer de salida.
En `validacion.csv`, cuenta las filas con `umax <= 80` y `cpal == 0`.
Once de doce cumplen ambas condiciones. Las doce cumplen el límite de
tiempo. La combinación de ocho instancias y 256 frames registró dos
avisos en una misma repetición. Para evaluar el predominio se lee cada
ejecución por separado. Se observaron 35 de 36 favorables. El punto de
corte del 50 % define una mayoría. La hipótesis de predominio y el criterio
de estabilidad son retrospectivos. La cola binomial y el intervalo exacto
son ilustrativos porque no se acreditaron independencia y probabilidad común.

### Cálculo de la página 39 en GNU Octave

Desde la raíz de este repositorio ejecuta `octave-cli -q tools/binomial.m`.
No requiere el paquete statistics. Se comprobó con GNU Octave 11.3.0.
El programa lee el ZIP histórico, informa cada repetición por la salida de
error y escribe en la salida estándar el JSON de la tabla 11. Para comparar
con el proyecto Typst situado en el directorio superior, ejecuta

```bash
octave-cli -q tools/binomial.m > /tmp/binomial.json
cmp /tmp/binomial.json ../assets/resultados/binomial.json
```

El campo octave registra la versión del programa. La prueba unilateral
suma las probabilidades de 35 y 36 éxitos para p = 0,5. El límite inferior
de Clopper–Pearson se obtiene con la inversa de la beta incompleta regularizada.

## Protocolo posterior para una serie independiente

El piloto de duración se completó y la siguiente serie se interrumpió
antes de cubrir las doce configuraciones. Esas capturas no forman parte
del plan ni se publican como una validación completa.

El [protocolo conjunto](VALIDACION_CONJUNTA.md) se fijó en `ee2a2c7`
antes de medir. Esta versión amplió el cronometraje hasta la preparación
del registro en la cola. La escritura de la duración, la publicación y el
retorno siguen fuera del intervalo. Para analizar una futura serie completa con ambos ZIP en la carpeta
indicada, desde la raíz del repositorio, ejecuta

```bash
python -m unittest discover -s tools
python tools/analizar_conjunta.py pulsetable-realtime/results/conjunta
```

El análisis comprueba los doce ensayos del piloto y las 36 ejecuciones
de la serie conjunta. Elige la duración a partir del piloto y clasifica
cada configuración sin redondear. Los resultados históricos se mantienen
en directorios independientes.

### Repetir la captura en Linux con PipeWire

Se necesitan `pw-top`, `pw-metadata`, `stdbuf` y `zip`. El script cambia
el quantum del servidor durante las mediciones y restaura el anterior al
salir. Evita otras sesiones de audio. Usa un directorio nuevo en cada serie.

```bash
set -e
cargo build --locked --release -p pulsetable-realtime
base=$(mktemp -d)
mkdir "$base/datos"
bash tools/serie_conjunta.sh piloto "$base/piloto"
(cd "$base/piloto" && zip -q "$base/datos/piloto.zip" *s/*.csv)
duracion=$(python tools/analizar_conjunta.py "$base/datos" --solo-piloto)
bash tools/serie_conjunta.sh validacion "$base/serie" "$duracion"
(cd "$base/serie/${duracion}s" && zip -q "$base/datos/mediciones.zip" *.csv)
python tools/analizar_conjunta.py "$base/datos"
python tools/monitor_conjunto.py "$base/piloto" "$base/serie" "$base/datos"
```

En el equipo de medición se empleó Clang 21. Cuando coexisten varias
versiones se puede seleccionar la instalación antes de compilar con
`export LIBCLANG_PATH=/usr/lib/llvm21/lib PATH=/usr/lib/llvm21/bin:$PATH BINDGEN_EXTRA_CLANG_ARGS=-resource-dir=/usr/lib/llvm21/lib/clang/21`.

Las capturas completas de `pw-top` pueden contener los nombres de otras
aplicaciones. Solo se publican las lecturas del nodo activo del prototipo
en `pw-top.csv` y el resumen en `monitor.csv`. El máximo del contador ERR
incluye el periodo de calentamiento y se interpreta por separado de CPAL.
