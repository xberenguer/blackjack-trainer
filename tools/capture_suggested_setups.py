#!/usr/bin/env python3
"""Capture the real .22 App/Host flow and verify the published native images.

Run from any directory. Output stays outside docs/media/reference; the command
does not replace published images or rewrite their manifest.
"""

import argparse
import hashlib
import json
from pathlib import Path
import struct
import subprocess
import zlib


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "docs/media/reference/suggested-setups-manifest.json"


def sha256(data):
    return hashlib.sha256(data).hexdigest()


def verify_sources(manifest):
    sources = dict(manifest["source_files_sha256"])
    for key in ("capture_driver", "png_encoder"):
        record = manifest.get(key, {})
        if not Path(record.get("path", "/")).is_absolute():
            sources[record["path"]] = record["sha256"]
    for name, expected in sources.items():
        if sha256((ROOT / name).read_bytes()) != expected:
            raise RuntimeError(f"Capture source has changed: {name}")


def encode_png(width, height, pixels):
    def chunk(kind, data):
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    scanlines = b"".join(
        b"\0" + pixels[y * width * 3 : (y + 1) * width * 3]
        for y in range(height)
    )
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0))
        + chunk(b"IDAT", zlib.compress(scanlines, 9))
        + chunk(b"IEND", b"")
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--output", type=Path, default=ROOT / "target/suggested-setups-captures"
    )
    args = parser.parse_args()
    output = args.output.resolve()
    if output == MANIFEST.parent or MANIFEST.parent in output.parents:
        parser.error("Choose an output directory outside published reference media")
    output.mkdir(parents=True, exist_ok=True)
    manifest = json.loads(MANIFEST.read_text())
    verify_sources(manifest)
    subprocess.run(
        [
            "cargo", "run", "--locked", "--offline", "--example",
            "suggested_setups_screens", "--", str(output),
        ],
        cwd=ROOT,
        check=True,
    )
    verify_sources(manifest)
    for image in manifest["images"]:
        frame = output / image["capture_frame"]
        magic, dimensions, maximum, pixels = (
            frame.with_suffix(".ppm").read_bytes().split(b"\n", 3)
        )
        width, height = map(int, dimensions.split())
        assert (magic, maximum) == (b"P6", b"255")
        assert (width, height) == (image["width"], image["height"])
        assert len(pixels) == width * height * 3
        assert sha256(pixels) == image["rgb888_pixels_sha256"], frame.name
        assert (
            sha256(frame.with_suffix(".rgb565").read_bytes())
            == image["rgb565le_pixels_sha256"]
        ), frame.name
        encoded = encode_png(width, height, pixels)
        assert sha256(encoded) == image["png_sha256"], frame.name
        published = ROOT / image["path"]
        assert sha256(published.read_bytes()) == image["png_sha256"], published.name
        (output / published.name).write_bytes(encoded)
    print(
        f"PASS {len(manifest['images'])} native images match "
        f"published PNG and pixel hashes: {output}"
    )


if __name__ == "__main__":
    main()
