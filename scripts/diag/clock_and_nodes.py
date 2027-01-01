#!/usr/bin/env python3
"""Check clock-sensitive TT reuse and UCI node limits in a temporary Rustduck build."""
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[2]
PROBE = r"""
#[test]
fn review_clock() {
    thread::Builder::new().stack_size(16 * 1024 * 1024).spawn(|| {
        let mut engine = EngineState::new();
        engine.set_hash(1);
        let mut board = Board::new();
        board.set_fen("k7/8/8/8/8/8/7Q/7K b - - 0 80");
        board.attach_nnue(engine.active_net());
        let mut failures = 0;
        for depth in [2, 4, 6] {
            engine.clear_for_new_game();
            for (clock, clear) in [(0, false), (99, false), (99, true)] {
                if clear { engine.tt.clear(); }
                board.halfmove_clock = clock;
                let key = board_hash(&board, &engine.zobrist);
                let mut s = Search::new(None);
                let score = negamax(&mut board, depth, -100, -99, 1, &mut s,
                    &mut engine, &mut vec![key], key, None, true, None, false);
                println!("depth {depth} clock {clock} clear {clear} score {score} nodes {}", s.nodes);
                if clock == 99 && score < -99 { failures += 1; }
            }
        }
        assert_eq!(failures, 0, "the only legal moves reach a draw");
    }).unwrap().join().unwrap();
}
"""


def main():
    with tempfile.TemporaryDirectory(prefix="rustduck-review-") as tmp:
        work = Path(tmp)
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copyfile(ROOT / name, work / name)
        shutil.copytree(ROOT / "src", work / "src")
        (work / "net").symlink_to(ROOT / "net", target_is_directory=True)
        with (work / "src/search.rs").open("a") as f:
            f.write(PROBE)
        cargo = ["--offline", "--locked", "--target-dir", str(work / "target")]
        subprocess.run(["cargo", "build", *cargo], cwd=work, check=True)
        failures = 0
        for threads in (1, 4):
            cmd = (f"setoption name Hash value 1\nsetoption name Threads value {threads}\n"
                   "position startpos\ngo nodes 1000\nquit\n")
            out = subprocess.run([work / "target/debug/rustduck"], input=cmd, text=True,
                                 capture_output=True, check=True, timeout=30, cwd=work)
            nodes = int(re.findall(r"\bnodes (\d+)", out.stdout)[-1])
            print(f"{threads} threads, requested 1000, reported {nodes}", flush=True)
            failures += nodes > 1000
        result = subprocess.run(["cargo", "test", *cargo, "review_clock", "--", "--nocapture"], cwd=work)
        return int(bool(failures or result.returncode))


if __name__ == "__main__":
    raise SystemExit(main())
