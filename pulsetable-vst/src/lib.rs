//! Complemento VST3/CLAP de síntesis por pulsetables.
//!
//! Pieza de integración futura: reutiliza el núcleo DSP del prototipo
//! experimental sin modificarlo. No forma parte del alcance del informe.

mod editor;

use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;
use pulsetable_dsp::wav::read_wav_mono_from_bytes;
use pulsetable_dsp::{PulseOscillator, PulseTable};
use std::num::NonZeroU32;
use std::sync::Arc;

/// Tabla de prueba incluida en el binario para que el plugin funcione sin
/// depender de archivos externos. Se sustituye por una tabla de quena cuando
/// se disponga de la grabación.
const PULSE_WAV: &[u8] = include_bytes!("../../pulsetable-realtime/data/pulse_table.wav");

fn default_table() -> PulseTable {
    let wav = read_wav_mono_from_bytes(PULSE_WAV)
        .expect("la tabla incluida en el plugin debe ser un WAV válido");
    PulseTable::new(wav.samples, 440.0, "tabla sintética incluida").expect("tabla válida")
}

pub struct PulsetableVst {
    params: Arc<PulsetableParams>,
    sample_rate: f32,
    table: PulseTable,
    oscillator: Option<PulseOscillator>,
}

#[derive(Params)]
pub(crate) struct PulsetableParams {
    #[persist = "editor-state"]
    editor_state: Arc<ViziaState>,

    #[id = "freq"]
    pub frequency: FloatParam,

    #[id = "gain"]
    pub gain: FloatParam,
}

impl Default for PulsetableVst {
    fn default() -> Self {
        Self {
            params: Arc::new(PulsetableParams::default()),
            sample_rate: 48_000.0,
            table: default_table(),
            oscillator: None,
        }
    }
}

impl Default for PulsetableParams {
    fn default() -> Self {
        Self {
            editor_state: editor::default_state(),
            frequency: FloatParam::new(
                "Frequency",
                440.0,
                FloatRange::Skewed {
                    min: 20.0,
                    max: 4000.0,
                    factor: FloatRange::skew_factor(-2.0),
                },
            )
            .with_smoother(SmoothingStyle::Linear(10.0))
            .with_unit(" Hz")
            .with_value_to_string(formatters::v2s_f32_hz_then_khz(0))
            .with_string_to_value(formatters::s2v_f32_hz_then_khz()),
            gain: FloatParam::new("Gain", -12.0, FloatRange::Linear { min: -60.0, max: 0.0 })
                .with_smoother(SmoothingStyle::Linear(20.0))
                .with_unit(" dB")
                .with_value_to_string(formatters::v2s_f32_gain_to_db(1))
                .with_string_to_value(formatters::s2v_f32_gain_to_db()),
        }
    }
}

impl Plugin for PulsetableVst {
    const NAME: &'static str = "Pulsetable DSP";
    const VENDOR: &'static str = "Investigación DSP";
    const URL: &'static str = "https://github.com/robbert-vdh/nih-plug";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: None,
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: None,
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    const MIDI_INPUT: MidiConfig = MidiConfig::None;
    const SAMPLE_ACCURATE_AUTOMATION: bool = true;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(
            self.params.clone(),
            self.table.samples_arc(),
            self.params.editor_state.clone(),
        )
    }

    fn initialize(
        &mut self,
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        self.sample_rate = buffer_config.sample_rate;
        self.oscillator = Some(PulseOscillator::new(
            self.table.clone(),
            self.sample_rate,
        ));
        true
    }

    fn reset(&mut self) {
        if let Some(oscillator) = &mut self.oscillator {
            oscillator.reset();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        _context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(oscillator) = self.oscillator.as_mut() else {
            return ProcessStatus::Normal;
        };

        for channel_samples in buffer.iter_samples() {
            let frequency = self.params.frequency.smoothed.next();
            let gain = util::db_to_gain_fast(self.params.gain.smoothed.next());
            oscillator.set_frequency(frequency);
            let sample = oscillator.next_sample() * gain;

            for output in channel_samples {
                *output = sample;
            }
        }

        // Generador continuo: no depende de eventos MIDI.
        ProcessStatus::KeepAlive
    }
}

impl ClapPlugin for PulsetableVst {
    const CLAP_ID: &'static str = "com.investigacion.pulsetable-dsp";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("Oscilador experimental de síntesis por pulsetables");
    const CLAP_MANUAL_URL: Option<&'static str> = Some(Self::URL);
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Synthesizer,
        ClapFeature::Mono,
        ClapFeature::Stereo,
        ClapFeature::Utility,
    ];
}

impl Vst3Plugin for PulsetableVst {
    const VST3_CLASS_ID: [u8; 16] = *b"PulsetableDSP001";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Synth, Vst3SubCategory::Tools];
}

nih_export_clap!(PulsetableVst);
nih_export_vst3!(PulsetableVst);
