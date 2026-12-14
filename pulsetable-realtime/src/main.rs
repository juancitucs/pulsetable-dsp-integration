//! Prototipo experimental de síntesis por pulsetables en tiempo real.

mod audio {
    pub mod cpal_host;
}
mod benchmark {
    pub mod metrics;
}

use audio::cpal_host::{RealtimeConfig, RunResult, run};
use pulsetable_dsp::PulseTable;
use pulsetable_dsp::wav::read_wav_mono;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[derive(Debug)]
struct Options {
    table: Option<PathBuf>,
    synthetic: bool,
    table_frequency: f32,
    frequency: f32,
    amplitude: f32,
    frequency_step_ratio: f32,
    phase_offset: f32,
    sample_rate: u32,
    buffer_size: u32,
    instances: u32,
    duration: f64,
    warmup: f64,
    repetitions: u32,
    csv: PathBuf,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            table: None,
            synthetic: false,
            table_frequency: 440.0,
            frequency: 440.0,
            amplitude: 0.25,
            frequency_step_ratio: 0.005,
            phase_offset: 0.0,
            sample_rate: 48_000,
            buffer_size: 128,
            instances: 1,
            duration: 30.0,
            warmup: 5.0,
            repetitions: 1,
            csv: PathBuf::from("pulsetable-realtime/results/measurements.csv"),
        }
    }
}

const HELP: &str = "\
Prototipo de pulsetables con CPAL. La preparación de tablas y el análisis de
CSV se realizan fuera de Rust mediante las herramientas Python del proyecto.

Opciones:
  --table <ruta>            WAV mono de un periodo ya preparado
  --synthetic               usar tabla sintética
  --table-frequency <Hz>    frecuencia de referencia [440]
  --frequency <Hz>          frecuencia de salida [440]
  --amplitude <0..1>        amplitud lineal [0.25]
  --frequency-step-ratio <x> separación por instancia [0.005]
  --phase-offset <0..1>    desplazamiento inicial de fase [0]
  --sample-rate <Hz>        frecuencia solicitada [48000]
  --buffer-size <frames>    tamaño de bloque solicitado [128]
  --instances <n>           cantidad de osciladores [1, 8 o 32]
  --duration <s>            duración de cada ejecución [30]
  --warmup <s>              calentamiento [5]
  --repetitions <n>         repeticiones [1]
  --csv <ruta>              CSV base de mediciones [pulsetable-realtime/results/measurements.csv]
  --help                    mostrar esta ayuda
";

fn parse_args() -> Result<Options, String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!("{HELP}");
        std::process::exit(0);
    }
    let mut options = Options::default();
    let mut index = 0;
    while index < args.len() {
        let key = args[index].as_str();
        if key == "--synthetic" {
            options.synthetic = true;
            index += 1;
            continue;
        }
        let value = args
            .get(index + 1)
            .ok_or_else(|| format!("falta el valor para {key}"))?;
        match key {
            "--table" => options.table = Some(PathBuf::from(value)),
            "--table-frequency" => options.table_frequency = parse_f32(value, key)?,
            "--frequency" => options.frequency = parse_f32(value, key)?,
            "--amplitude" => options.amplitude = parse_f32(value, key)?,
            "--frequency-step-ratio" => options.frequency_step_ratio = parse_f32(value, key)?,
            "--phase-offset" => options.phase_offset = parse_f32(value, key)?,
            "--sample-rate" => {
                options.sample_rate = value.parse().map_err(|_| "sample-rate inválido")?
            }
            "--buffer-size" => {
                options.buffer_size = value.parse().map_err(|_| "buffer-size inválido")?
            }
            "--instances" => options.instances = value.parse().map_err(|_| "instances inválido")?,
            "--duration" => options.duration = value.parse().map_err(|_| "duration inválida")?,
            "--warmup" => options.warmup = value.parse().map_err(|_| "warmup inválido")?,
            "--repetitions" => {
                options.repetitions = value.parse().map_err(|_| "repetitions inválido")?
            }
            "--csv" => options.csv = PathBuf::from(value),
            unknown => return Err(format!("opción desconocida: {unknown}")),
        }
        index += 2;
    }
    if options.duration <= 0.0 || options.warmup < 0.0 || options.repetitions == 0 {
        return Err(
            "duration y repetitions deben ser positivos; warmup no puede ser negativo".into(),
        );
    }
    if !(0.0..=1.0).contains(&options.amplitude) {
        return Err("amplitude debe estar entre 0 y 1".into());
    }
    if ![1, 8, 32].contains(&options.instances) {
        return Err("instances debe ser 1, 8 o 32".into());
    }
    if !options.frequency_step_ratio.is_finite() || options.frequency_step_ratio < 0.0 {
        return Err("frequency-step-ratio debe ser finito y no negativo".into());
    }
    if !options.phase_offset.is_finite() || !(0.0..1.0).contains(&options.phase_offset) {
        return Err("phase-offset debe estar en [0, 1)".into());
    }
    Ok(options)
}

fn parse_f32(value: &str, key: &str) -> Result<f32, String> {
    value
        .parse()
        .map_err(|_| format!("{key} no es un número válido"))
}

fn load_table(options: &Options) -> Result<PulseTable, String> {
    if options.synthetic {
        return PulseTable::synthetic(options.table_frequency, options.sample_rate as f32)
            .map_err(|error| error.to_string());
    }
    let path = options
        .table
        .as_ref()
        .ok_or("se requiere --table o --synthetic")?;
    let wav = read_wav_mono(path)?;
    PulseTable::new(
        wav.samples,
        options.table_frequency,
        path.to_string_lossy().into_owned(),
    )
    .map_err(|error| error.to_string())
}

fn csv_with_repetition(path: &Path, repetition: u32, options: &Options) -> PathBuf {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("measurements");
    let extension = path.extension().and_then(|s| s.to_str()).unwrap_or("csv");
    path.with_file_name(format!(
        "{stem}_{}Hz_{}f_{}inst_rep{repetition}.{extension}",
        options.sample_rate, options.buffer_size, options.instances
    ))
}

fn error_kind_name(code: u32) -> &'static str {
    match code {
        0 => "ninguno",
        1 => "DeviceBusy",
        2 => "DeviceChanged",
        3 => "DeviceNotAvailable",
        4 => "HostUnavailable",
        5 => "InvalidInput",
        6 => "PermissionDenied",
        7 => "RealtimeDenied",
        8 => "ResourceExhausted",
        9 => "StreamInvalidated",
        10 => "UnsupportedConfig",
        11 => "UnsupportedOperation",
        12 => "Xrun",
        13 => "BackendError",
        _ => "Other",
    }
}

fn csv_quote(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\"\""))
}

fn write_run_metadata(csv: &Path, result: &RunResult) -> Result<(), String> {
    let mut path = csv.to_path_buf();
    path.set_extension("metadata.csv");
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let content = format!(
        "requested_sample_rate,actual_sample_rate,requested_frames,channels,sample_format,host,backend,device,cpal_errors,cpal_xrun_errors,telemetry_dropped,first_cpal_error\n{},{},{},{},{},{},{},{},{},{},{},{}\n",
        result.requested_sample_rate,
        result.sample_rate,
        result.requested_buffer_size,
        result.channels,
        csv_quote(&format!("{:?}", result.sample_format)),
        csv_quote(&result.host),
        csv_quote(&result.backend),
        csv_quote(&result.device),
        result.errors,
        result.cpal_xruns,
        result.dropped,
        csv_quote(error_kind_name(result.first_error_kind))
    );
    std::fs::write(path, content).map_err(|error| format!("no se pudo escribir metadatos: {error}"))
}

fn main() -> Result<(), String> {
    let options = parse_args()?;
    let table = load_table(&options)?;
    println!(
        "Tabla: {} | {} muestras | referencia {:.2} Hz",
        table.label(),
        table.len(),
        table.reference_frequency()
    );

    let config = RealtimeConfig {
        sample_rate: options.sample_rate,
        buffer_size: options.buffer_size,
        frequency: options.frequency,
        amplitude: options.amplitude,
        frequency_step_ratio: options.frequency_step_ratio,
        phase_offset: options.phase_offset,
        instances: options.instances,
        table,
    };

    for repetition in 1..=options.repetitions {
        println!(
            "\nEjecución {repetition}/{} — calentamiento {} s, medición {} s",
            options.repetitions, options.warmup, options.duration
        );
        let csv = csv_with_repetition(&options.csv, repetition, &options);
        let result = run(
            &config,
            Duration::from_secs_f64(options.warmup),
            Duration::from_secs_f64(options.duration),
            &csv,
        )?;
        write_run_metadata(&csv, &result)?;
        let mut frames: Vec<u32> = result.records.iter().map(|record| record.frames).collect();
        frames.sort_unstable();
        let median_frames = frames.get(frames.len() / 2).copied().unwrap_or(0);
        println!(
            "Host: {} | backend: {} | dispositivo: {} | frecuencia solicitada/real: {}/{} Hz | {} canales | {:?} | frames mediana/mín./máx.: {}/{}/{} | instancias: {}",
            result.host,
            result.backend,
            result.device,
            result.requested_sample_rate,
            result.sample_rate,
            result.channels,
            result.sample_format,
            median_frames,
            frames.first().copied().unwrap_or(0),
            frames.last().copied().unwrap_or(0),
            options.instances
        );
        println!(
            "Bloques: {} | errores CPAL: {} (primer tipo: {}) | CPAL Xrun: {} | xruns PipeWire: no monitorizados | registros descartados: {} | CSV: {}",
            result.records.len(),
            result.errors,
            error_kind_name(result.first_error_kind),
            result.cpal_xruns,
            result.dropped,
            csv.display()
        );
    }
    println!(
        "\nResumen estadístico fuera del callback: uv run tools/summarize_runs.py 'results/measurements_*.csv'"
    );
    Ok(())
}
