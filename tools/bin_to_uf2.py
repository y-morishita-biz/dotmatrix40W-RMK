#!/opt/homebrew/bin/python3
"""Convert a raw application binary into UF2 blocks.

This project builds an nRF52840 application linked at 0x00001000.
`objcopy -O binary` emits a flat image starting at that
flash address, so the converter needs the base address passed explicitly.
"""

from __future__ import annotations

import argparse
import math
import pathlib
import struct


UF2_MAGIC_START0 = 0x0A324655
UF2_MAGIC_START1 = 0x9E5D5157
UF2_MAGIC_END = 0x0AB16F30
UF2_FLAG_FAMILY_ID_PRESENT = 0x00002000
PAYLOAD_SIZE = 256
BLOCK_SIZE = 512


def parse_int(value: str) -> int:
    return int(value, 0)


def build_block(
    chunk: bytes,
    block_no: int,
    total_blocks: int,
    target_addr: int,
    family_id: int,
) -> bytes:
    payload = chunk.ljust(PAYLOAD_SIZE, b"\xff")
    header = struct.pack(
        "<IIIIIIII",
        UF2_MAGIC_START0,
        UF2_MAGIC_START1,
        UF2_FLAG_FAMILY_ID_PRESENT,
        target_addr,
        PAYLOAD_SIZE,
        block_no,
        total_blocks,
        family_id,
    )
    padding = bytes(BLOCK_SIZE - len(header) - PAYLOAD_SIZE - 4)
    return header + payload + padding + struct.pack("<I", UF2_MAGIC_END)


def convert_bin_to_uf2(input_path: pathlib.Path, output_path: pathlib.Path, base: int, family: int) -> None:
    binary = input_path.read_bytes()
    if binary and len(binary) % PAYLOAD_SIZE != 0:
        binary += b"\xff" * (PAYLOAD_SIZE - len(binary) % PAYLOAD_SIZE)
    total_blocks = max(1, math.ceil(len(binary) / PAYLOAD_SIZE))

    with output_path.open("wb") as output:
        if not binary:
            output.write(build_block(b"", 0, 1, base, family))
            return

        for block_no, offset in enumerate(range(0, len(binary), PAYLOAD_SIZE)):
            chunk = binary[offset : offset + PAYLOAD_SIZE]
            output.write(build_block(chunk, block_no, total_blocks, base + offset, family))


def main() -> None:
    parser = argparse.ArgumentParser(description="Convert a flat binary image to UF2.")
    parser.add_argument("input", type=pathlib.Path, help="Input .bin path")
    parser.add_argument("-o", "--output", type=pathlib.Path, required=True, help="Output .uf2 path")
    parser.add_argument("--base", type=parse_int, required=True, help="Flash base address for the binary image")
    parser.add_argument("--family", type=parse_int, required=True, help="UF2 family ID")
    args = parser.parse_args()

    convert_bin_to_uf2(args.input, args.output, args.base, args.family)


if __name__ == "__main__":
    main()
