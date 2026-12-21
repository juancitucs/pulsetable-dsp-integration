# Protocolo de validación temporal

Se fija antes de la segunda serie. La primera serie (tesis) es preliminar.
Hipótesis descriptiva: el trabajo instrumentado del prototipo utiliza como
máximo el 80 % del tiempo disponible en cada una de las doce configuraciones.
El umbral adapta el ensayo fuera de línea de Michon et al. (2025), sección 4.1,
https://doi.org/10.3389/frsip.2025.1522604 al máximo por bloque.

Ejecutar `bash tools/validar.sh results-validacion` una sola vez con el
binario release y PipeWire. Tres repeticiones de 30 s tras 5 s de calentamiento
para cada combinación de 1, 8 y 32 instancias con 128, 256, 512 y 1024 frames.
Se conserva la instrumentación. Para evitar un tono audible prolongado se
reduce la amplitud de 0,25 a 0,000001 en toda la segunda serie, manteniendo
la generación de señal no nula. Analizar las dos series por separado.

Verificar los metadatos, 48 kHz, frames efectivos, tres repeticiones completas
y registros perdidos. Conservar todos los bloques, incluidos los extremos.
Si faltan datos o las condiciones no se cumplen, informar la incidencia antes
de interpretar. Calcular 100 × work_us × sample_rate / (frames × 10⁶) por
bloque y tomar el máximo de las tres repeticiones sin redondeo previo.
Bueno si el máximo es ≤ 80 %, no favorable si es mayor. La hipótesis requiere
12 de 12 buenas. El 100 % agota el presupuesto nominal. El tiempo termina
antes de publicar telemetría y no mide la continuidad del servidor.

En el primer intento el servidor imponía 512 frames al solicitar 128.
Se interrumpió por incumplimiento del tamaño, sin usar esa captura parcial
para evaluar la hipótesis. El script fija temporalmente el quantum de PipeWire
para cada condición y restaura el valor previo al terminar. Este ajuste afecta
a todo el servidor durante la serie.

## Incidencias durante la validación

PipeWire se reinició a las 22:45:26 del 20 de diciembre de 2026 (hora local).
La segunda repetición de 1 instancia y 1024 frames registró StreamInvalidated
y quedó interrumpida. Para completar las tres repeticiones se repetirá esa
ejecución tras la serie. Se aplica esta regla a toda captura con invalidación
del flujo, independientemente de sus tiempos. Se conservarán los archivos
interrumpidos y se comprobará por separado el máximo al incluir sus bloques.
