"""Comprueba una serie completa y calcula el uso máximo a partir de cada bloque."""
import argparse
import csv
import io
from decimal import Decimal
from itertools import product
from pathlib import Path
from zipfile import ZipFile

INSTANCIAS = (1, 8, 32)
TAMANOS = (128, 256, 512, 1024)
REPETICIONES = (1, 2, 3)
LIMITE = Decimal(80)


def nivel(uso):
    return "Bueno" if uso <= LIMITE else "No favorable"


def porcentaje(trabajo, frames, tasa):
    if not trabajo.is_finite() or trabajo < 0 or frames <= 0 or tasa <= 0:
        raise ValueError("Tiempo, tamaño o frecuencia inválidos")
    return trabajo * tasa / (frames * 10000)


def nombre(inst, frames, rep):
    return f"measurements_48000Hz_{frames}f_{inst}inst_rep{rep}"


def registros(archivo, ruta):
    with archivo.open(ruta) as entrada:
        yield from csv.DictReader(io.TextIOWrapper(entrada, encoding="utf-8"))


def evaluar(archivo):
    esperados = sorted(nombre(i, f, r) + sufijo
                       for i, f, r in product(INSTANCIAS, TAMANOS, REPETICIONES)
                       for sufijo in (".csv", ".metadata.csv"))
    if sorted(archivo.namelist()) != esperados:
        raise ValueError("Se requieren exactamente 36 CSV y sus 36 metadatos")
    for inst, frames in product(INSTANCIAS, TAMANOS):
        bloques = errores = agotados = 0
        maximo = Decimal(0)
        mayor_trabajo = Decimal(0)
        for rep in REPETICIONES:
            base = nombre(inst, frames, rep)
            meta, = registros(archivo, base + ".metadata.csv")
            requisitos = dict(actual_sample_rate="48000", requested_sample_rate="48000",
                              requested_frames=str(frames), channels="2", sample_format="F32",
                              backend="pipewire", telemetry_dropped="0")
            if any(meta[k] != v for k, v in requisitos.items()):
                raise ValueError(f"{base}: revisar condiciones o pérdidas de telemetría")
            if meta["first_cpal_error"] == "StreamInvalidated":
                raise ValueError(f"{base}: flujo interrumpido, conservar aparte y repetir")
            errores += int(meta["cpal_errors"])
            n = 0
            for fila in registros(archivo, base + ".csv"):
                largo, tasa = int(fila["frames"]), int(fila["sample_rate"])
                if (largo, tasa, fila["channels"]) != (frames, 48000, "2"):
                    raise ValueError(f"{base}: condiciones efectivas distintas en bloque {n + 1}")
                trabajo = Decimal(fila["work_us"])
                uso = porcentaje(trabajo, largo, tasa)
                mayor_trabajo = max(mayor_trabajo, trabajo)
                maximo = max(maximo, uso)
                agotados += uso >= 100
                n += 1
            if not n:
                raise ValueError(f"{base}: repetición vacía")
            bloques += n
        yield dict(instancias=inst, frames=frames, ejecuciones=len(REPETICIONES),
                   bloques=bloques, trabajo_us=mayor_trabajo,
                   presupuesto_us=Decimal(frames * 1000000) / 48000,
                   umax=maximo, nivel=nivel(maximo), agotados=agotados, cpal=errores)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("zip", type=Path)
    parser.add_argument("salida", type=Path)
    args = parser.parse_args()
    with ZipFile(args.zip) as archivo:
        filas = list(evaluar(archivo))
    with args.salida.open("w", encoding="utf-8", newline="") as salida:
        writer = csv.DictWriter(salida, fieldnames=filas[0], lineterminator="\n")
        writer.writeheader()
        writer.writerows(filas)
    print(sum(f["bloques"] for f in filas), "bloques,",
          sum(f["nivel"] == "Bueno" for f in filas), "configuraciones con buen rendimiento temporal")


if __name__ == "__main__":
    main()
