#!/usr/bin/env python3
"""Estima F0 y documenta el periodo que se convierte en la pulsetable."""
from __future__ import annotations

import csv
import wave
from pathlib import Path

import matplotlib.pyplot as plt
import numpy as np

from extract_pulse import extract, read_pcm, stable_offset

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "QUENA.wav"
RESULTS = ROOT / "pulsetable-realtime" / "results"
ASSETS = ROOT / "pulsetable-realtime" / "assets"
PULSE_PATH = ROOT / "pulsetable-realtime" / "data" / "quena_pulse_table.wav"


def estimate_f0(x: np.ndarray, sample_rate: int) -> list[tuple[float, float]]:
    window_size, hop = 4096, 1024
    window = np.hanning(window_size)
    start, end = round(0.12 * sample_rate), round(1.0 * sample_rate)
    estimates = []
    for offset in range(start, end - window_size + 1, hop):
        frame = (x[offset:offset + window_size] - x[offset:offset + window_size].mean()) * window
        correlation = np.correlate(frame, frame, mode="full")[window_size - 1:]
        min_lag, max_lag = round(sample_rate / 600), round(sample_rate / 450)
        peak = min_lag + int(np.argmax(correlation[min_lag:max_lag + 1]))
        left, center, right = correlation[peak - 1:peak + 2]
        curvature = left - 2 * center + right
        fraction = 0.5 * (left - right) / curvature if curvature else 0.0
        estimates.append(((offset + window_size / 2) / sample_rate,
                          sample_rate / (peak + fraction)))
    return estimates


def main() -> None:
    RESULTS.mkdir(parents=True, exist_ok=True)
    ASSETS.mkdir(parents=True, exist_ok=True)
    mono, sr = read_pcm(SOURCE)
    estimates = estimate_f0(mono, sr)
    values = np.asarray([frequency for _, frequency in estimates])
    f0 = float(np.median(values))
    with (RESULTS / "quena_f0_windows.csv").open("w", newline="", encoding="utf-8") as output:
        writer = csv.writer(output)
        writer.writerow(["window_center_seconds", "estimated_f0_hz"])
        writer.writerows((f"{time:.6f}", f"{frequency:.6f}") for time, frequency in estimates)

    pulse = extract(mono, sr, f0, periods=8)
    offset = stable_offset(mono, sr)
    period = sr / f0
    phase_positions = np.arange(len(pulse), dtype=float) * period / len(pulse)
    source_period = np.interp(offset + phase_positions, np.arange(len(mono)), mono)
    with wave.open(str(PULSE_PATH), "rb") as wav:
        stored = np.frombuffer(wav.readframes(wav.getnframes()), dtype="<i2").astype(float) / 32768

    # Al imprimir a 14,5 cm de ancho, 12 pt se reducen a unos 8,5 pt.
    plt.rcParams.update({"font.size": 12, "axes.titlesize": 12, "axes.labelsize": 12,
                         "xtick.labelsize": 12, "ytick.labelsize": 12})
    figure, axes = plt.subplots(2, 2, figsize=(8, 5.6), constrained_layout=True)
    source_axis, pulse_axis, spectrum_axis, spectrogram_axis = axes.flat
    time_ms = phase_positions / sr * 1000
    source_axis.plot(time_ms, source_period, color="#222222", linewidth=0.8)
    source_axis.set(xlabel="Tiempo (ms)", ylabel="Amplitud (FS)",
                    title="Periodo alineado de la grabación")
    source_axis.grid(True, alpha=0.22)
    phase = np.arange(len(stored)) / len(stored)
    pulse_axis.plot(phase, stored, marker=".", color="#222222", linewidth=0.8)
    pulse_axis.set(xlabel="Fase normalizada", ylabel="Amplitud (FS)",
                   title=f"Pulsetable cargada · {len(stored)} muestras")
    pulse_axis.grid(True, alpha=0.22)

    spectrum = np.fft.rfft(stored)
    frequencies = np.fft.rfftfreq(len(stored), d=1 / sr)
    magnitude_db = 20 * np.log10(np.maximum(np.abs(spectrum) / np.abs(spectrum).max(), 1e-6))
    spectrum_axis.plot(frequencies, magnitude_db, color="#222222", linewidth=0.9)
    spectrum_axis.set(xlabel="Frecuencia (Hz)", ylabel="Magnitud relativa (dB)",
                      title="Espectro de la tabla", xlim=(0, min(10000, sr / 2)), ylim=(-80, 2))
    spectrum_axis.grid(True, alpha=0.22)

    segment_start = offset
    segment = mono[segment_start:segment_start + round(0.35 * sr)]
    spectrogram_axis.specgram(segment, NFFT=1024, Fs=sr, noverlap=768, cmap="Greys")
    spectrogram_axis.set(xlabel="Tiempo desde el segmento (s)", ylabel="Frecuencia (Hz)",
                         title="Espectrograma de la fuente", ylim=(0, 8000))
    out = ASSETS / "quena_pulse_period.pdf"
    figure.savefig(out, metadata={"Title": "Forma de onda, espectro y espectrograma de la tabla de quena", "Author": "Proyecto de investigación"})
    plt.close(figure)
    print(f"source={SOURCE.name} sr={sr}Hz samples={len(mono)} windows={len(values)} f0_median={f0:.6f}Hz")
    print(f"f0_min={values.min():.6f}Hz f0_max={values.max():.6f}Hz pulse_samples={len(pulse)} figure={out}")


if __name__ == "__main__":
    main()
