use std::sync::Arc;

/// Forma de onda de un periodo junto con su frecuencia fundamental de referencia.
///
/// La tabla se carga una sola vez, antes de iniciar el flujo de audio, y
/// permanece inmutable durante el procesamiento.
#[derive(Clone, Debug)]
pub struct PulseTable {
    samples: Arc<[f32]>,
    reference_frequency: f32,
    label: Arc<str>,
}

impl PulseTable {
    /// Construye una tabla a partir de muestras ya normalizadas.
    pub fn new(
        samples: impl Into<Arc<[f32]>>,
        reference_frequency: f32,
        label: impl Into<Arc<str>>,
    ) -> Result<Self, &'static str> {
        let samples = samples.into();
        if samples.is_empty() {
            return Err("la tabla de pulsos no puede estar vacía");
        }
        if !reference_frequency.is_finite() || reference_frequency <= 0.0 {
            return Err("la frecuencia de referencia debe ser finita y positiva");
        }
        if samples.iter().any(|s| !s.is_finite()) {
            return Err("la tabla contiene muestras no finitas");
        }
        Ok(Self {
            samples,
            reference_frequency,
            label: label.into(),
        })
    }

    /// Muestras del pulso, en orden temporal.
    pub fn samples(&self) -> &[f32] {
        &self.samples
    }

    /// Referencia compartida a las muestras, para usarla desde una interfaz.
    pub fn samples_arc(&self) -> Arc<[f32]> {
        Arc::clone(&self.samples)
    }

    /// Número de muestras del pulso.
    pub fn len(&self) -> usize {
        self.samples.len()
    }

    /// Frecuencia fundamental de referencia en Hz.
    pub fn reference_frequency(&self) -> f32 {
        self.reference_frequency
    }

    /// Origen declarado de la tabla (`quena`, `sintética`, etc.).
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Genera una tabla sintética de un periodo con armónicos, para probar
    /// el algoritmo cuando no se dispone de una grabación de quena.
    pub fn synthetic(reference_frequency: f32, sample_rate: f32) -> Result<Self, &'static str> {
        let period = sample_rate / reference_frequency;
        let len = period.round().max(8.0) as usize;
        let mut samples = Vec::with_capacity(len);
        for i in 0..len {
            let phase = i as f64 / len as f64;
            let mut value = 0.0_f64;
            // Forma de pulso con varios armónicos no sinusoidales.
            for (harmonic, amplitude) in [(1.0, 0.62), (2.0, 0.26), (3.0, 0.15), (5.0, 0.08)] {
                value += amplitude * (std::f64::consts::TAU * harmonic * phase).sin();
            }
            samples.push(value as f32);
        }
        Self::new(samples, reference_frequency, "sintética")
    }
}

#[cfg(test)]
mod tests {
    use super::PulseTable;

    #[test]
    fn tabla_sintetica_es_valida() {
        let table = PulseTable::synthetic(440.0, 48_000.0).unwrap();
        assert_eq!(table.len(), 109);
        assert_eq!(table.reference_frequency(), 440.0);
    }
}
