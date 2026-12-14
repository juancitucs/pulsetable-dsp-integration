# Arquitectura del procesamiento

```text
  WAV de periodo / tabla sintética     frecuencia y amplitud (CLI)
            |                                  |
            v                                  v
   +-------------------+            +---------------------+
   |  Carga de tabla   |            | Parámetros atómicos |
   |  (antes del audio)|            | (sin bloqueos)      |
   +-------------------+            +---------------------+
            |                                  |
            v                                  v
   +--------------------------------------------------+
   |   pulsetable-dsp: oscilador por pulsetables       |
   |   acumulador de fase -> lectura interpolada      |
   +--------------------------------------------------+
            |  generate_into(frames, closure)
            v
   +--------------------------------------------------+
   |   Callback CPAL (hilo de tiempo real)             |
   |   tiempos DSP/trabajo + push en ring buffer (rtrb)       |
   +--------------------------------------------------+
        |                                      |
        v                                      v
   PipeWire -> salida analógica       hilo de registro -> CSV crudo y metadatos
```

## Flujo de una muestra

1. El acumulador `phase` avanza `f / f_s · N` muestras.
2. Se calcula el índice entero y la fracción.
3. Se interpola linealmente entre dos muestras de la tabla.
4. Se aplica la amplitud y se escribe en todos los canales.

## por qué esta separación

- La extracción de periodos, la preparación de la figura y el resumen estadístico se implementan en Python con `uv`, fuera del callback.
- El callback no conoce CSV, consola ni análisis estadístico: escribe muestras y publica una medición pequeña y `Copy`. El intervalo registrado termina antes de crear/publicar la telemetría.
- El mismo núcleo se usa en el plugin VST3/CLAP mediante un adaptador delgado.

## Extensión opcional

`OnePoleLowpass` puede insertarse después del oscilador. El coeficiente se
calcula fuera del callback; dentro solo se ejecutan dos multiplicaciones y una
suma por muestra. Su costo debe medirse como una segunda prueba, no como parte
del núcleo.
