#!/usr/bin/env bash
# Ejecutar desde la raíz del repositorio después de compilar en release.
set -euo pipefail
out=${1:?Indique un directorio nuevo para los CSV}
mkdir "$out"
# El servidor puede imponer otro tamaño aun cuando CPAL solicite el correcto.
original=$(pw-metadata -n settings | sed -n "s/.*key:'clock.force-quantum' value:'\([0-9]*\)'.*/\1/p")
[[ $original =~ ^[0-9]+$ ]] || exit 1
trap 'pw-metadata -n settings 0 clock.force-quantum "$original"' EXIT
trap 'exit 1' INT TERM
for inst in 1 8 32; do
  for frames in 128 256 512 1024; do
    pw-metadata -n settings 0 clock.force-quantum "$frames"
    target/release/pulsetable-realtime \
      --table pulsetable-realtime/data/quena_pulse_table.wav \
      --table-frequency 519.22 --frequency 519.22 --sample-rate 48000 \
      --instances "$inst" --buffer-size "$frames" --amplitude 0.000001 \
      --warmup 5 --duration 30 --repetitions 3 --csv "$out/measurements.csv"
  done
done
