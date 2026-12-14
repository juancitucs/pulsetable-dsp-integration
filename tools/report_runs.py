#!/usr/bin/env python3
"""Exporta el resumen y la figura del informe a partir de los registros crudos."""
from __future__ import annotations

import argparse
from pathlib import Path
from statistics import median

import matplotlib.pyplot as plt

from summarize_runs import summarize, write_csv


def decimal(value: float, digits: int = 2) -> str:
    return f"{value:.{digits}f}".replace(".", ",")


def configuration_rows(runs: list[dict]) -> list[dict]:
    groups = {}
    for run in runs:
        _, _, _, instance_tag, _ = Path(str(run["file"])).stem.split("_")
        key = (int(instance_tag.removesuffix("inst")), int(run["requested_frames"]))
        groups.setdefault(key, []).append(run)

    rows = []
    for (instances, requested), repetitions in sorted(groups.items()):
        low = min(run["min_frames"] for run in repetitions)
        high = max(run["max_frames"] for run in repetitions)
        blocks = sum(run["blocks"] for run in repetitions)
        over = sum(run["work_intervals_at_or_over_budget"] for run in repetitions)
        rows.append({
            "instancias": instances,
            "solicitados": requested,
            "efectivos": str(low) if low == high else f"{low}–{high}",
            "dsp_p99_us": median(run["dsp_us_p99"] for run in repetitions),
            "trabajo_p99_us": median(run["work_us_p99"] for run in repetitions),
            "trabajo_max_us": max(run["work_us_p100"] for run in repetitions),
            "margen_min_us": min(run["min_work_margin_us"] for run in repetitions),
            "utilizacion_media_pct": median(run["mean_work_utilization_pct"] for run in repetitions),
            "bloques": blocks,
            "alcanza_presupuesto": over,
            "porcentaje_alcanza_presupuesto": 100 * over / blocks,
        })
    return rows


def save_plot(rows: list[dict], path: Path) -> None:
    sizes = sorted({row["solicitados"] for row in rows})
    instances = sorted({row["instancias"] for row in rows})
    fig, axes = plt.subplots(1, 2, figsize=(7.4, 3.1), layout="constrained", sharey=True)
    for axis, metric, title in zip(
        axes, ("dsp_p99_us", "trabajo_p99_us"), ("Síntesis DSP", "Trabajo instrumentado")
    ):
        for count, marker in zip(instances, ("o", "s", "^")):
            series = [row for row in rows if row["instancias"] == count]
            axis.plot(
                [sizes.index(row["solicitados"]) for row in series],
                [row[metric] for row in series],
                marker=marker, label=f"{count} inst.",
            )
        axis.set(title=title, xlabel="Frames solicitados")
        axis.set_xticks(range(len(sizes)), sizes)
        axis.grid(axis="y", alpha=0.25)
    axes[0].set_ylabel("Mediana de P99 (µs)")
    axes[1].legend(loc="upper left", frameon=False)
    fig.savefig(path, metadata={"CreationDate": None})
    plt.close(fig)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("records", type=Path, help="Directorio con los CSV crudos y sus metadatos.")
    parser.add_argument("output", type=Path, help="Directorio para el resumen y la figura.")
    args = parser.parse_args()

    files = sorted(args.records.glob("measurements_*_rep[0-9]*.csv"))
    files = [path for path in files if not path.name.endswith(".metadata.csv")]
    if not files:
        parser.error("no se encontraron mediciones")
    runs = [summarize(path) for path in files]
    if any(run["blocks"] == 0 or run["requested_frames"] == "not_recorded" for run in runs):
        parser.error("hay registros vacíos o sin metadatos de configuración")
    rows = configuration_rows(runs)
    display = []
    for row in rows:
        display.append({
            key: decimal(value, 4 if key == "porcentaje_alcanza_presupuesto" else 2)
            if isinstance(value, float) else value
            for key, value in row.items()
        })
    write_csv(args.output / "por_configuracion.csv", display)
    write_csv(args.output / "por_ejecucion.csv", runs)
    save_plot(rows, args.output / "tiempos_p99.pdf")


if __name__ == "__main__":
    main()
