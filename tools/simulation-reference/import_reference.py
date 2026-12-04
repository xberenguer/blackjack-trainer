#!/usr/bin/env python3
"""Deterministically import audited native checkpoints; never extrapolate a study.

Normal invocation uses the included audited aggregate snapshot and takes seconds.
--capture PATH refreshes that snapshot from completed original replay folders,
verifying every original file hash first. Replaying is a separate explicit command.
"""
from __future__ import annotations

import argparse
import csv
from fractions import Fraction
import hashlib
from importlib.metadata import PackageNotFoundError, version
import json
import math
from pathlib import Path
import struct
import subprocess
import sys
import zlib

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
PROFILES = [0, 1, 3, 4, 5]
DECKS = [1, 6, 8]
BASES = [500, 1000, 2500]
PLANS = ["basic_flat", "hilo_flat", "hilo_ramp"]
HORIZONS = [100, 1000, 10000, 100000, 1000000]
DENOMINATORS = [10, 4, 2, 4, 10]
SNAPSHOT = HERE / "audit-inputs.json.zlib"
PAIRED_SNAPSHOT = HERE / "paired-inputs.json.zlib"
PAIRED_FIELDS = ["p10_cents", "p25_cents", "median_cents", "p75_cents", "p90_cents"]
COMPRESSION = {
    "format": "zlib", "encoder": "zopfli", "version": "0.4.3",
    "options": {"numiterations": 50, "blocksplitting": True, "blocksplittingmax": 15},
}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def compress_bank(raw):
    try:
        installed = version("zopfli")
    except PackageNotFoundError:
        raise SystemExit("Reference import requires zopfli==0.4.3; see tools/simulation-reference/README.md") from None
    if installed != COMPRESSION["version"]:
        raise SystemExit(f"Reference import requires zopfli==0.4.3, found {installed}")
    import zopfli.zlib

    packed = zopfli.zlib.compress(raw, **COMPRESSION["options"])
    assert zlib.decompress(packed) == raw
    return packed


def read_csv(path):
    with path.open() as f:
        return list(csv.DictReader(f))


def schedule():
    return sorted({h * i // 50 for h in HORIZONS for i in range(51)})


def capture(source):
    subprocess.run([sys.executable, str(HERE / "verify_replay.py"), str(source)], check=True)
    archive = {"schema": 1, "metadata": {}, "cases": []}
    for area in ["production", "short-production"]:
        metadata = json.loads((source / area / "metadata.json").read_text())
        assert metadata.get("completed_utc"), "Incomplete replay"
        assert not metadata.get("quick_smoke_only"), "Smoke runs cannot replace audited studies"
        assert metadata["samples_per_curve"] == (1000 if area == "production" else 10000)
        archive["metadata"][area] = metadata
        for case in metadata["cases"]:
            for filename, digest in case["files"].items():
                assert sha((source / area / filename).read_bytes()) == digest, filename
            folder = source / area / case["id"]
            aggregates = []
            for r in read_csv(folder / "final-checkpoints.csv"):
                aggregates.append([PLANS.index(r["mode"])] + [int(r[k]) for k in [
                    "round_opportunity", "sessions", "net_sum_cents",
                    "net_square_sum_cents2", "actual_rounds_sum"]])
            distributions = []
            for r in read_csv(folder / "final-distribution.csv"):
                distributions.append([PLANS.index(r["mode"])] + [int(r[k]) for k in [
                    "round_opportunity", "sessions", "p10_net_cent_hundredths",
                    "p25_net_cent_hundredths", "p50_net_cent_hundredths",
                    "p75_net_cent_hundredths", "p90_net_cent_hundredths",
                    "below_minimum", "above_start", "at_start"]])
            archive["cases"].append({"area": area, "id": case["id"],
                                     "aggregates": aggregates, "distributions": distributions})
    assert len(archive["cases"]) == 54
    SNAPSHOT.write_bytes(zlib.compress(json.dumps(archive, separators=(",", ":")).encode(), 9))


def capture_paired(source):
    """Capture completed, independently checked raw shared-Runner studies."""
    subprocess.run([sys.executable, str(source / "verify_study.py")], check=True, stdout=subprocess.PIPE)
    names = ["oracle.json", "study-provenance.json", "source-provenance.json", "verification-proof.json"]
    inputs = {name: (source / name).read_bytes() for name in names}
    metadata = json.loads(inputs["study-provenance.json"])
    verification = json.loads(inputs["verification-proof.json"])
    assert metadata["paired"] and metadata["source_hashes_unchanged_after_runs"]
    assert verification["all_checks_passed"] and verification["checked_raw_balances"] == 516000
    for run in metadata["runs"]:
        for name, output in run["outputs"].items():
            path = source / "outputs" / name
            assert sha(path.read_bytes()) == output["sha256"], path
    archive = {"schema": 1, "metadata": metadata,
               "source": json.loads(inputs["source-provenance.json"]),
               "verification": verification, "points": json.loads(inputs["oracle.json"]),
               "source_file_sha256": {name: sha(data) for name, data in inputs.items()}}
    PAIRED_SNAPSHOT.write_bytes(zlib.compress(json.dumps(archive, separators=(",", ":")).encode(), 9))


def varint(n):
    assert n >= 0
    out = bytearray()
    while n >= 128:
        out.append((n & 127) | 128)
        n >>= 7
    out.append(n)
    return out


def encode(rows):
    """Seven field-major delta/zigzag/ULEB128 series, zero-run token 0."""
    out = bytearray()
    for field in range(7):
        previous = run = 0
        for point in rows:
            delta = point[field] - previous
            previous = point[field]
            if delta == 0:
                run += 1
                continue
            if run:
                out.extend(b"\0" + varint(run))
                run = 0
            out.extend(varint((2 * delta if delta >= 0 else -2 * delta - 1) + 1))
        if run:
            out.extend(b"\0" + varint(run))
    return bytes(out)


def paired_bank():
    snapshot = PAIRED_SNAPSHOT.read_bytes()
    archive = json.loads(zlib.decompress(snapshot))
    metadata = archive["metadata"]
    assert archive["schema"] == 1 and metadata["sessions"] == 1000
    assert metadata["master_seed"] == 20261202 and metadata["paired"]
    assert metadata["only_changed_model_parameter"] == "starting_bankroll_cents"
    assert metadata["rules"] == {"decks": 6, "profile": 0, "H17": True, "DAS": True,
        "late_surrender": True, "blackjack": "3:2", "penetration_percent": 75,
        "table_minimum_cents": 500, "table_maximum_cents": 50000}
    assert metadata["policy"]["ramp"] == [1, 2, 4, 8, 12]
    assert metadata["policy"]["base_cents"] == metadata["policy"]["wager_increment_cents"] == 500
    assert metadata["policy"]["reload"] is False
    runs = {(run["starting_bankroll_cents"], run["round_limit"]): run for run in metadata["runs"]}
    assert set(runs) == {(start, h) for h in (10000, 100000) for start in (100000, 1000000)}
    indices = [128 * i // 50 for i in range(51)]
    records, endpoints, oracle, bounds, change_bounds = [], [], bytearray(), [], []
    for horizon in (10000, 100000):
        extent, change_extent = [], []
        for start in (100000, 1000000):
            rows = [p for p in archive["points"] if p["starting_bankroll_cents"] == start and p["round_limit"] == horizon]
            assert len(rows) == 129 and all(p["round"] == horizon * i // 128 for i, p in enumerate(rows))
            assert all(p["sessions"] == 1000 for p in rows)
            selected = [rows[i] for i in indices]
            encoded = []
            for point in selected:
                quantiles = []
                for field, denominator in zip(PAIRED_FIELDS, DENOMINATORS):
                    exact = (Fraction(point["exact_r7_cents"][field]) - start) * denominator / 250
                    assert exact.denominator == 1
                    quantiles.append(int(exact))
                    assert start + round(Fraction(int(exact) * 250, denominator)) == point[field]
                mean = round(Fraction(point["sum_cents"], 1000))
                assert mean == point["mean_balance_cents"]
                encoded.append(quantiles + [mean - start, point["below_minimum"]])
                values = [point[field] for field in PAIRED_FIELDS] + [mean]
                extent.extend(values)
                change_extent.extend(value - start for value in values)
                oracle.extend(struct.pack("<I7iHH", point["round"], *values,
                    round(point["mean_se_cents"]), point["below_minimum"], point["ahead"]))
            records.append(encode(encoded))
            end, run = rows[-1], runs[start, horizon]
            assert run["completed_sessions"] == 1000 and run["stopped_sessions"] == end["below_minimum"]
            endpoints.append(struct.pack("<QHI", run["actual_rounds"], end["ahead"], round(end["mean_se_cents"])))
        bounds.append((min(extent), max(extent)))
        change_bounds.append((min(change_extent), max(change_extent)))
    offsets = [0]
    for record in records:
        offsets.append(offsets[-1] + len(record))
    # The indices are derived, not interpolated: floor(h * floor(128*i/50) / 128).
    raw = b"BJBR" + bytes([1, 51, 7, 4]) + b"".join(endpoints)
    raw += b"".join(struct.pack("<I", x) for x in offsets) + b"".join(records)
    (HERE / "paired-points.bin.zlib").write_bytes(zlib.compress(oracle, 9))
    return raw, bounds, change_bounds, {"graphs": 4, "sessions": 1000, "checkpoint_indices": indices,
        "source_metadata": metadata, "source_file_sha256": archive["source_file_sha256"],
        "snapshot_sha256": sha(snapshot), "oracle_sha256": sha((HERE / "paired-points.bin.zlib").read_bytes())}


def build():
    snapshot_bytes = SNAPSHOT.read_bytes()
    archive = json.loads(zlib.decompress(snapshot_bytes))
    assert archive["schema"] == 1 and len(archive["cases"]) == 54
    source = {}
    for case in archive["cases"]:
        source[case["area"], case["id"]] = (
            {(r[0], r[1]): r[2:] for r in case["aggregates"]},
            {(r[0], r[1]): r[2:] for r in case["distributions"]})
    records, mapping, endpoints = [], [], []
    reference_csv = []
    reference_points = bytearray()
    for profile in PROFILES:
        for decks in DECKS:
            for base in BASES:
                for plan in range(3):
                    origin = ([("short-production", n) for n in schedule() if n <= 10000] +
                              [("production", n) for n in sorted({h*i//50 for h in HORIZONS[3:] for i in range(51)})]
                              if profile == 0 else [("production", n) for n in schedule()])
                    rows, original = [], {}
                    money_gcd = base // (10 if profile == 5 else 2)
                    for area, n in origin:
                        case = f"{decks}d-{base//100}" + ("" if area == "short-production" else f"-profile{profile}")
                        aggs, distributions = source[area, case]
                        samples, total, square_sum, actual_rounds = aggs[plan, n]
                        dn, *distribution = distributions[plan, n]
                        assert samples == dn and samples in [1000, 10000]
                        quantiles, below, ahead, at_start = distribution[:5], *distribution[5:]
                        normalized = []
                        for value, denominator in zip(quantiles, DENOMINATORS):
                            assert value * denominator % (money_gcd * 100) == 0
                            normalized.append(value * denominator // (money_gcd * 100))
                        variance = (Fraction(square_sum) - Fraction(total*total, samples)) / (samples-1)
                        se = math.sqrt(float(variance) / samples)
                        means = 100000 + round(Fraction(total, samples))
                        row = normalized + [means, below]
                        rows.append(row)
                        balances = [100000 + round(Fraction(v, 100)) for v in quantiles]
                        assert balances == sorted(balances) and balances[0] >= 0
                        original[area, n] = (samples, total, se, actual_rounds, below, ahead, balances)
                    packed = encode(rows)
                    if packed not in records:
                        records.append(packed)
                    mapping.append(records.index(packed))
                    for h in HORIZONS:
                        area = "short-production" if profile == 0 and h <= 10000 else "production"
                        samples, total, se, actual, below, ahead, balances = original[area, h]
                        endpoints.append(struct.pack("<QHHI", actual, below, ahead, round(se)))
                        reference_csv.append([profile, decks, base, PLANS[plan], h, samples,
                                              100000+float(Fraction(total, samples)), se, actual, below, ahead, *balances])
                        for i in range(51):
                            a, t, e, actual_point, stopped, ahead_point, values = original[area, h*i//50]
                            # Independent fixed-width oracle; kept outside firmware.
                            reference_points.extend(struct.pack("<I7iHH", h*i//50, *values,
                                                               100000+round(Fraction(t,a)), round(e), stopped, ahead_point))
    assert len(mapping) == 135 and len(endpoints) == 675 and len(records) == 120
    # Only physical record order changes. Plan/profile/deck/base adjacency gives
    # the zlib dictionary more reuse; every encoded record and public curve ID
    # keeps its exact contents, and all 675 old reports retain their identities.
    order = []
    for curve in sorted(range(135), key=lambda c: (c % 3, c // 27, c // 9 % 3, c // 3 % 3)):
        if mapping[curve] not in order:
            order.append(mapping[curve])
    mapping = [order.index(record) for record in mapping]
    records = [records[i] for i in order]
    offsets = [0]
    for record in records:
        offsets.append(offsets[-1] + len(record))
    # Header,135 record IDs,121 relative offsets,675 endpoint statistics,record payload.
    header = struct.pack("<4sHHHHI", b"BJSR", 1, 135, len(records), 7, offsets[-1])
    legacy = header + bytes(mapping) + b"".join(struct.pack("<I", x) for x in offsets) + b"".join(endpoints) + b"".join(records)
    paired, paired_bounds, paired_change_bounds, paired_provenance = paired_bank()
    raw = legacy + paired
    binary = compress_bank(raw)
    (ROOT / "src/reference_studies_data.bin").write_bytes(binary)
    (ROOT / "src/reference_studies_generated.rs").write_text(
        "// Generated by tools/simulation-reference/import_reference.py.\n" +
        f"pub const UNPACKED_BYTES: usize = {len(raw)};\n" +
        f"pub const COMPRESSED_BYTES: usize = {len(binary)};\n" +
        f"pub const LEGACY_BYTES: usize = {len(legacy)};\n" +
        f"pub const COMPARISON_BOUNDS: [(i64, i64); 2] = {paired_bounds!r};\n" +
        f"pub const COMPARISON_CHANGE_BOUNDS: [(i64, i64); 2] = {paired_change_bounds!r};\n")
    (HERE / "reference-points.bin.zlib").write_bytes(zlib.compress(reference_points, 9))
    fields = ["profile_id","decks","base_cents","plan","horizon","samples","mean_balance_cents",
              "mean_standard_error_cents","actual_rounds_sum","cannot_fund_base_count","above_start_count",
              "p10_balance_cents","p25_balance_cents","p50_balance_cents","p75_balance_cents","p90_balance_cents"]
    with (HERE / "reference-endpoints.csv").open("w") as f:
        writer=csv.writer(f, lineterminator="\n"); writer.writerow(fields); writer.writerows(reference_csv)
    provenance = {"schema": 1, "format": "BJSR1", "graphs":675, "curves":135,
        "records":120, "fields":["p10","p25","median","p75","p90","mean","below_minimum_count"],
        "starting_bankroll_cents":100000,"master_seed":20261202,"horizons":HORIZONS,
        "profiles":PROFILES,"decks":DECKS,"base_cents":BASES,"unpacked_bytes":len(raw),
        "compressed_bytes":len(binary),"compression":COMPRESSION,"record_payload_bytes":offsets[-1],
        "precision":"All five quantiles and means use nearest cent, ties to even. Endpoint SE is nearest cent. Counts and round indices are exact. Intermediate SE and ahead counts are unavailable in firmware; full values remain in the audited inputs and independent oracle.",
        "cohorts":"Profile0 horizons<=10000 use10000 sessions; all other graphs use1000. Zoom never changes a selected graph's cohort.",
        "source_metadata":archive["metadata"],
        "legacy_bytes":len(legacy), "paired":paired_provenance,
        "record_order":"plan/profile/deck/base; mapping preserves all legacy curve IDs",
        "sha256":{"audit-inputs.json.zlib":sha(snapshot_bytes),"reference_studies_data.bin":sha(binary),
                  "unpacked_bank":sha(raw),"reference-points.bin.zlib":sha((HERE/"reference-points.bin.zlib").read_bytes()),
                  "import_reference.py":sha(Path(__file__).read_bytes())}}
    (HERE / "provenance.json").write_text(json.dumps(provenance, indent=2)+"\n")
    print(json.dumps({k:provenance[k] for k in ["graphs","records","unpacked_bytes","compressed_bytes"]}))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--capture", type=Path, help="completed replay root; verifies recorded source file hashes")
    parser.add_argument("--capture-paired", type=Path, help="completed matched shared-Runner study; verifies raw output hashes")
    args=parser.parse_args()
    if args.capture:
        capture(args.capture)
    if args.capture_paired:
        capture_paired(args.capture_paired)
    build()


if __name__ == "__main__":
    main()
