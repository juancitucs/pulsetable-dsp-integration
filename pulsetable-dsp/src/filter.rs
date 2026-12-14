/// Filtro pasa-bajos de primer orden (extensión opcional y simplificada).
///
/// El coeficiente se calcula con `set_cutoff`, fuera del callback de audio.
/// Dentro del callback solo se realizan dos multiplicaciones y una suma.
pub struct OnePoleLowpass {
    alpha: f32,
    state: f32,
}

impl OnePoleLowpass {
    pub fn new(cutoff_hz: f32, sample_rate: f32) -> Self {
        let mut filter = Self {
            alpha: 0.0,
            state: 0.0,
        };
        filter.set_cutoff(cutoff_hz, sample_rate);
        filter
    }

    pub fn set_cutoff(&mut self, cutoff_hz: f32, sample_rate: f32) {
        if cutoff_hz.is_finite() && cutoff_hz > 0.0 && sample_rate.is_finite() && sample_rate > 0.0 {
            let rc = 1.0 / (std::f32::consts::TAU * cutoff_hz);
            let dt = 1.0 / sample_rate;
            self.alpha = dt / (rc + dt);
        }
    }

    pub fn reset(&mut self) {
        self.state = 0.0;
    }

    #[inline]
    pub fn process(&mut self, input: f32) -> f32 {
        self.state += self.alpha * (input - self.state);
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::OnePoleLowpass;

    #[test]
    fn filtro_no_amplifica() {
        let mut filter = OnePoleLowpass::new(1000.0, 48_000.0);
        for _ in 0..1000 {
            assert!(filter.process(0.5).abs() <= 0.5 + f32::EPSILON);
        }
    }
}
