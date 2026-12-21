//! Captura compacta de mediciones por callback y escritura del CSV fuera del
//! hilo de audio. El análisis estadístico se realiza en las herramientas Python.

use std::fs;
use std::io;
use std::path::Path;

/// Mediciones crudas de un bloque. `work_us` incluye preparar el registro en la cola
/// pero termina antes de publicarlo y, por ello, no representa el tiempo integral del callback.
#[derive(Clone, Copy, Debug, Default)]
pub struct BlockRecord {
    pub dsp_us: f64,
    pub work_us: f64,
    pub frames: u32,
    pub channels: u16,
    pub sample_rate: u32,
}

impl BlockRecord {
    #[inline]
    pub fn new(dsp_us: f64, work_us: f64, frames: u32, channels: u16, sample_rate: u32) -> Self {
        Self {
            dsp_us,
            work_us,
            frames,
            channels,
            sample_rate,
        }
    }
}

fn ensure_parent(path: &Path) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    Ok(())
}

/// Escribe las mediciones crudas de una ejecución a un CSV.
pub fn write_csv(path: &Path, records: &[BlockRecord]) -> io::Result<()> {
    ensure_parent(path)?;
    let mut file = fs::File::create(path)?;
    use std::io::Write;
    writeln!(file, "dsp_us,work_us,frames,channels,sample_rate")?;
    for record in records {
        writeln!(
            file,
            "{:.3},{:.3},{},{},{}",
            record.dsp_us, record.work_us, record.frames, record.channels, record.sample_rate
        )?;
    }
    Ok(())
}
