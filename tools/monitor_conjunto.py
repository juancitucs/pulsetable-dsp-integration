"""Conserva únicamente las lecturas del nodo activo del prototipo en pw-top."""
import argparse
from itertools import product
from pathlib import Path

from analizar_conjunta import DURACIONES, exportar
from evaluar_serie import INSTANCIAS, TAMANOS


def lecturas(ruta):
    ciclo = 0
    for linea in ruta.read_text().splitlines():
        campos = linea.split()
        if campos[:2] == ["S", "ID"]:
            ciclo += 1
        if not campos or campos[0] != "R" or campos[-1] != "pulsetable-realtime":
            continue
        yield dict(lectura=ciclo, nodo=int(campos[1]), quantum=int(campos[2]),
                   tasa=int(campos[3]), err=int(campos[8]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("piloto", type=Path)
    parser.add_argument("conjunta", type=Path)
    parser.add_argument("destino", type=Path)
    args = parser.parse_args()
    duracion, = [int(p.stem[:-1]) for p in args.conjunta.glob("*s") if p.is_dir() and p.stem[:-1].isdigit()]
    grupos = [("piloto", args.piloto, t, 32, 128) for t in DURACIONES]
    grupos.extend(("conjunta", args.conjunta, duracion, i, f)
                  for i, f in product(INSTANCIAS, TAMANOS))
    datos, resumen = [], []
    for serie, raiz, segundos, i, f in grupos:
        ruta = raiz / f"{segundos}s" / f"pw-{i}-{f}.log"
        filas = list(lecturas(ruta))
        if not filas:
            raise ValueError(f"{ruta}: sin lecturas del nodo activo")
        grupo = dict(serie=serie, segundos=segundos, instancias=i, frames=f)
        datos.extend({**grupo, **fila} for fila in filas)
        resumen.append(dict(**grupo, lecturas=len(filas), err_max=max(r["err"] for r in filas)))
    exportar(args.destino / "pw-top.csv", datos)
    exportar(args.destino / "monitor.csv", resumen)


if __name__ == "__main__":
    main()
