//! Núcleo DSP de síntesis por pulsetables.
//!
//! Este crate no depende de CPAL, PipeWire, VST3 ni de interfaces gráficas.
//! Contiene únicamente la tabla de pulsos, el oscilador, las utilidades WAV
//! necesarias para preparar la tabla fuera del callback y una extensión
//! opcional de filtrado de primer orden.

pub mod filter;
pub mod oscillator;
pub mod pulsetable;
pub mod wav;

pub use filter::OnePoleLowpass;
pub use oscillator::PulseOscillator;
pub use pulsetable::PulseTable;
