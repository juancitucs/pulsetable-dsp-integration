//! Integración del núcleo DSP con CPAL.
//!
//! El callback únicamente genera muestras, mide el intervalo de trabajo y
//! publica una fila pequeña y `Copy` en un ring buffer.
//! No asigna memoria, no usa mutex, no imprime y no escribe archivos.

use crate::benchmark::metrics::{BlockRecord, write_csv};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, FromSample, HostId, SampleFormat, SizedSample, Stream};
use pulsetable_dsp::{PulseOscillator, PulseTable};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

/// Configuración solicitada para una ejecución.
#[derive(Clone, Debug)]
pub struct RealtimeConfig {
    pub sample_rate: u32,
    pub buffer_size: u32,
    pub frequency: f32,
    pub amplitude: f32,
    pub frequency_step_ratio: f32,
    pub phase_offset: f32,
    pub instances: u32,
    pub table: PulseTable,
}

/// Resultado de una ejecución: registros y condiciones reales observadas.
#[derive(Debug)]
pub struct RunResult {
    pub records: Vec<BlockRecord>,
    pub errors: u64,
    pub cpal_xruns: u64,
    pub dropped: u64,
    pub sample_rate: u32,
    pub requested_sample_rate: u32,
    pub channels: u16,
    pub sample_format: SampleFormat,
    pub requested_buffer_size: u32,
    pub host: String,
    pub backend: String,
    pub device: String,
    /// Primer código de `cpal::ErrorKind` recibido (0 si no hubo errores).
    pub first_error_kind: u32,
}

#[inline]
fn store_f32(atomic: &AtomicU32, value: f32) {
    atomic.store(value.to_bits(), Ordering::Relaxed);
}

#[inline]
fn load_f32(atomic: &AtomicU32) -> f32 {
    f32::from_bits(atomic.load(Ordering::Relaxed))
}

/// Crea el callback para un formato de muestra concreto.
fn make_callback<T>(
    mut oscillators: Vec<PulseOscillator>,
    mut scratch: Vec<f32>,
    channels: u16,
    sample_rate: u32,
    mut producer: rtrb::Producer<BlockRecord>,
    frequency: Arc<AtomicU32>,
    amplitude: Arc<AtomicU32>,
    frequency_step_ratio: f32,
    dropped: Arc<AtomicU64>,
) -> impl FnMut(&mut [T], &cpal::OutputCallbackInfo) + Send + 'static
where
    T: SizedSample + FromSample<f32>,
{
    move |data: &mut [T], _info: &cpal::OutputCallbackInfo| {
        let callback_start = Instant::now();
        let frames = data.len() / channels as usize;
        if frames == 0 {
            return;
        }
        let base_frequency = load_f32(&frequency);
        let base_amplitude = load_f32(&amplitude) / oscillators.len() as f32;
        for (index, oscillator) in oscillators.iter_mut().enumerate() {
            oscillator.set_frequency(base_frequency * (1.0 + index as f32 * frequency_step_ratio));
            oscillator.set_amplitude(base_amplitude);
        }
        let dsp_start = Instant::now();
        for frame in 0..frames {
            let value = oscillators
                .iter_mut()
                .map(PulseOscillator::next_sample)
                .sum::<f32>();
            if let Some(slot) = scratch.get_mut(frame) {
                *slot = value;
            }
        }
        let dsp_us = dsp_start.elapsed().as_secs_f64() * 1_000_000.0;
        for frame in 0..frames {
            let value = scratch.get(frame).copied().unwrap_or(0.0);
            let converted = T::from_sample(value);
            let from = frame * channels as usize;
            for sample in &mut data[from..from + channels as usize] {
                *sample = converted;
            }
        }
        if let Ok(mut chunk) = producer.write_chunk(1) {
            // Preparar la entrada antes de leer el reloj por última vez.
            let record = &mut chunk.as_mut_slices().0[0];
            *record = BlockRecord::new(dsp_us, 0.0, frames as u32, channels, sample_rate);
            record.work_us = callback_start.elapsed().as_secs_f64() * 1_000_000.0;
            chunk.commit_all();
        } else {
            // El hilo de registro no ha podido seguir el ritmo.
            dropped.fetch_add(1, Ordering::Relaxed);
        }
    }
}

fn build_stream<T>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    table: &PulseTable,
    instance_count: u32,
    frequency_step_ratio: f32,
    phase_offset: f32,
    producer: rtrb::Producer<BlockRecord>,
    frequency: Arc<AtomicU32>,
    amplitude: Arc<AtomicU32>,
    error_count: Arc<AtomicU64>,
    first_error_kind: Arc<AtomicU32>,
    xrun_count: Arc<AtomicU64>,
    dropped: Arc<AtomicU64>,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let sample_rate = config.sample_rate;
    let instance_count = instance_count.max(1) as usize;
    let mut oscillators = Vec::with_capacity(instance_count);
    for index in 0..instance_count {
        let mut oscillator = PulseOscillator::new(table.clone(), sample_rate as f32);
        oscillator.set_phase(index as f32 / instance_count as f32 + phase_offset);
        oscillators.push(oscillator);
    }
    // Scratch preasignado para separar cómputo DSP de conversión y copia.
    let scratch = vec![0.0_f32; 65_536];
    let callback = make_callback::<T>(
        oscillators,
        scratch,
        config.channels,
        sample_rate,
        producer,
        frequency,
        amplitude,
        frequency_step_ratio,
        dropped,
    );
    let error_callback = move |error: cpal::Error| {
        let kind = error.kind() as u32 + 1;
        let _ = first_error_kind.compare_exchange(0, kind, Ordering::Relaxed, Ordering::Relaxed);
        error_count.fetch_add(1, Ordering::Relaxed);
        if error.kind() == cpal::ErrorKind::Xrun {
            xrun_count.fetch_add(1, Ordering::Relaxed);
        }
    };
    device.build_output_stream(*config, callback, error_callback, None)
}

/// Construye un flujo para cualquier formato de muestra soportado.
#[allow(clippy::too_many_arguments)]
fn try_build(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    sample_format: SampleFormat,
    table: &PulseTable,
    instance_count: u32,
    frequency_step_ratio: f32,
    phase_offset: f32,
    producer: rtrb::Producer<BlockRecord>,
    frequency: Arc<AtomicU32>,
    amplitude: Arc<AtomicU32>,
    errors: Arc<AtomicU64>,
    first_error_kind: Arc<AtomicU32>,
    xrun_count: Arc<AtomicU64>,
    dropped: Arc<AtomicU64>,
) -> Result<Stream, String> {
    macro_rules! build {
        ($sample:ty) => {
            build_stream::<$sample>(
                device,
                config,
                table,
                instance_count,
                frequency_step_ratio,
                phase_offset,
                producer,
                frequency,
                amplitude,
                errors,
                first_error_kind,
                xrun_count,
                dropped,
            )
            .map_err(|e| format!("no se pudo construir el flujo: {e}"))
        };
    }
    match sample_format {
        SampleFormat::I16 => build!(i16),
        SampleFormat::I32 => build!(i32),
        SampleFormat::F32 => build!(f32),
        SampleFormat::U16 => build!(u16),
        format => Err(format!("formato de muestra no compatible: {format:?}")),
    }
}

fn new_ring() -> (rtrb::Producer<BlockRecord>, rtrb::Consumer<BlockRecord>) {
    rtrb::RingBuffer::new(65_536)
}

/// Ejecuta una medición completa: calentamiento, medición y escritura del CSV.
pub fn run(
    config: &RealtimeConfig,
    warmup: Duration,
    duration: Duration,
    csv: &Path,
) -> Result<RunResult, String> {
    #[cfg(target_os = "linux")]
    let host = cpal::host_from_id(HostId::PipeWire)
        .map_err(|e| format!("no se pudo iniciar el host PipeWire nativo: {e}"))?;
    #[cfg(not(target_os = "linux"))]
    let host = cpal::default_host();
    let host_name = host.id().name().to_string();
    let backend_name = host.id().to_string();
    let device = host
        .default_output_device()
        .ok_or_else(|| "no hay dispositivo de salida disponible".to_string())?;
    let device_name = device
        .description()
        .map(|description| description.name().to_string())
        .unwrap_or_else(|_| "dispositivo desconocido".to_string());

    let supported = device
        .default_output_config()
        .map_err(|e| format!("no se pudo obtener la configuración de salida: {e}"))?;
    let sample_format = supported.sample_format();
    let base = supported.config();
    let mut requested = base.clone();
    requested.sample_rate = config.sample_rate;
    requested.buffer_size = BufferSize::Fixed(config.buffer_size);

    let (producer, consumer) = new_ring();
    let frequency = Arc::new(AtomicU32::new(0));
    let amplitude = Arc::new(AtomicU32::new(0));
    let errors = Arc::new(AtomicU64::new(0));
    let first_error_kind = Arc::new(AtomicU32::new(0));
    let xrun_count = Arc::new(AtomicU64::new(0));
    let dropped = Arc::new(AtomicU64::new(0));
    store_f32(&frequency, config.frequency);
    store_f32(&amplitude, config.amplitude);

    let stream = try_build(
        &device,
        &requested,
        sample_format,
        &config.table,
        config.instances,
        config.frequency_step_ratio,
        config.phase_offset,
        producer,
        frequency.clone(),
        amplitude.clone(),
        errors.clone(),
        first_error_kind.clone(),
        xrun_count.clone(),
        dropped.clone(),
    )
    .map_err(|e| {
        format!("CPAL rechazó la configuración solicitada; no se aplicó otra configuración: {e}")
    })?;

    run_with_stream(
        stream,
        requested,
        sample_format,
        config.buffer_size,
        warmup,
        duration,
        csv,
        errors,
        first_error_kind,
        xrun_count,
        dropped,
        consumer,
        config.sample_rate,
        host_name,
        backend_name,
        device_name,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_with_stream(
    stream: Stream,
    config: cpal::StreamConfig,
    sample_format: SampleFormat,
    requested_buffer_size: u32,
    warmup: Duration,
    duration: Duration,
    csv: &Path,
    errors: Arc<AtomicU64>,
    first_error_kind: Arc<AtomicU32>,
    xrun_count: Arc<AtomicU64>,
    dropped: Arc<AtomicU64>,
    mut consumer: rtrb::Consumer<BlockRecord>,
    requested_sample_rate: u32,
    host: String,
    backend: String,
    device: String,
) -> Result<RunResult, String> {
    let sample_rate = config.sample_rate;
    let channels = config.channels;

    stream
        .play()
        .map_err(|e| format!("no se pudo iniciar el flujo de audio: {e}"))?;
    thread::sleep(warmup);
    stream
        .pause()
        .map_err(|e| format!("no se pudo pausar el flujo al terminar el calentamiento: {e}"))?;

    // Se descartan los registros del calentamiento.
    while consumer.pop().is_ok() {}
    // Los contadores de errores corresponden al periodo medido, igual que los
    // registros de bloques; los eventos del calentamiento quedan excluidos.
    errors.store(0, Ordering::Relaxed);
    first_error_kind.store(0, Ordering::Relaxed);
    xrun_count.store(0, Ordering::Relaxed);
    dropped.store(0, Ordering::Relaxed);

    stream
        .play()
        .map_err(|e| format!("no se pudo iniciar el periodo de medición: {e}"))?;
    let stop = Arc::new(AtomicBool::new(false));
    let csv_path = csv.to_path_buf();
    let stop_logger = stop.clone();
    let logger = thread::spawn(move || -> Result<Vec<BlockRecord>, String> {
        let mut records = Vec::new();
        while !stop_logger.load(Ordering::Acquire) {
            while let Ok(record) = consumer.pop() {
                records.push(record);
            }
            thread::sleep(Duration::from_millis(5));
        }
        while let Ok(record) = consumer.pop() {
            records.push(record);
        }
        write_csv(&csv_path, &records).map_err(|e| format!("no se pudo escribir el CSV: {e}"))?;
        Ok(records)
    });

    thread::sleep(duration);
    let _ = stream.pause();
    stop.store(true, Ordering::Release);
    let records = logger
        .join()
        .map_err(|_| "el hilo de registro terminó inesperadamente".to_string())??;

    Ok(RunResult {
        records,
        errors: errors.load(Ordering::Relaxed),
        cpal_xruns: xrun_count.load(Ordering::Relaxed),
        dropped: dropped.load(Ordering::Relaxed),
        sample_rate,
        requested_sample_rate,
        channels,
        sample_format,
        requested_buffer_size,
        host,
        backend,
        device,
        first_error_kind: first_error_kind.load(Ordering::Relaxed),
    })
}
