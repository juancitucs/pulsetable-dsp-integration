# Protocolo de rendimiento y estabilidad observada

Se registra antes del piloto de duración y de la serie conjunta. Las series
anteriores (tesis y validacion) se conservan sin cambios. El criterio de
estabilidad se aplica a ellas solo de forma retrospectiva.

## Decisión por configuración

La hipótesis exige que las doce configuraciones cumplan simultáneamente
dos condiciones en sus tres ejecuciones completas.

1. El máximo de 100 × work_us × sample_rate / (frames × 1 000 000)
   sobre todos los bloques válidos debe ser menor o igual al 80 %, sin
   redondear. Se adapta el umbral de Michon et al. (2025).
2. La suma de cpal_errors debe ser cero. Se incluyen todos los tipos
   y no se vuelven a sumar los xruns, que son un subconjunto.

Una sola configuración que incumpla cualquiera de las condiciones impide
respaldar la hipótesis conjunta. Se informarán también los intentos excluidos.
Los contadores ERR de pw-top serán complementarios. Pueden incluir errores
ajenos al sintetizador. No se sumarán a los avisos de CPAL.

## Instrumento y controles

Binario release, tabla de quena de 85 muestras, referencia de 519,22 Hz,
amplitud 0,000001, salida estéreo F32 a 48 kHz, CPAL con PipeWire.
El intervalo work_us empieza al entrar al callback. Incluye la preparación
del registro en la cola. La última lectura del reloj precede a la escritura
del propio tiempo, la publicación de la entrada y el retorno. Las series
anteriores terminaban al llenar el búfer. No se mezclarán sus registros.

## Piloto y elección de duración

Probar 32 instancias y 128 frames, condición de mayor uso relativo anterior.
Medir por separado 15, 30, 60 y 120 s, tres veces cada duración, con 5 s
de calentamiento excluido por ejecución. Comparar los extremos de los tres
máximos y el recuento de errores por duración. Conservar 30 s como ventana
común del protocolo anterior si 60 y 120 s mantienen el mismo resultado
por dimensión que 30 s. Si alguna clasificación difiere o aparece algún
error o exceso en las ventanas largas, ampliar a 120 s. El piloto no se
incorpora a la validación. No se pretende demostrar una duración óptima.

## Serie independiente

Cruzar 1, 8 y 32 instancias con 128, 256, 512 y 1024 frames. Tres
repeticiones por combinación con la duración elegida y 5 s previos de
calentamiento. No repetir por máximos elevados ni por avisos en ejecuciones
completas. Si se invalida el flujo, el tamaño efectivo difiere del solicitado,
hay descartes de telemetría o la captura queda incompleta, conservar la
incidencia por separado, investigar y repetir la captura afectada.
Se revisará si los frames registrados equivalen a la duración nominal con
una tolerancia de 0,15 s como alarma de integridad, sin excluir automáticamente
por este diagnóstico. Guardar por separado el piloto, la serie y los intentos.
