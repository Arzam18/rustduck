#!/usr/bin/env python3
import argparse
from collections import deque
import subprocess
import sys
import threading
import time

POSITIONS = [
    "startpos",
    "fen r1bq1rk1/pppn1ppp/3bpn2/3p4/2PP4/2N1PN2/PPQ2PPP/R1B1KB1R w KQ - 2 8",
    "fen r3k2r/p1ppqpb1/bn2pnp1/2pP4/1p2P3/2N2N2/PPQBBPPP/R3K2R w KQkq - 0 1",
    "fen 8/2p5/3p4/KP5r/1R3pk1/4P1p1/5P2/8 w - - 0 1",
]

def send(p, s):
    p.stdin.write(s + "\n")
    p.stdin.flush()


class EngineOutput:
    def __init__(self, stream):
        self.lines = deque()
        self.closed = False
        self.ready = threading.Condition()
        self.reader = threading.Thread(target=self.read, args=(stream,), daemon=True)
        self.reader.start()

    def read(self, stream):
        try:
            with stream:
                for line in stream:
                    with self.ready:
                        self.lines.append(line.strip())
                        self.ready.notify()
        finally:
            with self.ready:
                self.closed = True
                self.ready.notify()

    def until(self, prefix, timeout):
        deadline = time.monotonic() + timeout
        while True:
            with self.ready:
                remaining = deadline - time.monotonic()
                if remaining <= 0 or not self.ready.wait_for(
                    lambda: self.lines or self.closed, timeout=remaining
                ):
                    raise RuntimeError(f"timeout waiting for {prefix}")
                if not self.lines:
                    raise RuntimeError(f"engine closed stdout before {prefix}")
                line = self.lines.popleft()
            if line.startswith(prefix):
                return
            yield line


def bench(engine_cmd, depth, options, timeout=120.0):
    p = subprocess.Popen(
        engine_cmd,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
        bufsize=1,
    )
    output = EngineOutput(p.stdout)
    try:
        send(p, "uci")
        for _ in output.until("uciok", 30):
            pass
        send(p, "setoption name OwnBook value false")
        for option in options:
            if "=" not in option:
                raise RuntimeError(f"option must be NAME=VALUE, got: {option}")
            name, value = option.split("=", 1)
            send(p, f"setoption name {name} value {value}")
        send(p, "isready")
        for _ in output.until("readyok", 30):
            pass

        total_nodes = 0
        total_ms = 0

        for i, pos in enumerate(POSITIONS, 1):
            if pos == "startpos":
                send(p, "position startpos")
            else:
                send(p, f"position {pos}")

            send(p, f"go depth {depth}")
            nodes = None
            tms = None
            for line in output.until("bestmove ", timeout):
                if line.startswith("info "):
                    parts = line.split()
                    for j, tok in enumerate(parts):
                        if tok == "nodes" and j + 1 < len(parts):
                            try:
                                nodes = int(parts[j + 1])
                            except ValueError:
                                pass
                        if tok == "time" and j + 1 < len(parts):
                            try:
                                tms = int(parts[j + 1])
                            except ValueError:
                                pass
            if nodes is None or tms is None:
                raise RuntimeError(f"position {i} produced no node or time count")

            total_nodes += nodes
            total_ms += tms
            nps = int(nodes * 1000 / max(1, tms))
            print(f"pos {i}/{len(POSITIONS)}: nodes={nodes} time_ms={tms} nps={nps}")

        send(p, "quit")
        if p.wait(timeout=5) != 0:
            raise RuntimeError(f"engine exited with status {p.returncode}")
        total_nps = int(total_nodes * 1000 / max(1, total_ms))
        print(f"\nTOTAL: nodes={total_nodes} time_ms={total_ms} nps={total_nps}")
    finally:
        if p.poll() is None:
            p.terminate()
            try:
                p.wait(timeout=1)
            except subprocess.TimeoutExpired:
                p.kill()
                p.wait()
        output.reader.join(timeout=1)
        p.stdin.close()


def main():
    ap = argparse.ArgumentParser(description="No-deps UCI bench runner")
    ap.add_argument("--engine", default="./target/release/rustduck")
    ap.add_argument("--depth", type=int, default=7)
    ap.add_argument("--timeout", type=float, default=120.0, help="Maximum seconds per position")
    ap.add_argument(
        "--engine-option",
        action="append",
        default=[],
        help="UCI option in NAME=VALUE form, repeatable",
    )
    args = ap.parse_args()
    if args.timeout <= 0:
        ap.error("--timeout must be positive")
    bench([args.engine], args.depth, args.engine_option, timeout=args.timeout)


if __name__ == "__main__":
    sys.exit(main())
