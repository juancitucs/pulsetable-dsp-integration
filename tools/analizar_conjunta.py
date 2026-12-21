"""Analiza los ZIP de la prueba de duración y de la validación conjunta."""
import argparse
import csv
from decimal import Decimal
from itertools import product
from pathlib import Path
from zipfile import ZipFile

from evaluar_serie import (INSTANCIAS, TAMANOS, REPETICIONES, LIMITE, evaluar,
                           nombre, porcentaje, registros)

DURACIONES = (15, 30, 60, 120)


def clasificar(uso, errores):
    if errores < 0:
        raise ValueError("El recuento de errores debe ser no negativo")
    return "Bueno" if uso <= LIMITE and errores == 0 else "No favorable"


def elegir(filas):
    condiciones = {r["segundos"]: (r["maximo"] <= LIMITE, r["cpal"] == 0) for r in filas}
    if set(condiciones) != set(DURACIONES):
        raise ValueError("Se requieren las cuatro duraciones")
    return 30 if all(condiciones[t] == (True, True) for t in (30, 60, 120)) else 120


def verificar_duracion(n, frames, segundos, ruta):
    if abs(n * frames / 48000 - segundos) > 0.15:
        raise ValueError(f"{ruta}: revisar duración antes de continuar, {n} bloques")


def piloto(archivo):
    esperados = sorted(f"{t}s/{nombre(32, 128, r)}{sufijo}"
                       for t, r in product(DURACIONES, REPETICIONES)
                       for sufijo in (".csv", ".metadata.csv"))
    if sorted(archivo.namelist()) != esperados:
        raise ValueError("Se requieren tres pares de archivos por duración")
    for t in DURACIONES:
        errores = cantidad = 0
        maximos = []
        for rep in REPETICIONES:
            base = f"{t}s/{nombre(32, 128, rep)}"
            meta, = registros(archivo, base + ".metadata.csv")
            requisitos = dict(requested_frames="128", requested_sample_rate="48000",
                              actual_sample_rate="48000", channels="2", sample_format="F32",
                              backend="pipewire", telemetry_dropped="0")
            if (any(meta[k] != v for k, v in requisitos.items())
                    or meta["first_cpal_error"] == "StreamInvalidated"):
                raise ValueError(f"{base}: revisar condiciones de captura")
            errores += int(meta["cpal_errors"])
            n = 0
            maximo = Decimal(0)
            for fila in registros(archivo, base + ".csv"):
                if (fila["frames"], fila["channels"], fila["sample_rate"]) != ("128", "2", "48000"):
                    raise ValueError(f"{base}: bloque inesperado")
                maximo = max(maximo, porcentaje(Decimal(fila["work_us"]), 128, 48000))
                n += 1
            verificar_duracion(n, 128, t, base)
            maximos.append(maximo)
            cantidad += n
        yield dict(segundos=t, bloques=cantidad, rep1=maximos[0], rep2=maximos[1],
                   rep3=maximos[2], maximo=max(maximos), rango=max(maximos) - min(maximos),
                   cpal=errores, nivel=clasificar(max(maximos), errores))


def conjunta(archivo, segundos):
    for i, f, r in product(INSTANCIAS, TAMANOS, REPETICIONES):
        ruta = nombre(i, f, r) + ".csv"
        with archivo.open(ruta) as entrada:
            verificar_duracion(sum(1 for _ in entrada) - 1, f, segundos, ruta)
    for fila in evaluar(archivo):
        yield dict(**fila, estabilidad="Favorable" if fila["cpal"] == 0 else "No favorable",
                   conjunto=clasificar(fila["umax"], fila["cpal"]))


def exportar(ruta, filas):
    with ruta.open("w", encoding="utf-8", newline="") as salida:
        writer = csv.DictWriter(salida, fieldnames=filas[0], lineterminator="\n")
        writer.writeheader()
        writer.writerows(filas)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("carpeta", type=Path, help="Contiene piloto.zip y, en su caso, mediciones.zip")
    parser.add_argument("--solo-piloto", action="store_true")
    args = parser.parse_args()
    with ZipFile(args.carpeta / "piloto.zip") as archivo:
        filas = list(piloto(archivo))
    exportar(args.carpeta / "piloto.csv", filas)
    segundos = elegir(filas)
    if not args.solo_piloto:
        with ZipFile(args.carpeta / "mediciones.zip") as archivo:
            exportar(args.carpeta / "conjunta.csv", list(conjunta(archivo, segundos)))
    print(segundos)


if __name__ == "__main__":
    main()
