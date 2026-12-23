"""Contrasta las doce medias de máximos con tres ejecuciones por carga."""
import csv
from math import sqrt, hypot
from statistics import mean, stdev
from decimal import Decimal
from pathlib import Path
from zipfile import ZipFile

from evaluar_serie import LIMITE, REPETICIONES, evaluar, nombre, porcentaje, registros

RAIZ = Path(__file__).resolve().parents[1]
ZIP = RAIZ / "pulsetable-realtime/results/validacion/mediciones.zip"
TABLA = RAIZ.parent / "assets/resultados/validacion.csv"


def comprobar_tabla(filas):
    if not TABLA.is_file():
        print("Sin el CSV externo de Typst. Se informa solo el cálculo original.")
        return
    with TABLA.open(encoding="utf-8", newline="") as archivo:
        tabla = list(csv.DictReader(archivo))
    if tabla != [{k: str(v) for k, v in fila.items()} for fila in filas]:
        raise ValueError("El CSV de Typst difiere del cálculo. Revisar antes de presentar.")
    print("Las 12 filas coinciden con el CSV de los máximos globales archivados.")


def mostrar_origen(archivo, pico):
    print("\nOrigen de la mayor utilización por ejecución")
    for rep in REPETICIONES:
        ruta = nombre(pico["instancias"], pico["frames"], rep) + ".csv"
        for linea, fila in enumerate(registros(archivo, ruta), start=2):
            trabajo = Decimal(fila["work_us"])
            frames, tasa = int(fila["frames"]), int(fila["sample_rate"])
            if porcentaje(trabajo, frames, tasa) == pico["umax"]:
                print(f"{ruta}, línea {linea} (cabecera en la línea 1)")
                print(f"Presupuesto = {frames} / {tasa} × 1 000 000 = {pico['presupuesto_us']:.6f} µs")
                print(f"Uso = 100 × {trabajo} µs / presupuesto = {pico['umax']} %")
    print("\nAvisos de CPAL en los metadatos de las ejecuciones completas")
    for ruta in sorted(archivo.namelist()):
        if ruta.endswith(".metadata.csv"):
            meta, = registros(archivo, ruta)
            if int(meta["cpal_errors"]):
                print(ruta, "avisos =", meta["cpal_errors"], "primer tipo =", meta["first_cpal_error"])


def contraste(maximos):
    """Cola izquierda para gl=2. La forma racionalizada evita cancelación."""
    if len(maximos) != 3:
        raise ValueError("La fórmula cerrada requiere tres observaciones")
    media = mean(maximos)
    ee = stdev(maximos) / sqrt(3)
    if not ee:
        return None
    t = (media - float(LIMITE)) / ee
    h = hypot(t, sqrt(2))
    cola = 1 / (h * (h + abs(t)))
    p = cola if t <= 0 else 1 - cola
    # Cuantil 0,95 de t con dos grados de libertad.
    superior = media + ee * .90 * sqrt(2 / (1 - .90**2))
    return t, p, superior


def pruebas(archivo, filas):
    for fila in filas:
        i, f = fila["instancias"], fila["frames"]
        maximos = []
        for rep in REPETICIONES:
            ruta = nombre(i, f, rep) + ".csv"
            pico = max(porcentaje(Decimal(b["work_us"]), f, int(b["sample_rate"]))
                       for b in registros(archivo, ruta))
            maximos.append(float(pico))
        yield i, f, maximos, contraste(maximos), fila["cpal"]


def main():
    with ZipFile(ZIP) as archivo:
        filas = list(evaluar(archivo))
        comprobar_tabla(filas)
        serie = list(pruebas(archivo, filas))
        print("Inst. Frames    Media       t         p         LS95   CPAL")
        for i, f, u, prueba, errores in serie:
            valores = "%9.2f %10.4g %8.3f" % prueba if prueba else "Contraste no definido"
            print(f"{i:4} {f:6} {mean(u):8.3f} {valores} {errores:5}")
        mostrar_origen(archivo, max(filas, key=lambda r: r["umax"]))
    if all(r[3] for r in serie):
        p = max(r[3][1] for r in serie)
        print(f"p global = {p:.10g}. Rechazo bajo el modelo: {p <= .05}.")
    print("Análisis exploratorio. Independencia y normalidad sin verificar.")


if __name__ == "__main__":
    main()
