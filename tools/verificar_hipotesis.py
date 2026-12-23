"""Reproduce la tabla 7 y evalúa retrospectivamente la hipótesis del plan."""
import csv
from math import comb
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


def contar_ejecuciones(archivo, filas):
    # Una ejecución con varios avisos solo cuenta una vez como desfavorable.
    exitos = []
    for fila in filas:
        i, f = fila["instancias"], fila["frames"]
        for rep in REPETICIONES:
            base = nombre(i, f, rep)
            meta, = registros(archivo, base + ".metadata.csv")
            pico = max(porcentaje(Decimal(b["work_us"]), f, int(b["sample_rate"]))
                       for b in registros(archivo, base + ".csv"))
            exitos.append(pico <= LIMITE and int(meta["cpal_errors"]) == 0)
    return sum(exitos), len(exitos)


def cola(n, k, p):
    return sum(comb(n, j) * p**j * (1-p)**(n-j) for j in range(k, n+1))


def referencia(n, k):
    # Inversión de la cola binomial para el límite exacto inferior unilateral del 95 %.
    lo, hi = 0.0, 1.0
    for _ in range(60):
        mid = (lo + hi) / 2
        if cola(n, k, mid) < .05:
            lo = mid
        else:
            hi = mid
    return cola(n, k, .5), lo


def main():
    print(ZIP)
    with ZipFile(ZIP) as archivo:
        filas = list(evaluar(archivo))
        comprobar_tabla(filas)
        k, n = contar_ejecuciones(archivo, filas)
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
    print(f"Ejecuciones favorables: {k}/{n} ({100*k/n:.2f} %). Predominio observado: {2*k > n}.")
    valor, limite = referencia(n, k)
    print(f"Solo como referencia bajo independencia y probabilidad común: p = {valor:.6g}, "
          f"IC unilateral del 95 % [{limite:.6f}, 1]. Supuestos sin verificar.")


if __name__ == "__main__":
    main()
