//! Lectura de tablas WAV ya preparadas. La extracción y el análisis de audio
//! se realizan fuera del núcleo y del callback mediante herramientas Python.
//! Se admite PCM entero de 16, 24 y 32 bits y coma flotante de 32 bits.

use std::path::Path;

/// Audio WAV convertido a mono y a muestras `f32`.
#[derive(Clone, Debug)]
pub struct WavData {
    pub sample_rate: u32,
    pub channels: u16,
    pub samples: Vec<f32>,
}

fn le_u16(bytes: &[u8], at: usize) -> Result<u16, String> {
    let slice = bytes
        .get(at..at + 2)
        .ok_or_else(|| "chunk WAV truncado".to_string())?;
    Ok(u16::from_le_bytes([slice[0], slice[1]]))
}

fn le_u32(bytes: &[u8], at: usize) -> Result<u32, String> {
    let slice = bytes
        .get(at..at + 4)
        .ok_or_else(|| "chunk WAV truncado".to_string())?;
    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Lee un archivo WAV y lo convierte a mono.
pub fn read_wav_mono(path: &Path) -> Result<WavData, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("no se pudo leer {:?}: {e}", path))?;
    read_wav_mono_from_bytes(&bytes)
}

/// Lee un búfer WAV y lo convierte a mono.
pub fn read_wav_mono_from_bytes(bytes: &[u8]) -> Result<WavData, String> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("el archivo no es WAV RIFF".to_string());
    }

    let mut pos = 12;
    let mut fmt: Option<(u16, u16, u32, u16)> = None; // (formato, canales, sr, bits)
    let mut data: Option<(usize, usize)> = None; // (inicio, longitud)

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = le_u32(bytes, pos + 4)? as usize;
        let start = pos + 8;
        let end = start.saturating_add(size).min(bytes.len());
        match id {
            b"fmt " => {
                let format = le_u16(bytes, start)?;
                let channels = le_u16(bytes, start + 2)?;
                let sample_rate = le_u32(bytes, start + 4)?;
                let bits = le_u16(bytes, start + 14)?;
                fmt = Some((format, channels, sample_rate, bits));
            }
            b"data" => data = Some((start, end)),
            _ => {}
        }
        pos = start + size + (size & 1);
        if pos > bytes.len() {
            break;
        }
    }

    let (format, channels, sample_rate, bits) =
        fmt.ok_or_else(|| "falta el chunk fmt en el WAV".to_string())?;
    let (data_start, data_end) = data.ok_or_else(|| "falta el chunk data en el WAV".to_string())?;
    let bytes_per_sample = (bits as usize) / 8;
    if bytes_per_sample == 0 || bits % 8 != 0 {
        return Err("profundidad de bits no compatible".to_string());
    }
    if channels == 0 {
        return Err("el WAV no tiene canales".to_string());
    }
    let block_align = bytes_per_sample * channels as usize;
    if block_align == 0 {
        return Err("alineación de bloque inválida".to_string());
    }

    let raw = &bytes[data_start..data_end];
    let frames = raw.len() / block_align;
    if frames == 0 {
        return Err("el chunk data no contiene muestras".to_string());
    }
    let mut samples = Vec::with_capacity(frames);

    for frame in raw.chunks_exact(block_align) {
        let mut sum = 0.0_f64;
        for channel in 0..channels as usize {
            let bytes = &frame[channel * bytes_per_sample..(channel + 1) * bytes_per_sample];
            let value = match (format, bits) {
                (1, 16) => i16::from_le_bytes([bytes[0], bytes[1]]) as f64 / 32768.0,
                (1, 24) => {
                    let raw =
                        (bytes[0] as i32) | ((bytes[1] as i32) << 8) | ((bytes[2] as i32) << 16);
                    let signed = (raw << 8) >> 8;
                    signed as f64 / 8_388_608.0
                }
                (1, 32) => {
                    i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64
                        / 2_147_483_648.0
                }
                (3, 32) => f32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as f64,
                _ => {
                    return Err(format!(
                        "formato WAV no compatible: formato {format}, {bits} bits"
                    ));
                }
            };
            sum += value;
        }
        samples.push((sum / channels as f64) as f32);
    }

    Ok(WavData {
        sample_rate,
        channels,
        samples,
    })
}

#[cfg(test)]
mod tests {
    use super::read_wav_mono_from_bytes;

    #[test]
    fn cabecera_invalida_se_rechaza() {
        assert!(read_wav_mono_from_bytes(b"no es un wav").is_err());
    }
}
