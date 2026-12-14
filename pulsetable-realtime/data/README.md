# Tablas de pulsos

- `pulse_table.wav`: pulso sintético de control.
- `quena_pulse_table.wav`: periodo mono de 85 muestras extraído de `../../QUENA.wav`, PCM estéreo de entrada a 24 bits y 44,1 kHz.

La frecuencia de referencia de 519,22 Hz se estimó por autocorrelación en 34 ventanas Hann de 4096 muestras. El registro por ventana está en `../results/quena_f0_windows.csv`. La extracción promedia ocho ciclos sobre una rejilla de fase común definida por el periodo estimado; el resultado se normaliza a pico 0,95. La fase está alineada respecto de esa estimación, cuya incertidumbre limita la alineación real.

La extracción, fuera de Rust y del callback, se reproduce desde `pulsetable/`:

```bash
uv run tools/extract_pulse.py QUENA.wav pulsetable-realtime/data/quena_pulse_table.wav \
  --frequency 519.22 --periods 8
uv run tools/analyze_quena.py
```

La figura `../assets/quena_pulse_period.pdf` muestra el periodo y la tabla. No es una evaluación tímbrica ni de rendimiento.
