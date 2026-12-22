#!/usr/bin/env python3
"""Write a net file in the compact 8-bit form the engine also reads (src/nnue.rs,
`unpack_i8`), or back to plain i16.

Compact form: b"RDN8", one byte shift, the output shifts (u16, 2 bits per output
bucket; `nnue-trainer outfit` writes them, this script writes 0 and refuses to
unpack others: the plain form cannot hold them), one zero byte, the feature weights as
i8 (weight = byte << shift), then the rest of the plain file unchanged. Exact
only when every feature weight fits: shift 0 for nets trained with --ft-clip,
shift 2 for i8x4 nets (QAT, all weights multiples of 4). Refuses otherwise.

  python3 scripts/net_pack.py net.bin packed.bin --hidden 1536 --kb 16
  python3 scripts/net_pack.py packed.bin plain.bin --unpack
"""
import argparse
import array
import sys

MAGIC = b"RDN8"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("src")
    ap.add_argument("dst")
    ap.add_argument("--hidden", type=int, default=1536)
    ap.add_argument("--kb", type=int, help="king buckets x expert bands (e.g. 16, or 64 for kb16m-e4/s4)")
    ap.add_argument("--unpack", action="store_true")
    a = ap.parse_args()
    data = open(a.src, "rb").read()
    if a.unpack:
        if data[:4] != MAGIC:
            sys.exit("not a compact 8-bit net")
        if any(data[5:8]):
            sys.exit("this net has output shifts: no exact plain form")
        shift = data[4]
        # The feature block length follows from the file size only with the
        # rest's size, so take it from --kb.
        if a.kb is None:
            sys.exit("--kb is needed to unpack")
        n = a.kb * 768 * a.hidden
        ft = array.array("b", data[8 : 8 + n])
        out = array.array("h", (v << shift for v in ft))
        if sys.byteorder != "little":
            out.byteswap()
        with open(a.dst, "wb") as f:
            f.write(out.tobytes())
            f.write(data[8 + n :])
        print(f"unpacked {len(data)} -> {2 * n + len(data) - 8 - n} bytes")
        return
    if a.kb is None:
        sys.exit("--kb is needed")
    n = a.kb * 768 * a.hidden
    ft = array.array("h")
    ft.frombytes(data[: 2 * n])
    if sys.byteorder != "little":
        ft.byteswap()
    for shift in (0, 2):
        step = 1 << shift
        if all(w % step == 0 and -128 <= (w >> shift) <= 127 for w in ft):
            break
    else:
        sys.exit("feature weights do not fit i8 (shift 0) or i8x4 (shift 2): not packed")
    body = array.array("b", (w >> shift for w in ft))
    with open(a.dst, "wb") as f:
        f.write(MAGIC + bytes([shift, 0, 0, 0]))
        f.write(body.tobytes())
        f.write(data[2 * n :])
    print(f"packed {len(data)} -> {8 + n + len(data) - 2 * n} bytes (shift {shift})")


if __name__ == "__main__":
    main()
