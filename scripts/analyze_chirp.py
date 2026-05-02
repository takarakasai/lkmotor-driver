#!/usr/bin/env python3
"""Frequency-binned chirp analysis for mit_chirp / pos_chirp CSVs.

For each CSV: bins samples by instantaneous chirp frequency, then per bin
computes amplitude ratio (|meas|/|target|), phase lag (estimated from RMS
projection), and tracking-error metrics. Also plots:

  fig 1  position vs. time (target & measured) for both runs
  fig 2  Bode-style: magnitude (dB) and phase lag (deg) vs. frequency
  fig 3  measured & commanded current vs. time
  fig 4  cycle_ms histogram per run

Plots are written to the directory of the **first** input CSV (convention:
`analyze/YYYY-MM-DD/`).

Usage:
    python3 scripts/analyze_chirp.py analyze/YYYY-MM-DD/mit_chirp.csv \
                                     analyze/YYYY-MM-DD/pos_chirp.csv
"""

import sys
import csv
from pathlib import Path

import numpy as np
import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt


def load_csv(path):
    """Return dict of column-name -> 1D numpy array."""
    with open(path) as f:
        rdr = csv.reader(f)
        header = next(rdr)
        rows = [r for r in rdr]
    arr = np.array(rows, dtype=float)
    return {col: arr[:, i] for i, col in enumerate(header)}, header


def freq_bin_response(t, freq, target, meas, n_bins=40, f_min=None, f_max=None):
    """Bin (target, meas) by instantaneous frequency, compute |meas|/|target|
    amplitude and phase lag per bin via least-squares projection of meas onto
    {sin(phi), cos(phi)} (target ≈ A·sin(phi))."""
    if f_min is None:
        f_min = freq.min()
    if f_max is None:
        f_max = freq.max()
    bin_edges = np.linspace(f_min, f_max, n_bins + 1)
    bin_centers = 0.5 * (bin_edges[:-1] + bin_edges[1:])
    mag = np.full(n_bins, np.nan)
    phase_deg = np.full(n_bins, np.nan)
    rms_err = np.full(n_bins, np.nan)
    for i in range(n_bins):
        mask = (freq >= bin_edges[i]) & (freq < bin_edges[i + 1])
        if mask.sum() < 8:
            continue
        tgt = target[mask]
        ms = meas[mask]
        # Estimate the chirp phase per sample inside this narrow bin from target:
        # since target = A·sin(phi), recover phi via atan2(target, target_dot).
        # Simpler: fit meas = a·sin(phi) + b·cos(phi) where phi is read from
        # target normalised to unit amplitude in the bin.
        amp_tgt = np.sqrt(np.mean(tgt * tgt) * 2)  # RMS·√2 ≈ peak
        if amp_tgt < 1e-9:
            continue
        # Use Hilbert transform indirectly via local sin/cos basis from target
        # & its derivative. Fall back: use ratio of RMS as magnitude.
        amp_ms = np.sqrt(np.mean(ms * ms) * 2)
        mag[i] = amp_ms / amp_tgt
        # Phase lag: cross-correlation between tgt and ms at zero lag, then
        # arccos of normalised inner product gives phase.
        norm = np.sqrt(np.mean(tgt * tgt) * np.mean(ms * ms))
        if norm > 1e-12:
            cosphi = np.clip(np.mean(tgt * ms) / norm, -1.0, 1.0)
            # Sign: positive lag if meas lags tgt (meas peaks later).
            # Approximate sign using derivative of tgt vs sign of ms.
            tgt_dot = np.gradient(tgt, t[mask])
            sin_sign = np.sign(np.mean(tgt_dot * ms))
            phase_deg[i] = -np.degrees(np.arccos(cosphi)) * sin_sign
        rms_err[i] = np.sqrt(np.mean((tgt - ms) ** 2))
    return bin_centers, mag, phase_deg, rms_err


def main():
    if len(sys.argv) < 2:
        print("usage: analyze_chirp.py <csv>...", file=sys.stderr)
        sys.exit(1)

    paths = [Path(p) for p in sys.argv[1:]]
    runs = []
    for p in paths:
        data, header = load_csv(p)
        runs.append((p.stem, data, header))

    # Plots go alongside the first input CSV (convention:
    # `analyze/YYYY-MM-DD/<run>.csv`). All inputs are expected to share a dir.
    out_dir = paths[0].parent.resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    parent_dirs = {p.parent.resolve() for p in paths}
    if len(parent_dirs) > 1:
        print(
            f"warning: input CSVs span {len(parent_dirs)} directories; plots → {out_dir}",
            file=sys.stderr,
        )
    print(f"output directory: {out_dir}")
    print(f"loaded {len(runs)} runs:")
    for name, d, _ in runs:
        n = len(d["t_s"])
        avg_cyc = np.mean(d["cycle_ms"])
        print(
            f"  {name:<32}  n={n:>5}  duration={d['t_s'][-1]:.2f}s  cycle_avg={avg_cyc:.2f}ms"
        )

    # ---------- fig 1: position vs time ----------
    fig, axes = plt.subplots(len(runs), 1, figsize=(12, 3.2 * len(runs)), sharex=True)
    if len(runs) == 1:
        axes = [axes]
    for ax, (name, d, _) in zip(axes, runs):
        ax.plot(d["t_s"], np.degrees(d["target_pos_rad"]), label="target", lw=0.6, color="C0")
        ax.plot(d["t_s"], np.degrees(d["meas_pos_rad"]), label="measured", lw=0.6, color="C3", alpha=0.85)
        ax.set_ylabel("position [deg]")
        ax.set_title(f"{name} — position tracking")
        ax.legend(loc="upper right", fontsize=8)
        ax.grid(alpha=0.3)
    axes[-1].set_xlabel("t [s]")
    fig.tight_layout()
    p1 = out_dir / "chirp_position_vs_time.png"
    fig.savefig(p1, dpi=110)
    print(f"  → {p1.name}")

    # ---------- fig 2: Bode-like (magnitude + phase) ----------
    fig, (ax_m, ax_p, ax_e) = plt.subplots(3, 1, figsize=(11, 9), sharex=True)
    for name, d, _ in runs:
        bc, mag, phase_deg, rms_err = freq_bin_response(
            d["t_s"], d["freq_hz"], d["target_pos_rad"], d["meas_pos_rad"], n_bins=40
        )
        ax_m.semilogx(bc, 20 * np.log10(np.where(mag > 0, mag, np.nan)), "o-", label=name, ms=3)
        ax_p.semilogx(bc, phase_deg, "o-", label=name, ms=3)
        ax_e.semilogx(bc, np.degrees(rms_err), "o-", label=name, ms=3)
    ax_m.set_ylabel("|meas|/|target|  [dB]")
    ax_m.axhline(0.0, color="k", lw=0.5, alpha=0.5)
    ax_m.axhline(-3.0, color="orange", lw=0.5, ls="--", label="-3 dB")
    ax_m.set_title("closed-loop magnitude response (positional)")
    ax_m.legend(loc="lower left", fontsize=8)
    ax_m.grid(which="both", alpha=0.3)
    ax_p.set_ylabel("phase lag [deg]")
    ax_p.axhline(-90.0, color="orange", lw=0.5, ls="--", label="-90°")
    ax_p.set_title("closed-loop phase response")
    ax_p.legend(loc="lower left", fontsize=8)
    ax_p.grid(which="both", alpha=0.3)
    ax_e.set_xlabel("frequency [Hz]")
    ax_e.set_ylabel("RMS tracking err [deg]")
    ax_e.set_title("tracking error vs frequency")
    ax_e.legend(loc="upper left", fontsize=8)
    ax_e.grid(which="both", alpha=0.3)
    fig.tight_layout()
    p2 = out_dir / "chirp_bode.png"
    fig.savefig(p2, dpi=110)
    print(f"  → {p2.name}")

    # ---------- fig 3: current vs time ----------
    fig, axes = plt.subplots(len(runs), 1, figsize=(12, 3.0 * len(runs)), sharex=True)
    if len(runs) == 1:
        axes = [axes]
    for ax, (name, d, header) in zip(axes, runs):
        ax.plot(d["t_s"], d["meas_current_a"], label="measured iq", lw=0.5, color="C2")
        if "cmd_current_a" in d:
            ax.plot(d["t_s"], d["cmd_current_a"], label="cmd (sent)", lw=0.5, color="C1", alpha=0.7)
        ax.axhline(33.0, color="r", lw=0.4, ls="--", alpha=0.7, label="MG ±33 A")
        ax.axhline(-33.0, color="r", lw=0.4, ls="--", alpha=0.7)
        ax.set_ylabel("current [A]")
        ax.set_title(f"{name} — current")
        ax.legend(loc="upper right", fontsize=8)
        ax.grid(alpha=0.3)
    axes[-1].set_xlabel("t [s]")
    fig.tight_layout()
    p3 = out_dir / "chirp_current.png"
    fig.savefig(p3, dpi=110)
    print(f"  → {p3.name}")

    # ---------- fig 4: cycle ms histogram ----------
    fig, ax = plt.subplots(1, 1, figsize=(10, 4))
    bins = np.linspace(0, 12, 60)
    for name, d, _ in runs:
        ax.hist(d["cycle_ms"], bins=bins, alpha=0.5, label=f"{name} (avg {np.mean(d['cycle_ms']):.2f}ms)")
    ax.set_xlabel("cycle [ms]")
    ax.set_ylabel("count")
    ax.set_title("cycle duration distribution")
    ax.legend()
    ax.grid(alpha=0.3)
    fig.tight_layout()
    p4 = out_dir / "chirp_cycle_hist.png"
    fig.savefig(p4, dpi=110)
    print(f"  → {p4.name}")

    # ---------- numerical summary ----------
    print("\n== per-run summary ==")
    for name, d, _ in runs:
        peak_err_deg = np.degrees(np.max(np.abs(d["target_pos_rad"] - d["meas_pos_rad"])))
        peak_meas_a = np.max(np.abs(d["meas_current_a"]))
        peak_cmd_a = np.max(np.abs(d.get("cmd_current_a", np.array([0.0]))))
        # Bandwidth: frequency where |meas|/|target| crosses -3 dB.
        bc, mag, _, _ = freq_bin_response(
            d["t_s"], d["freq_hz"], d["target_pos_rad"], d["meas_pos_rad"], n_bins=80
        )
        valid = ~np.isnan(mag)
        f_3db = None
        if valid.sum() > 2:
            mag_db = 20 * np.log10(np.where(mag[valid] > 0, mag[valid], 1e-12))
            f_v = bc[valid]
            below = np.where(mag_db < -3.0)[0]
            if below.size > 0:
                f_3db = f_v[below[0]]
        print(f"  {name}")
        print(f"    peak |err|       : {peak_err_deg:6.2f}°")
        print(f"    peak |meas iq|   : {peak_meas_a:6.2f} A")
        print(f"    peak |cmd|       : {peak_cmd_a:6.2f} A")
        print(f"    -3 dB cutoff     : {f_3db:.2f} Hz" if f_3db else "    -3 dB cutoff     : (not crossed in sweep)")
        print(f"    avg cycle / max  : {np.mean(d['cycle_ms']):.2f} / {np.max(d['cycle_ms']):.2f} ms")


if __name__ == "__main__":
    main()
