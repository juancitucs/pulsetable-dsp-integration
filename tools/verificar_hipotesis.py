"""Reproduce la tabla 7 y evalúa retrospectivamente la hipótesis del plan."""
import csv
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
    print("Las 12 filas coinciden con el CSV de la tabla 7 y la figura 5.")


def mostrar_origen(archivo, pico):
    print("\nOrigen de la mayor utilización de la tabla 7")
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


def main():
    print(ZIP)
    with ZipFile(ZIP) as archivo:
        filas = list(evaluar(archivo))
        comprobar_tabla(filas)
        print("Inst. Frames Bloques  Uso máx. (%)  CPAL  Cumple ambas")
        tiempo = estabilidad = ambas = 0
        for r in filas:
            temporal = r["umax"] <= LIMITE
            estable = r["cpal"] == 0
            tiempo += temporal
            estabilidad += estable
            ambas += temporal and estable
            print(f"{r['instancias']:5} {r['frames']:6} {r['bloques']:7} {r['umax']:13.2f}"
                  f" {r['cpal']:5}  {'Sí' if temporal and estable else 'No'}")
        mostrar_origen(archivo, max(filas, key=lambda r: r["umax"]))
    print(f"\n{sum(r['ejecuciones'] for r in filas)} ejecuciones, {sum(r['bloques'] for r in filas)} bloques.")
    print(f"Tiempo ≤ {LIMITE} %: {tiempo}/12. Cero avisos: {estabilidad}/12. Ambas: {ambas}/12.")
    print("Hipótesis conjunta (retrospectiva):", "respaldada" if ambas == len(filas) else "no respaldada")


if __name__ == "__main__":
    main()
