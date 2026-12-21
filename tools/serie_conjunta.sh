#!/usr/bin/env bash
# Ejecutar desde la raíz, con el binario release compilado.
set -euo pipefail
modo=${1:?Indique piloto o validacion}
out=${2:?Indique una carpeta nueva}
case "$modo" in
  piloto) duraciones=(15 30 60 120); cargas=(32); bloques=(128);;
  validacion) [[ ${3:-} =~ ^(30|120)$ ]] || exit 2
    duraciones=("$3"); cargas=(1 8 32); bloques=(128 256 512 1024);;
  *) exit 2;;
esac
mkdir "$out"
original=$(pw-metadata -n settings | sed -n "s/.*key:'clock.force-quantum' value:'\([0-9]*\)'.*/\1/p")
[[ $original =~ ^[0-9]+$ ]] || exit 1
monitor=
limpiar() {
  if [[ -n $monitor ]]; then kill "$monitor" 2>/dev/null || true; fi
  pw-metadata -n settings 0 clock.force-quantum "$original"
}
trap limpiar EXIT
trap 'exit 1' INT TERM
for t in "${duraciones[@]}"; do
  dir="$out/${t}s"
  mkdir "$dir"
  for i in "${cargas[@]}"; do
    for f in "${bloques[@]}"; do
      pw-metadata -n settings 0 clock.force-quantum "$f"
      date -Is
      stdbuf -oL pw-top -b > "$dir/pw-${i}-${f}.log" &
      monitor=$!
      target/release/pulsetable-realtime --table pulsetable-realtime/data/quena_pulse_table.wav \
        --table-frequency 519.22 --frequency 519.22 --sample-rate 48000 \
        --instances "$i" --buffer-size "$f" --amplitude 0.000001 \
        --warmup 5 --duration "$t" --repetitions 3 --csv "$dir/measurements.csv"
      kill "$monitor" 2>/dev/null || true
      wait "$monitor" || true
      monitor=
    done
  done
done
