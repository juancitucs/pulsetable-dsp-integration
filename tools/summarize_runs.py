#!/usr/bin/env python3
"""Resume cada repetición y compara resúmenes entre ejecuciones de configuración."""
from __future__ import annotations

import argparse
import csv
import re
from pathlib import Path

import numpy as np


PERCENTILES = (50, 95, 99, 100)


def read_rows(path: Path) -> list[dict[str, str]]:
    with path.open(newline="", encoding="utf-8") as source:
        return list(csv.DictReader(source))


def summarize(path: Path) -> dict[str, str | int | float]:
    rows = read_rows(path)
    result: dict[str, str | int | float] = {"file": path.name, "blocks": len(rows)}
    for column in ("dsp_us", "work_us"):
        values = np.asarray([float(row[column]) for row in rows], dtype=float)
        result[f"{column}_mean"] = float(values.mean()) if values.size else 0.0
        for percentile in PERCENTILES:
            result[f"{column}_p{percentile}"] = float(np.percentile(values, percentile)) if values.size else 0.0
    if rows:
        frames = np.asarray([int(row["frames"]) for row in rows], dtype=int)
        rates = np.asarray([int(row["sample_rate"]) for row in rows], dtype=float)
        deadlines = frames / rates * 1_000_000
        work = np.asarray([float(row["work_us"]) for row in rows], dtype=float)
        dsp = np.asarray([float(row["dsp_us"]) for row in rows], dtype=float)
        result.update(
            sample_rate_hz=int(np.median(rates)),
            min_frames=int(frames.min()),
            max_frames=int(frames.max()),
            mean_deadline_us=float(deadlines.mean()),
            mean_dsp_utilization_pct=float(np.mean(dsp / deadlines * 100)),
            mean_work_utilization_pct=float(np.mean(work / deadlines * 100)),
            mean_work_margin_us=float(np.mean(deadlines - work)),
            min_work_margin_us=float(np.min(deadlines - work)),
            work_intervals_at_or_over_budget=int(np.count_nonzero(work >= deadlines)),
        )
    else:
        result.update(sample_rate_hz=0, min_frames=0, max_frames=0, mean_deadline_us=0.0,
                      mean_dsp_utilization_pct=0.0, mean_work_utilization_pct=0.0,
                      mean_work_margin_us=0.0, min_work_margin_us=0.0,
                      work_intervals_at_or_over_budget=0)
    metadata_path = path.with_suffix(".metadata.csv")
    metadata = read_rows(metadata_path)[0] if metadata_path.exists() and read_rows(metadata_path) else {}
    for field in ("requested_sample_rate", "actual_sample_rate", "requested_frames", "channels",
                  "sample_format", "host", "backend", "device", "cpal_errors",
                  "cpal_xrun_errors", "telemetry_dropped", "first_cpal_error"):
        result[field] = metadata.get(field, "not_recorded")
    return result


def configuration_summaries(runs: list[dict[str, str | int | float]]) -> list[dict[str, str | int | float]]:
    groups: dict[str, list[dict[str, str | int | float]]] = {}
    for run in runs:
        configuration = re.sub(r"_rep\d+$", "", Path(str(run["file"])).stem)
        groups.setdefault(configuration, []).append(run)
    output = []
    metrics = [f"{column}_{stat}" for column in ("dsp_us", "work_us")
               for stat in ("mean", "p50", "p95", "p99", "p100")]
    for name, repetitions in sorted(groups.items()):
        row: dict[str, str | int | float] = {
            "configuration": name,
            "repetitions": len(repetitions),
            "total_blocks": sum(int(run["blocks"]) for run in repetitions),
            "intervals_at_or_over_budget_total": sum(int(run["work_intervals_at_or_over_budget"]) for run in repetitions),
        }
        for metric in metrics:
            values = np.asarray([float(run[metric]) for run in repetitions])
            row[f"{metric}_mean_across_runs"] = float(values.mean())
            row[f"{metric}_min_across_runs"] = float(values.min())
            row[f"{metric}_max_across_runs"] = float(values.max())
        for metric in ("mean_work_utilization_pct", "mean_work_margin_us", "min_work_margin_us"):
            values = np.asarray([float(run[metric]) for run in repetitions])
            row[f"{metric}_mean_across_runs"] = float(values.mean())
            row[f"{metric}_min_across_runs"] = float(values.min())
            row[f"{metric}_max_across_runs"] = float(values.max())
        output.append(row)
    return output


def write_csv(path: Path, rows: list[dict[str, str | int | float]]) -> None:
    if not rows:
        return
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", newline="", encoding="utf-8") as destination:
        writer = csv.DictWriter(destination, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("inputs", nargs="+", type=Path, help="CSV de ejecución o patrón glob")
    parser.add_argument("--output", type=Path, default=Path("results/run_summaries.csv"))
    parser.add_argument("--configuration-output", type=Path, default=Path("results/configuration_summaries.csv"))
    args = parser.parse_args()
    files = sorted({match for item in args.inputs
                    for match in (item.parent.glob(item.name) if any(char in item.name for char in "*?[") else [item])
                    if match.is_file() and not match.name.endswith(".metadata.csv")})
    if not files:
        parser.error("no se encontraron CSV de mediciones")
    runs = [summarize(path) for path in files]
    write_csv(args.output, runs)
    write_csv(args.configuration_output, configuration_summaries(runs))
    print(f"Resumen por ejecución: {args.output} ({len(runs)} archivos)")
    print(f"Comparación entre repeticiones: {args.configuration_output}")


if __name__ == "__main__":
    main()
