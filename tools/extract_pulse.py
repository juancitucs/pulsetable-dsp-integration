#!/usr/bin/env python3
"""Extrae y promedia ciclos alineados de un WAV PCM para crear una pulsetable."""
from __future__ import annotations

import argparse
import math
import wave
from pathlib import Path

import numpy as np


def read_pcm(path: Path) -> tuple[np.ndarray, int]:
    with wave.open(str(path), "rb") as wav:
        channels = wav.getnchannels()
        rate = wav.getframerate()
        width = wav.getsampwidth()
        if wav.getcomptype() != "NONE" or width not in (2, 3, 4):
            raise ValueError("Se requiere WAV PCM entero de 16, 24 o 32 bits")
        raw = wav.readframes(wav.getnframes())
    if width == 2:
        samples = np.frombuffer(raw, dtype="<i2").astype(np.float64) / 32768.0
    elif width == 4:
        samples = np.frombuffer(raw, dtype="<i4").astype(np.float64) / 2147483648.0
    else:
        packed = np.frombuffer(raw, dtype=np.uint8).reshape(-1, 3).astype(np.int32)
        values = packed[:, 0] | (packed[:, 1] << 8) | (packed[:, 2] << 16)
        samples = ((values << 8) >> 8).astype(np.float64) / 8388608.0
    return samples.reshape(-1, channels).mean(axis=1), rate


def stable_offset(mono: np.ndarray, rate: int) -> int:
    window = max(round(rate * 0.05), 1)
    skip = len(mono) // 10
    end = len(mono) - skip
    if end <= skip + window:
        return 0
    rms = [(start, float(np.sqrt(np.mean(mono[start:start + window] ** 2))))
           for start in range(skip, end - window + 1, window)]
    if not rms:
        return 0
    median = float(np.median([level for _, level in rms]))
    return next((start for start, level in rms if abs(level - median) <= median * 0.15), rms[0][0])


def extract(mono: np.ndarray, rate: int, frequency: float, periods: int) -> np.ndarray:
    if frequency <= 0 or not math.isfinite(frequency) or periods < 1:
        raise ValueError("La frecuencia debe ser positiva y los periodos al menos uno")
    period = rate / frequency
    length = max(round(period), 8)
    start = stable_offset(mono, rate)
    phase_positions = np.arange(length, dtype=np.float64) * period / length
    aligned_cycles = [np.interp(start + cycle * period + phase_positions,
                                np.arange(len(mono)), mono)
                      for cycle in range(periods)]
    pulse = np.mean(aligned_cycles, axis=0)
    peak = float(np.max(np.abs(pulse)))
    if peak > np.finfo(np.float64).eps:
        pulse *= 0.95 / peak
    return pulse


def write_pcm16(path: Path, samples: np.ndarray, rate: int) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    pcm = np.round(np.clip(samples, -1.0, 1.0) * 32767).astype("<i2")
    with wave.open(str(path), "wb") as wav:
        wav.setnchannels(1)
        wav.setsampwidth(2)
        wav.setframerate(rate)
        wav.writeframes(pcm.tobytes())


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--frequency", type=float, required=True, help="frecuencia fundamental de referencia, Hz")
    parser.add_argument("--periods", type=int, default=8, help="cantidad de ciclos alineados que se promedian")
    args = parser.parse_args()
    mono, rate = read_pcm(args.input)
    pulse = extract(mono, rate, args.frequency, args.periods)
    write_pcm16(args.output, pulse, rate)
    print(f"Tabla: {args.output} | {len(pulse)} muestras | {rate} Hz | referencia {args.frequency:g} Hz | {args.periods} ciclos alineados")


if __name__ == "__main__":
    main()
