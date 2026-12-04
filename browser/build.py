#!/usr/bin/env python3
"""Build the pinned standalone Rust browser with locked Cargo dependencies."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess

HERE = Path(__file__).resolve().parent
PROJECT = HERE.parent
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--print-paths', action='store_true', help='print resolved build paths without writing or building')
parser.add_argument('--fetch', action='store_true', help='fetch only Cargo.lock dependencies before the offline build')
args = parser.parse_args()
env = os.environ.copy()
build_dir = Path(env.get('STARDUST_BUILD_DIR', PROJECT / '.build')).expanduser().resolve()
for key, default in [('CARGO_HOME', build_dir / 'cargo'), ('CARGO_TARGET_DIR', build_dir / 'browser-target')]:
    env[key] = str(Path(env.get(key, default)).expanduser().resolve())
toolchain = env.get('STARDUST_TOOLCHAIN', '1.93.0')
compiler = subprocess.check_output(['rustup', 'run', toolchain, 'rustc', '--version'], text=True).strip()
if compiler.split()[1] != '1.93.0':
    raise SystemExit('Browser builds require pinned Rust 1.93.0; unset STARDUST_TOOLCHAIN or set it to 1.93.0.')
manifest = HERE / 'bridge/Cargo.toml'
if args.print_paths:
    print(json.dumps({'project': str(PROJECT), 'build_dir': str(build_dir), 'cargo_home': env['CARGO_HOME'], 'target_dir': env['CARGO_TARGET_DIR'], 'toolchain': toolchain, 'compiler': compiler, 'lockfile': str(HERE / 'bridge/Cargo.lock'), 'output': str(HERE / 'stardust-rust.wasm')}, indent=2))
    raise SystemExit(0)
# Fixed memory/stack limits are ABI requirements, rather than caller tuning.
env['RUSTFLAGS'] = '-C link-arg=-zstack-size=2097152 -C link-arg=--initial-memory=16777216 -C link-arg=--max-memory=16777216'
if args.fetch:
    subprocess.run(['cargo', '+' + toolchain, 'fetch', '--manifest-path', str(manifest),
        '--target', 'wasm32v1-none', '--locked'], cwd=PROJECT, env=env, check=True)
subprocess.run(['cargo', '+' + toolchain, 'build', '--manifest-path', str(manifest),
    '--target', 'wasm32v1-none', '--release', '--locked', '--offline'],
    cwd=PROJECT, env=env, check=True)
artifact = Path(env['CARGO_TARGET_DIR']) / 'wasm32v1-none/release/stardust_browser.wasm'
shutil.copyfile(artifact, HERE / 'stardust-rust.wasm')
print(f'Built {HERE / "stardust-rust.wasm"} ({artifact.stat().st_size:,} bytes)')
