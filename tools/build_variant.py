#!/usr/bin/env python3
"""Build a firmware variant by temporarily swapping the root memory.x."""

from __future__ import annotations

import argparse
import json
import pathlib
import shutil
import subprocess
import sys


UF2_FAMILY_ID = "0xADA52840"


def run(cmd: list[str], cwd: pathlib.Path) -> None:
    subprocess.run(cmd, cwd=cwd, check=True)


def find_objcopy(repo_root: pathlib.Path) -> str:
    """Return an objcopy that actually runs on this host.

    Prefer the one shipped with the Rust toolchain and fall back to GNU Arm.
    Each candidate is executed once, because a tool on PATH may be built for
    another CPU (e.g. an Intel binary on Apple Silicon without Rosetta).
    """
    candidates: list[str] = []
    try:
        libdir = subprocess.run(
            ["rustc", "--print", "target-libdir"],
            cwd=repo_root, check=True, capture_output=True, text=True,
        ).stdout.strip()
        rust_bin = pathlib.Path(libdir).parent / "bin"
        candidates += [str(rust_bin / "rust-objcopy"), str(rust_bin / "llvm-objcopy")]
    except (OSError, subprocess.CalledProcessError):
        pass
    candidates.append("arm-none-eabi-objcopy")

    for candidate in candidates:
        try:
            subprocess.run([candidate, "--version"], check=True, capture_output=True)
        except (OSError, subprocess.CalledProcessError):
            continue
        return candidate

    raise SystemExit(
        "error: no usable objcopy found. Run `rustup component add llvm-tools`, "
        "or install a GNU Arm toolchain that runs on this machine.\n"
        "tried: " + ", ".join(candidates)
    )


def remap_config(repo_root: pathlib.Path, target: str) -> str:
    """Return a cargo --config value that keeps local paths out of the binary.

    Panic messages embed source paths, which would otherwise expose the
    builder's home directory in the published UF2. rustc applies the last
    matching remap, so the repository comes after the home directory.
    """
    flags = [
        f"--remap-path-prefix={pathlib.Path.home()}=~",
        f"--remap-path-prefix={repo_root}=.",
    ]
    return f"target.{target}.rustflags={json.dumps(flags)}"


def copy(src: pathlib.Path, dst: pathlib.Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy2(src, dst)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--target", required=True)
    parser.add_argument("--profile", required=True)
    parser.add_argument("--binary", required=True)
    parser.add_argument("--memory", required=True)
    parser.add_argument("--suffix", default=None, help="optional variant suffix; omitted = write to the generic artifact names")
    parser.add_argument("--base", required=True)
    parser.add_argument("--copy-generic", action="store_true")
    args = parser.parse_args()

    repo_root = pathlib.Path(__file__).resolve().parent.parent
    selected_memory = repo_root / args.memory
    root_memory = repo_root / "memory.x"
    artifact_dir = repo_root / "target" / args.target / args.profile
    binary_path = artifact_dir / args.binary

    stem = f"{args.binary}-{args.suffix}" if args.suffix else args.binary
    variant_elf = artifact_dir / f"{stem}.elf"
    variant_hex = artifact_dir / f"{stem}.hex"
    variant_bin = artifact_dir / f"{stem}.bin"
    variant_uf2 = artifact_dir / f"{stem}.uf2"

    objcopy = find_objcopy(repo_root)
    print(f"objcopy: {objcopy}", flush=True)

    original_memory = root_memory.read_bytes()
    selected_bytes = selected_memory.read_bytes()

    try:
        if root_memory.resolve() != selected_memory.resolve():
            root_memory.write_bytes(selected_bytes)

        run(
            ["cargo", "--config", remap_config(repo_root, args.target),
             "build", "--release", "--target", args.target],
            cwd=repo_root,
        )

        copy(binary_path, variant_elf)
        run(
            [objcopy, "-O", "ihex", str(binary_path), str(variant_hex)],
            cwd=repo_root,
        )
        run(
            [objcopy, "-O", "binary", str(binary_path), str(variant_bin)],
            cwd=repo_root,
        )
        run(
            [
                sys.executable,
                "tools/bin_to_uf2.py",
                str(variant_bin),
                "--base",
                args.base,
                "--family",
                UF2_FAMILY_ID,
                "--output",
                str(variant_uf2),
            ],
            cwd=repo_root,
        )

        if args.copy_generic and args.suffix:
            copy(variant_elf, artifact_dir / f"{args.binary}.elf")
            copy(variant_hex, artifact_dir / f"{args.binary}.hex")
            copy(variant_bin, artifact_dir / f"{args.binary}.bin")
            copy(variant_uf2, artifact_dir / f"{args.binary}.uf2")
    finally:
        root_memory.write_bytes(original_memory)

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
