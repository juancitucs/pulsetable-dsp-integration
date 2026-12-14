# pulsetable-vst

Complemento **VST3 y CLAP** construido con [NIH-plug](https://github.com/robbert-vdh/nih-plug),
un framework moderno de plugins en Rust, e interfaz **VIZIA**. Reutiliza el
mismo núcleo DSP (`pulsetable-dsp`) que el prototipo de medición.

> Este crate es una pieza de integración futura. No forma parte del alcance
> del informe de investigación: allí el prototipo evaluado es el host CPAL.

## Características

- Oscilador por pulsetables con tabla de un periodo incluida en el binario.
- Parámetros suavizados: frecuencia fundamental y ganancia.
- Visualización de la forma de onda de la tabla en la interfaz.
- Sin MIDI, sin polifonía y sin reverberación.
- Generación continua (`ProcessStatus::KeepAlive`).

## Compilación

```bash
cd pulsetable
cargo build --release -p pulsetable-vst
```

El artefacto se genera en `target/release/libpulsetable_vst.so`.

## Empaquetado e instalación

Este workspace incluye un `xtask` que usa el empaquetador de NIH-plug. Desde
la raíz del workspace:

```bash
cargo xtask bundle pulsetable-vst --release
```

Los bundles se generan en `target/bundled/` (`pulsetable-vst.vst3` y
`pulsetable-vst.clap`). Posteriormente se copian al directorio de plugins del
sistema, por ejemplo `~/.vst3/` para VST3 y `~/.clap/` para CLAP.

El empaquetado ya se verificó en este entorno: ambos bundles se crearon
correctamente en modo release.

La revisión de NIH-plug está fijada en `Cargo.toml` para que la compilación sea
reproducible.

## Sustituir la tabla

La tabla incluida (`../pulsetable-realtime/data/pulse_table.wav`) es sintética.
Para usar una quena, prepara un WAV de un periodo con
`uv run tools/extract_pulse.py` desde `pulsetable/` y reemplaza ese archivo;
la ruta de `include_bytes!` se actualiza en `src/lib.rs`. La preparación ocurre
fuera del plugin y del callback.
