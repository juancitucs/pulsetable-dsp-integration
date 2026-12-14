use crate::pulsetable::PulseTable;

/// Oscilador por pulsetables con acumulador de fase y lectura interpolada.
///
/// Toda la operación por muestra es aritmética y lecturas de la tabla: no
/// hay asignaciones, bloqueos, E/S ni esperas. Los parámetros se actualizan
/// con métodos triviales antes de procesar un bloque.
pub struct PulseOscillator {
    table: PulseTable,
    sample_rate: f32,
    frequency: f32,
    amplitude: f32,
    /// Posición dentro de la tabla, en muestras (no normalizada).
    phase: f32,
}

impl PulseOscillator {
    pub fn new(table: PulseTable, sample_rate: f32) -> Self {
        assert!(sample_rate.is_finite() && sample_rate > 0.0);
        let frequency = table.reference_frequency();
        Self {
            table,
            sample_rate,
            frequency,
            amplitude: 1.0,
            phase: 0.0,
        }
    }

    pub fn table(&self) -> &PulseTable {
        &self.table
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    pub fn frequency(&self) -> f32 {
        self.frequency
    }

    pub fn amplitude(&self) -> f32 {
        self.amplitude
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        if sample_rate.is_finite() && sample_rate > 0.0 {
            self.sample_rate = sample_rate;
        }
    }

    /// Establece la frecuencia fundamental objetivo en Hz.
    pub fn set_frequency(&mut self, frequency: f32) {
        if frequency.is_finite() && frequency > 0.0 {
            self.frequency = frequency;
        }
    }

    /// Amplitud lineal de salida. Se recomienda no superar 1.0.
    pub fn set_amplitude(&mut self, amplitude: f32) {
        if amplitude.is_finite() {
            self.amplitude = amplitude.clamp(0.0, 1.0);
        }
    }

    pub fn reset(&mut self) {
        self.phase = 0.0;
    }

    /// Establece la fase inicial normalizada, usada para desfasar instancias.
    pub fn set_phase(&mut self, phase: f32) {
        if phase.is_finite() {
            self.phase = phase.rem_euclid(1.0) * self.table.len() as f32;
        }
    }

    /// Devuelve la siguiente muestra y avanza la fase.
    #[inline]
    pub fn next_sample(&mut self) -> f32 {
        let samples = self.table.samples();
        let len = samples.len();
        let index = self.phase as usize % len;
        let next = (index + 1) % len;
        let frac = self.phase - self.phase.floor();
        let value = samples[index] * (1.0 - frac) + samples[next] * frac;

        let step = (self.frequency / self.sample_rate) * len as f32;
        self.phase += step;
        if self.phase >= len as f32 {
            self.phase -= len as f32 * (self.phase / len as f32).floor();
        }

        value * self.amplitude
    }

    /// Genera `frames` muestras escribiéndolas en `write`.
    ///
    /// El cierre recibe `(índice_de_frame, muestra)`. Esta forma permite que
    /// el callback de CPAL escriba directamente en su búfer sin crear un
    /// vector temporal.
    #[inline]
    pub fn generate_into<F>(&mut self, frames: usize, mut write: F)
    where
        F: FnMut(usize, f32),
    {
        for frame in 0..frames {
            write(frame, self.next_sample());
        }
    }

    /// Genera un bloque en un buffer ya asignado (fuera del callback también).
    pub fn generate_block(&mut self, output: &mut [f32]) {
        self.generate_into(output.len(), |frame, sample| output[frame] = sample);
    }
}

#[cfg(test)]
mod tests {
    use super::PulseOscillator;
    use crate::pulsetable::PulseTable;

    #[test]
    fn bloque_tiene_la_longitud_solicitada_y_es_finito() {
        let table = PulseTable::synthetic(440.0, 48_000.0).unwrap();
        let mut osc = PulseOscillator::new(table, 48_000.0);
        osc.set_amplitude(0.5);
        let mut block = [0.0_f32; 128];
        osc.generate_block(&mut block);
        assert!(block.iter().all(|s| s.is_finite() && s.abs() <= 1.0));
    }

    #[test]
    fn frecuencia_cero_no_cambia_el_parametro() {
        let table = PulseTable::synthetic(440.0, 48_000.0).unwrap();
        let mut osc = PulseOscillator::new(table, 48_000.0);
        osc.set_frequency(0.0);
        assert_eq!(osc.frequency(), 440.0);
    }
}
