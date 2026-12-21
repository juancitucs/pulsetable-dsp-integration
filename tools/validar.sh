#!/usr/bin/env bash
# Ejecutar desde la raíz del repositorio después de compilar en release.
set -euo pipefail
out=${1:?Indique un directorio nuevo para los CSV}
mkdir "$out"
for inst in 1 8 32; do
  for frames in 128 256 512 1024; do
    target/release/pulsetable-realtime \
      --table pulsetable-realtime/data/quena_pulse_table.wav \
      --table-frequency 519.22 --frequency 519.22 --sample-rate 48000 \
      --instances "$inst" --buffer-size "$frames" --amplitude 0.000001 \
      --warmup 5 --duration 30 --repetitions 3 --csv "$out/measurements.csv"
  done
done
