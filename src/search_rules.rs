//! Tests of the search's rules: one small test per rule, named after what the
//! rule promises.
//!
//! **Changing a rule on purpose?** Then its test is meant to fail. Find it by
//! its name or its area heading, and change or delete it in the same commit;
//! no test here is a reason to keep a rule. The tests hold no tuned numbers,
//! node counts or bench-like snapshots, so a re-tune alone must not break one:
//! where a position has to sit on one side of a margin they read the parameter.
//!
//! How they look inside: in test builds only, `negamax` and `quiescence` report
//! each node to this module when a test asks for it (`record`). Most tests
//! search a few positions and check every node of the recorded trees. "The
//! trees hold no case" means the rule no longer fires there: search deeper, add
//! a position, or delete the test with the rule.
//!
//! `python3 scripts/diag/search_faults.py` plants errors in the search one at a
//! time and says which of them these tests catch.
//!
//! Left out on purpose, because the audits of 23 Dec 2026 call the rules
//! doubtful and nobody should be held to them: the bound left by moves pruned
//! unseen (other than futility), what razoring returns, repetition across a
//! null move, tablebase wins with the fifty-move clock running, ProbCut's veto
//! by the table, the correction update at fail-lows with a capture, the scale
//! of LMR's child-eval term, and the truncated LMR table. The exchange
//! evaluation's exact values have their own tests; here only its sign is used.

use super::*;
use std::cell::{Cell, RefCell};
use std::sync::OnceLock;

// ---- The recorder ----------------------------------------------------------

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
enum Kind {
    Root,
    Main,
    Quiescence,
}

/// What a test needs of a position, without the net's state.
#[derive(Clone, PartialEq)]
struct Position {
    squares: [Option<Piece>; 64],
    side: Color,
    castling: u8,
    en_passant: Option<u8>,
    clock: u32,
    kings: [Option<u8>; 2],
}

impl Position {
    fn of(b: &Board) -> Self {
        Self {
            squares: b.squares,
            side: b.side_to_move,
            castling: b.castling,
            en_passant: b.en_passant,
            clock: b.halfmove_clock,
            kings: [b.white_king_sq, b.black_king_sq],
        }
    }

    fn board(&self) -> Board {
        let mut b = Board::new();
        b.squares = self.squares;
        b.side_to_move = self.side;
        b.castling = self.castling;
        b.en_passant = self.en_passant;
        b.halfmove_clock = self.clock;
        [b.white_king_sq, b.black_king_sq] = self.kings;
        b.bb = b.recompute_bb();
        b
    }

    fn legal(&self) -> Vec<Move> {
        let mut moves = Vec::new();
        self.board().generate_legal_moves(false, &mut moves);
        moves
    }
}

struct Node {
    kind: Kind,
    parent: Option<usize>,
    children: Vec<usize>,
    position: Position,
    in_check: bool,
    // The call.
    ply: usize,
    depth: i32,
    alpha: i32,
    beta: i32,
    key: u64,
    prev: Option<Move>,
    allow_null: bool,
    cut_node: bool,
    /// Quiescence entered from negamax at the same position.
    handoff: bool,
    // Search state on entry.
    excluded: Option<Move>,
    singular_on_path: i32,
    killers: [Option<Move>; 2],
    counter: Option<Move>,
    entry: Option<crate::tt::TTEntry>,
    /// The net's value, and the static eval the node should derive from it
    /// (both 0 in check).
    raw_eval: i32,
    static_eval: i32,
    // The result.
    score: i32,
    /// The search had been told to stop by the time the node returned.
    stopped: bool,
    left: Option<crate::tt::TTEntry>,
    killers_after: [Option<Move>; 2],
    /// Board, path, null-move mark and excluded moves are as they were found.
    restored: bool,
}

impl Node {
    /// The window searched: negamax first drops the mates that are out of reach.
    fn window(&self) -> (i32, i32) {
        if self.kind != Kind::Main {
            return (self.alpha, self.beta);
        }
        (self.alpha.max(mated(self.ply)), self.beta.min(-mated(self.ply + 1)))
    }

    fn fails_high(&self) -> bool {
        self.score >= self.window().1
    }
}

struct Before {
    board: Board,
    path: usize,
    null_idx: usize,
    excluded: [Option<Move>; MAX_PLY],
}

thread_local! {
    static RECORDING: Cell<bool> = const { Cell::new(false) };
    static INNER: Cell<bool> = const { Cell::new(false) };
    static NODES: RefCell<(Vec<Node>, Vec<usize>)> = const { RefCell::new((Vec::new(), Vec::new())) };
}

/// Whether the caller must hand its call over to `negamax` / `quiescence`
/// below, which record it and call back (that second call gets `false`).
pub(super) fn recording() -> bool {
    RECORDING.get() && !INNER.replace(false)
}

fn record(run: impl FnOnce()) -> Vec<Node> {
    NODES.with_borrow_mut(|n| *n = (Vec::new(), Vec::new()));
    RECORDING.set(true);
    run();
    RECORDING.set(false);
    NODES.with_borrow_mut(|n| std::mem::take(&mut n.0))
}

fn bare(board: &mut Board) -> Board {
    let net = board.nnue.take();
    let copy = board.clone();
    board.nnue = net;
    copy
}

fn enter(mut node: Node) -> usize {
    NODES.with_borrow_mut(|(nodes, open)| {
        let id = nodes.len();
        node.parent = open.last().copied();
        if let Some(p) = node.parent {
            nodes[p].children.push(id);
        }
        open.push(id);
        nodes.push(node);
        id
    })
}

#[allow(clippy::too_many_arguments)]
fn call(
    kind: Kind, board: &mut Board, depth: i32, (alpha, beta): (i32, i32), ply: usize, search: &Search,
    engine: &mut EngineState, path: &[u64], key: u64, prev: Option<Move>,
) -> (Node, Before) {
    let entry = engine.tt.probe(key);
    let in_check = board.is_in_check(board.side_to_move);
    let (raw_eval, static_eval) = if in_check {
        (0, 0)
    } else {
        let raw = engine.eval_cache.eval(board, key);
        let corrected = engine.corr.apply(&CorrIdx::new(board, prev), scale_static_eval(board, raw, &engine.search_params));
        (raw, tt_refine_eval(entry, corrected, ply))
    };
    let killers = search.killers.get(ply).copied().unwrap_or_default();
    let node = Node {
        kind, parent: None, children: Vec::new(), position: Position::of(board), in_check,
        ply, depth, alpha, beta, key, prev, allow_null: false, cut_node: false, handoff: false,
        excluded: search.excluded.get(ply).copied().flatten(),
        singular_on_path: search.se_ext.get(ply).copied().unwrap_or(0).into(),
        killers, counter: counter_move_for(engine, board.side_to_move, prev), entry, raw_eval, static_eval,
        score: 0, stopped: false, left: None, killers_after: killers, restored: false,
    };
    let before = Before { board: bare(board), path: path.len(), null_idx: search.null_idx, excluded: search.excluded };
    (node, before)
}

fn leave(id: usize, before: Before, board: &mut Board, search: &Search, engine: &EngineState, path: &[u64], score: i32) {
    let now = bare(board);
    NODES.with_borrow_mut(|(nodes, open)| {
        assert_eq!(open.pop(), Some(id));
        let n = &mut nodes[id];
        n.score = score;
        n.stopped = search.stop;
        n.left = engine.tt.probe(n.key);
        n.killers_after = search.killers.get(n.ply).copied().unwrap_or_default();
        n.restored = now == before.board
            && now.recompute_bb() == before.board.bb
            && path.len() == before.path
            && path.last() == Some(&n.key)
            && board_hash(&now, &engine.zobrist) == n.key
            && search.null_idx == before.null_idx
            && search.excluded == before.excluded;
    });
}

#[allow(clippy::too_many_arguments)]
pub(super) fn negamax(
    board: &mut Board, depth: i32, alpha: i32, beta: i32, ply: usize, search: &mut Search, engine: &mut EngineState,
    path: &mut Vec<u64>, key: u64, prev: Option<Move>, allow_null: bool, known_in_check: Option<bool>, cut_node: bool,
) -> i32 {
    let (node, before) = call(Kind::Main, board, depth, (alpha, beta), ply, search, engine, path, key, prev);
    assert!(known_in_check.is_none_or(|c| c == node.in_check), "a caller passed the wrong in-check flag");
    let id = enter(Node { allow_null, cut_node, ..node });
    INNER.set(true);
    let score = super::negamax(
        board, depth, alpha, beta, ply, search, engine, path, key, prev, allow_null, known_in_check, cut_node,
    );
    leave(id, before, board, search, engine, path, score);
    score
}

#[allow(clippy::too_many_arguments)]
pub(super) fn quiescence(
    board: &mut Board, alpha: i32, beta: i32, search: &mut Search, engine: &mut EngineState, path: &mut Vec<u64>,
    key: u64, ply: usize, handoff: Option<AfterNegamax>, prev: Option<Move>,
) -> i32 {
    let (node, before) = call(Kind::Quiescence, board, 0, (alpha, beta), ply, search, engine, path, key, prev);
    let id = enter(Node { handoff: handoff.is_some(), ..node });
    INNER.set(true);
    let score = super::quiescence(board, alpha, beta, search, engine, path, key, ply, handoff, prev);
    leave(id, before, board, search, engine, path, score);
    score
}

// ---- Tools -----------------------------------------------------------------

fn big_stack<T: Send>(run: impl FnOnce() -> T + Send) -> T {
    thread::scope(|s| {
        let quiet = || {
            QUIET_SEARCH.set(true);
            run()
        };
        thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, quiet).unwrap().join().unwrap()
    })
}

/// A position with an engine of its own, to call the search at any ply.
struct Rig {
    board: Board,
    engine: Box<EngineState>,
    search: Search,
    path: Vec<u64>,
    prev: Option<Move>,
}

impl Rig {
    fn new(fen: &str) -> Self {
        let mut engine = Box::new(EngineState::new());
        engine.set_hash(1);
        let mut rig = Self { board: Board::new(), engine, search: Search::new(None), path: Vec::new(), prev: None };
        rig.set(fen);
        rig
    }

    /// Another position, everything learnt forgotten.
    fn set(&mut self, fen: &str) {
        self.engine.clear_for_new_game();
        self.search = Search::new(None);
        self.board.set_fen(fen);
        self.board.attach_nnue(self.engine.active_net());
        self.path = vec![board_hash(&self.board, &self.engine.zobrist)];
        self.prev = None;
    }

    fn play(&mut self, moves: &[&str]) {
        for m in moves {
            let mv = parse_uci_move(&mut self.board, m).unwrap_or_else(|| panic!("{m} is illegal"));
            self.make(mv);
        }
    }

    fn make(&mut self, mv: Move) {
        self.board.make_move(mv);
        self.path.push(board_hash(&self.board, &self.engine.zobrist));
        self.prev = Some(mv);
    }

    fn key(&self) -> u64 {
        *self.path.last().unwrap()
    }

    fn legal(&mut self) -> Vec<Move> {
        let mut moves = Vec::new();
        self.board.generate_legal_moves(false, &mut moves);
        moves
    }

    fn negamax_as(&mut self, depth: i32, alpha: i32, beta: i32, ply: usize, cut_node: bool) -> i32 {
        let key = self.key();
        super::negamax(
            &mut self.board, depth, alpha, beta, ply, &mut self.search, &mut self.engine, &mut self.path, key,
            self.prev, true, None, cut_node,
        )
    }

    fn negamax(&mut self, depth: i32, alpha: i32, beta: i32, ply: usize) -> i32 {
        self.negamax_as(depth, alpha, beta, ply, false)
    }

    fn quiescence(&mut self, alpha: i32, beta: i32, ply: usize) -> i32 {
        let key = self.key();
        super::quiescence(
            &mut self.board, alpha, beta, &mut self.search, &mut self.engine, &mut self.path, key, ply, None, self.prev,
        )
    }

    /// Put an entry for the position into the table, its score as seen at `ply`.
    fn store(&mut self, depth: i32, score: i32, ply: usize, bound: Bound, best: Option<Move>, pv: bool) {
        let key = self.key();
        self.engine.tt.clear();
        self.engine.tt.store(key, depth, score_to_tt(score, ply), None, bound, best, pv);
    }

    fn static_eval(&mut self) -> i32 {
        let key = self.key();
        let raw = self.engine.eval_cache.eval(&self.board, key);
        scale_static_eval(&self.board, raw, &self.engine.search_params)
    }

    /// One root search, recorded as a node of its own above its moves.
    fn root(&mut self, depth: i32, alpha: i32, beta: i32, moves: &mut Vec<Move>) -> (i32, Option<Move>, bool) {
        let key = self.key();
        let Rig { board, engine, search, path, .. } = self;
        let id = RECORDING.get().then(|| {
            let (node, before) = call(Kind::Root, board, depth, (alpha, beta), 0, search, engine, path, key, None);
            (enter(node), before)
        });
        let result = search_root(board, depth, alpha, beta, key, search, engine, moves, path);
        if let Some((id, before)) = id {
            leave(id, before, board, search, engine, path, result.0);
        }
        result
    }

    /// Iterative deepening, with a window round the last score that is opened
    /// when the score falls outside it.
    fn deepen(&mut self, depth: i32) {
        let mut moves = self.legal();
        let mut last = 0;
        for d in 1..=depth {
            let (mut score, _, mut finished) = self.root(d, last - 20, last + 20, &mut moves);
            if finished && (score - last).abs() >= 20 {
                (score, _, finished) = self.root(d, -INF, INF, &mut moves);
            }
            if !finished {
                return;
            }
            last = score;
        }
    }
}

const MATE_NEAR: i32 = MATE_SCORE - 1000;

fn mated(ply: usize) -> i32 {
    -MATE_SCORE + ply as i32
}

struct Tree {
    name: String,
    nodes: Vec<Node>,
}

/// A move tried at a node, with its searches in order (reduced, full, ...).
struct Tried {
    mv: Move,
    searches: Vec<usize>,
}

/// A node's children by the reason they were searched.
#[derive(Default)]
struct Parts {
    null: Option<usize>,
    /// ProbCut: the quiescence search and, if that beat the bound, the deeper one.
    probcut: Vec<(usize, Option<usize>)>,
    /// Same position, table move left out (singular test).
    verification: Option<usize>,
    /// Same position handed to quiescence.
    handoff: Option<usize>,
    tried: Vec<Tried>,
}

impl Tree {
    fn parts(&self, id: usize) -> Parts {
        let n = &self.nodes[id];
        let mut p = Parts::default();
        let mut probing = false;
        for &c in &n.children {
            let child = &self.nodes[c];
            if child.ply == n.ply && n.kind != Kind::Root {
                match child.kind {
                    Kind::Quiescence => p.handoff = Some(c),
                    _ => p.verification = Some(c),
                }
                continue;
            }
            let Some(mv) = child.prev else {
                p.null = Some(c);
                continue;
            };
            if n.kind == Kind::Main && child.kind == Kind::Quiescence {
                p.probcut.push((c, None));
                probing = child.score <= child.alpha;
            } else if probing {
                p.probcut.last_mut().unwrap().1 = Some(c);
                probing = false;
            } else {
                match p.tried.last_mut() {
                    Some(t) if t.mv == mv => t.searches.push(c),
                    _ => p.tried.push(Tried { mv, searches: vec![c] }),
                }
            }
        }
        p
    }

    /// The depth the node's moves were searched with (its own, after the check
    /// extension and the reduction without a table move).
    fn move_depth(&self, id: usize, p: &Parts) -> i32 {
        let n = &self.nodes[id];
        let first = &p.tried[0];
        if n.kind == Kind::Main && n.entry.and_then(|e| e.best) == Some(first.mv) {
            return n.depth + n.in_check as i32;
        }
        self.nodes[first.searches[0]].depth + 1
    }

    fn at(&self, id: usize) -> String {
        let mut line = Vec::new();
        let mut i = Some(id);
        while let Some(x) = i {
            let n = &self.nodes[x];
            line.push(format!("{}{}", n.prev.map_or("--".into(), move_to_uci), if n.excluded.is_some() { "*" } else { "" }));
            i = n.parent;
        }
        line.reverse();
        let n = &self.nodes[id];
        format!("{:?} depth {} window ({}, {}) score {} in {} after {}", n.kind, n.depth, n.alpha, n.beta, n.score, self.name, line.join(" "))
    }
}

/// Middlegames, endgames, checks, promotions, near mates and near draws.
const POSITIONS: [(&str, i32); 12] = [
    ("r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1", 8),
    ("r1bq1rk1/pppn1ppp/3bpn2/3p4/2PP4/2N1PN2/PPQ2PPP/R1B1KB1R w KQ - 2 8", 9),
    ("8/2p5/3p4/KP5r/1R3pk1/4P1p1/5P2/8 w - - 0 1", 11),
    ("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1", 8),
    ("rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8", 8),
    ("4rrk1/pp1n3p/3q2pQ/2p1pb2/2PP4/2P3N1/P2B2PP/4RRK1 b - - 7 19", 8),
    ("r3r1k1/2p2ppp/p1p1bn2/8/1q2P3/2NPQN2/PPP3PP/R4RK1 b - - 2 15", 9),
    ("6k1/6p1/6Pp/ppp5/3pn2P/1P3K2/1PP2P2/8 b - - 0 1", 11),
    ("8/P6k/8/8/8/6q1/1p4PP/R6K w - - 0 1", 9),
    ("6k1/5ppp/8/8/8/1q6/r4PPP/3R2K1 w - - 90 80", 9),
    ("3r2k1/5ppp/8/8/7q/6P1/5P1P/3Q2K1 b - - 0 1", 8),
    ("8/8/4k3/8/2R5/8/3K1r2/8 b - - 94 90", 9),
];

fn grow(setup: impl Fn(&mut Rig)) -> Vec<Tree> {
    let mut rig = Rig::new(POSITIONS[0].0);
    POSITIONS
        .iter()
        .map(|&(fen, depth)| {
            rig.set(fen);
            setup(&mut rig);
            Tree { name: fen.to_string(), nodes: record(|| rig.deepen(depth)) }
        })
        .collect()
}

/// The recorded trees most tests read (searched once).
fn trees() -> &'static [Tree] {
    static TREES: OnceLock<Vec<Tree>> = OnceLock::new();
    TREES.get_or_init(|| big_stack(|| grow(|_| {})))
}

/// The same without the move-count prune, which skips any quiet at all.
fn trees_without_move_count_prune() -> &'static [Tree] {
    static TREES: OnceLock<Vec<Tree>> = OnceLock::new();
    TREES.get_or_init(|| {
        big_stack(|| {
            grow(|rig| {
                let p = &mut rig.engine.search_params;
                [p.lmp_limit_d1, p.lmp_limit_d2, p.lmp_limit_d3] = [usize::MAX; 3];
            })
        })
    })
}

/// Runs `check` on every node searched to its end; it returns whether the node
/// was a case of the rule.
#[track_caller]
fn every_node_of(trees: &[Tree], mut check: impl FnMut(&Tree, usize, &Node) -> bool) {
    let mut cases = 0;
    for t in trees {
        for (id, n) in t.nodes.iter().enumerate() {
            cases += (!n.stopped && check(t, id, n)) as usize;
        }
    }
    assert!(cases > 0, "the trees hold no case of this rule");
}

#[track_caller]
fn every_node(check: impl FnMut(&Tree, usize, &Node) -> bool) {
    every_node_of(trees(), check);
}

fn null_window(n: &Node) -> bool {
    n.beta - n.alpha == 1
}

// ---- Transposition table ---------------------------------------------------

/// A score no search of the position would return by itself.
const TOLD: i32 = 4321;
const QUIET: &str = "r1bq1rk1/pppn1ppp/3bpn2/3p4/2PP4/2N1PN2/PPQ2PPP/R1B1KB1R w KQ - 2 8";

#[test]
fn a_table_score_cuts_only_when_its_bound_decides_the_window() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let best = rig.legal()[0];
        for (bound, window, cuts) in [
            (Bound::Exact, TOLD + 50, true),
            (Bound::Exact, TOLD - 50, true),
            (Bound::Lower, TOLD, true),
            (Bound::Lower, TOLD + 1, false),
            (Bound::Upper, TOLD + 1, true),
            (Bound::Upper, TOLD, false),
        ] {
            rig.store(3, TOLD, 2, bound, Some(best), false);
            let score = rig.negamax(3, window - 1, window, 2);
            assert!(!cuts || score == TOLD, "negamax gave {score} with beta {window}");
            assert!(cuts || rig.search.nodes > 1, "negamax cut with beta {window}");
            rig.search = Search::new(None);
            rig.store(0, TOLD, 2, bound, None, false);
            let nodes = record(|| {
                rig.quiescence(window - 1, window, 2);
            });
            assert_eq!(cuts, nodes[0].score == TOLD && nodes.len() == 1, "quiescence with beta {window}");
            rig.search = Search::new(None);
        }
    });
}

#[test]
fn a_table_score_from_a_shallower_search_does_not_cut() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        // With and without a check: the extension counts as depth.
        for (fen, depth) in [(QUIET, 5), ("4k3/8/8/8/4q3/8/PP6/R3K2R w - - 0 1", 5)] {
            rig.set(fen);
            let best = rig.legal()[0];
            let check = rig.board.is_in_check(rig.board.side_to_move) as i32;
            let mut cuts = |stored: i32| {
                // An upper bound: a good one would let the static eval cut.
                rig.store(stored, TOLD, 2, Bound::Upper, Some(best), false);
                rig.search = Search::new(None);
                rig.negamax(depth, TOLD, TOLD + 1, 2);
                rig.search.nodes == 1
            };
            assert!(cuts(depth + check), "{fen}");
            assert!(!cuts(depth + check - 1), "{fen}");
        }
    });
}

#[test]
fn a_node_on_the_principal_variation_is_searched_whatever_the_table_says() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let best = rig.legal()[0];
        rig.store(9, TOLD, 2, Bound::Exact, Some(best), true);
        assert_ne!(rig.negamax(3, -INF, INF, 2), TOLD);
    });
}

/// A node searches one ply less without a table move, so it must accept the
/// moveless entry such a search leaves, or it repeats it for ever.
#[test]
fn an_entry_this_node_would_leave_itself_is_accepted() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        // Above every fail-low prune, so that the node searches its moves.
        let depth = crate::tunables::iir_min_depth().max(6);
        let alpha = rig.static_eval() + 3000;
        rig.negamax(depth, alpha, alpha + 1, 2);
        rig.search = Search::new(None);
        rig.negamax(depth, alpha, alpha + 1, 2);
        assert_eq!(rig.search.nodes, 1);
    });
}

#[test]
fn a_stored_bound_says_truthfully_what_the_node_found() {
    every_node(|t, id, n| {
        let Some(e) = n.left.filter(|e| !same_entry(n.entry, Some(*e))) else { return false };
        // A draw by repetition belongs to the path, not to the position.
        if n.score == 0 || n.excluded.is_some() || t.nodes[id].children.iter().any(|&c| t.nodes[c].ply == n.ply && t.nodes[c].score == 0) {
            return false;
        }
        assert_eq!(score_from_tt(e.score, n.ply), n.score, "{}", t.at(id));
        let (alpha, beta) = n.window();
        let honest = match e.bound {
            Bound::Lower => n.score >= beta,
            Bound::Upper => n.score <= alpha,
            Bound::Exact => alpha < n.score && n.score < beta,
        };
        assert!(honest, "{}", t.at(id));
        true
    });
}

fn same_entry(a: Option<crate::tt::TTEntry>, b: Option<crate::tt::TTEntry>) -> bool {
    let fields = |e: crate::tt::TTEntry| (e.depth, e.score, e.static_eval, e.bound == Bound::Exact, e.bound == Bound::Lower, e.best, e.pv);
    a.map(fields) == b.map(fields)
}

#[test]
fn a_stored_entry_never_claims_more_depth_than_was_searched() {
    every_node(|t, id, n| {
        let Some(e) = n.left.filter(|e| !same_entry(n.entry, Some(*e))) else { return false };
        let p = t.parts(id);
        let searched = if n.kind == Kind::Quiescence || p.handoff.is_some() {
            0
        } else if let (true, Some(&(_, Some(verified)))) = (p.tried.is_empty(), p.probcut.last()) {
            t.nodes[verified].depth + 1
        } else if p.tried.is_empty() {
            return false;
        } else {
            t.move_depth(id, &p)
        };
        // ProbCut may count its margin over beta as a ply.
        let slack = (n.kind == Kind::Main && p.tried.is_empty() && p.handoff.is_none()) as i32;
        assert!(e.depth as i32 <= searched.max(0) + slack, "entry depth {} for {searched}: {}", e.depth, t.at(id));
        true
    });
}

#[test]
fn a_cutoff_stores_its_move_and_a_fail_low_stores_none() {
    let (mut cutoffs, mut fail_lows) = (0, 0);
    every_node(|t, id, n| {
        let Some(e) = n.left.filter(|e| !same_entry(n.entry, Some(*e))) else { return false };
        let p = t.parts(id);
        if n.kind == Kind::Quiescence || p.tried.is_empty() || n.excluded.is_some() || n.score == 0 {
            return false;
        }
        if n.score >= n.beta {
            assert_eq!(e.best, Some(p.tried.last().unwrap().mv), "{}", t.at(id));
            cutoffs += 1;
        } else if n.score <= n.alpha {
            // The slot may keep the move it had: that one was proven once.
            assert!(e.best == n.entry.and_then(|e| e.best), "{}", t.at(id));
            fail_lows += 1;
        }
        true
    });
    assert!(cutoffs > 0 && fail_lows > 0);
}

/// Neither the correction, the fifty-move scaling nor a table bound may get
/// into the table, or they would be applied again at every load.
#[test]
fn the_table_holds_the_uncorrected_eval() {
    every_node(|t, id, n| {
        let Some(eval) = n.left.and_then(|e| e.static_eval()).filter(|_| !same_entry(n.entry, n.left)) else { return false };
        assert!(!n.in_check, "{}", t.at(id));
        assert_eq!(eval, n.raw_eval, "{}", t.at(id));
        n.static_eval != n.raw_eval
    });
}

#[test]
fn a_bound_moves_the_static_eval_only_in_the_direction_it_proves() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let mut refined = |bound, score, eval| {
            rig.store(5, score, 3, bound, None, false);
            tt_refine_eval(rig.engine.tt.probe(rig.path[0]), eval, 3)
        };
        assert_eq!([refined(Bound::Lower, 100, 40), refined(Bound::Lower, 100, 140)], [100, 140]);
        assert_eq!([refined(Bound::Upper, 100, 40), refined(Bound::Upper, 100, 140)], [40, 100]);
        assert_eq!([refined(Bound::Exact, 100, 40), refined(Bound::Exact, 100, 140)], [100, 100]);
        for mate in [mated(9), -mated(9)] {
            assert_eq!(refined(Bound::Exact, mate, 40), 40, "a mate is no evaluation");
        }
    });
}

#[test]
fn a_stored_mate_keeps_its_distance_from_the_position() {
    big_stack(|| {
        // Black is mated next move whatever it does; then the same as a mate for White.
        for fen in ["k6n/8/8/8/8/8/1R6/2R4K b - - 0 1", "7k/8/5K2/8/8/8/8/R7 w - - 0 1"] {
            let mut rig = Rig::new(fen);
            let near = rig.negamax(6, -INF, INF, 1);
            assert!(near.abs() > MATE_NEAR, "{fen}: {near}");
            // The stored score answers for another ply.
            let bound = if near > 0 { near - 7 } else { near + 7 };
            let nodes = rig.search.nodes;
            assert_eq!(rig.negamax(1, bound, bound + 1, 5), near - 4 * near.signum(), "{fen}");
            assert_eq!(rig.search.nodes, nodes + 1, "{fen}: not from the table");
        }
    });
}

#[test]
fn a_search_of_some_root_moves_leaves_no_bound_for_the_position() {
    big_stack(|| {
        for threads in [1, 3] {
            let mut rig = Rig::new(QUIET);
            rig.engine.set_threads(threads);
            let reply = handle_go("go depth 5 searchmoves a2a3 h2h4", &mut rig.board, &mut rig.engine);
            assert!(["a2a3", "h2h4"].contains(&reply.as_deref().unwrap()));
            assert!(rig.engine.tt.probe(rig.key()).is_none(), "{threads} threads");
        }
    });
}

#[test]
fn a_root_that_fails_low_keeps_the_stored_move() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let mut moves = rig.legal();
        let (score, best, _) = rig.root(4, -INF, INF, &mut moves);
        rig.root(5, score + 500, score + 550, &mut moves);
        let entry = rig.engine.tt.probe(rig.key()).unwrap();
        assert!(entry.bound == Bound::Upper && entry.best == best);
    });
}

// ---- Mate distance ---------------------------------------------------------

/// Whether the side to move mates in at most `plies`, by trying everything.
fn mates_within(board: &mut Board, plies: usize) -> bool {
    let mut moves = Vec::new();
    board.generate_legal_moves(false, &mut moves);
    moves.into_iter().any(|mv| {
        let undo = board.make_move(mv);
        let mut replies = Vec::new();
        board.generate_legal_moves(false, &mut replies);
        let wins = if replies.is_empty() {
            board.is_in_check(board.side_to_move)
        } else {
            plies >= 3
                && replies.into_iter().all(|r| {
                    let undo = board.make_move(r);
                    let wins = mates_within(board, plies - 2);
                    board.undo_move(r, undo);
                    wins
                })
        };
        board.undo_move(mv, undo);
        wins
    })
}

#[test]
fn a_forced_mate_is_reported_at_its_shortest_length() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for fen in [
            "6k1/5ppp/8/8/8/8/5PPP/3R2K1 w - - 0 1",
            "7k/8/5K2/8/8/8/8/R7 w - - 0 1",
            "k7/8/3K4/8/8/8/8/7Q w - - 0 1",
            "7r/8/8/8/8/3k4/8/3K4 b - - 0 1",
            "r1bqkb1r/pppp1ppp/2n2n2/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4",
        ] {
            rig.set(fen);
            let mut board = bare(&mut rig.board);
            let plies = (1..=5).step_by(2).find(|&n| mates_within(&mut board, n)).expect(fen);
            // Twice: the second search starts from the first one's table.
            for run in ["cold", "warm"] {
                handle_go("go depth 10", &mut rig.board, &mut rig.engine);
                assert_eq!(LAST_SEARCH_SCORE.get(), -mated(plies), "{run}: {fen}");
            }
        }
    });
}

#[test]
fn no_score_is_better_than_a_mate_from_this_ply() {
    every_node(|t, id, n| {
        // A window of nothing but closer mates is answered with its own bound.
        let answered = n.children.is_empty() && n.score == n.alpha;
        assert!(answered || (mated(n.ply) <= n.score && n.score <= -mated(n.ply + 1)), "{}", t.at(id));
        n.score.abs() > MATE_NEAR
    });
}

#[test]
fn no_node_looks_for_a_longer_mate_than_the_one_already_found() {
    let check = |t: &Tree, id: usize, n: &Node| {
        if n.kind != Kind::Main || n.children.is_empty() {
            return false;
        }
        assert!(n.alpha < -mated(n.ply + 1) && n.beta > mated(n.ply), "{}", t.at(id));
        n.alpha > MATE_NEAR || n.beta < -MATE_NEAR
    };
    every_node_of(
        &[big_stack(|| {
            let mut rig = Rig::new("7k/8/5K2/8/8/8/8/R7 w - - 0 1");
            Tree { name: "a mate".into(), nodes: record(|| rig.deepen(9)) }
        })],
        check,
    );
    every_node(|t, id, n| {
        check(t, id, n);
        true
    });
}

#[test]
fn a_node_that_reports_being_mated_has_tried_every_move() {
    let check = |t: &Tree, id: usize, n: &Node| {
        let p = t.parts(id);
        if n.kind != Kind::Main || n.score > -MATE_NEAR || n.fails_high() || p.tried.is_empty() {
            return false;
        }
        assert_eq!(p.tried.len() + n.excluded.is_some() as usize, n.position.legal().len(), "{}", t.at(id));
        true
    };
    // Mate in two by a quiet move, against which Black has many quiets.
    let near_mates = big_stack(|| {
        let mut rig = Rig::new(QUIET);
        ["k6n/4pppp/8/8/8/8/2R5/3R3K w - - 0 1", "k3r2n/4pppp/8/8/8/6P1/2R2P2/3R2K1 w - - 0 1"]
            .map(|fen| {
                rig.set(fen);
                Tree { name: fen.into(), nodes: record(|| rig.deepen(9)) }
            })
    });
    every_node_of(&near_mates, check);
    every_node(|t, id, n| check(t, id, n) || n.kind == Kind::Main);
}

/// Far above beta is no reason to stop when beta itself says "we are mated".
#[test]
fn a_static_eval_never_refutes_a_mate() {
    big_stack(|| {
        // Black is mated on the next move but far from it by its static eval.
        let mut rig = Rig::new("k6n/8/8/8/8/8/1R6/2R4K b - - 0 1");
        // Passing (switched off below) and the move count may hide the mate.
        let p = &mut rig.engine.search_params;
        [p.lmp_limit_d1, p.lmp_limit_d2, p.lmp_limit_d3] = [usize::MAX; 3];
        for depth in 5..=RFP_MAX_DEPTH {
            rig.set("k6n/8/8/8/8/8/1R6/2R4K b - - 0 1");
            let alpha = mated(2 + 6);
            let key = rig.key();
            let score = super::negamax(
                &mut rig.board, depth, alpha, alpha + 1, 2, &mut rig.search, &mut rig.engine, &mut rig.path, key, None,
                false, None, false,
            );
            assert!(score <= alpha, "depth {depth}: {score}");
        }
    });
}

// ---- Draws -----------------------------------------------------------------

#[test]
fn a_position_met_before_is_a_draw() {
    big_stack(|| {
        // In the game, then in the search. Black is a queen down throughout.
        let mut rig = Rig::new("6k1/5ppp/8/8/8/8/5PPP/3Q2K1 w - - 0 1");
        rig.play(&["d1d2", "g8f8", "d2d1", "f8g8"]);
        assert_eq!(rig.negamax(3, -INF, INF, 1), 0);
        assert_eq!(rig.quiescence(-INF, INF, 1), 0);
        rig.play(&["h2h3", "g8f8"]);
        assert_ne!(rig.negamax(1, -INF, INF, 1), 0, "a pawn move ends all repetitions");
    });
    // In the tree: found by comparing positions, not keys.
    every_node(|t, id, n| {
        if n.kind == Kind::Root || n.ply < 4 || n.handoff || n.excluded.is_some() {
            return false;
        }
        let (mut i, mut back) = (id, 0);
        while let Some(p) = t.nodes[i].parent {
            // Not across a null move; a verification search is the same position.
            if t.nodes[i].prev.is_none() {
                return false;
            }
            if t.nodes[p].ply != t.nodes[i].ply {
                back += 1;
            }
            i = p;
            let past = &t.nodes[p].position;
            if back >= 4 && back <= n.position.clock && (Position { clock: n.position.clock, ..past.clone() }) == n.position {
                assert!(n.score == 0 || n.score == mated(n.ply), "{}", t.at(id));
                return true;
            }
        }
        false
    });
}

#[test]
fn a_side_that_can_repeat_never_scores_below_a_draw() {
    big_stack(|| {
        // Black is lost, but its knight can go back into the first position.
        let fen = "1n4k1/5ppp/8/8/8/8/5PPP/3Q2K1 w - - 0 1";
        let mut rig = Rig::new(fen);
        let prepare = |rig: &mut Rig| {
            rig.set(fen);
            rig.play(&["d1d2", "b8c6", "d2d1"]);
        };
        prepare(&mut rig);
        assert!(rig.static_eval() < -200);
        for depth in 0..6 {
            prepare(&mut rig);
            assert_eq!(rig.negamax(depth, -500, 500, 3), 0, "depth {depth}");
            // The draw belongs to this path: the table must not learn it.
            let entry = rig.engine.tt.probe(rig.key());
            assert!(entry.is_none_or(|e| e.bound == Bound::Upper), "depth {depth}");
            prepare(&mut rig);
            assert_eq!(rig.negamax(depth, -500, -499, 3), 0, "depth {depth}");
        }
        prepare(&mut rig);
        assert_eq!(rig.quiescence(-500, 500, 3), 0);
        // Not with the move that is left out, nor back across a null move.
        prepare(&mut rig);
        rig.search.excluded[3] = parse_uci_move(&mut rig.board, "c6b8");
        let score = rig.negamax(3, -500, 500, 3);
        assert!(score < 0, "{score}");
        prepare(&mut rig);
        let key = rig.key();
        assert!(upcoming_repetition(&rig.board, &rig.path, key, &rig.search, 3));
        rig.search.null_idx = 1;
        assert!(!upcoming_repetition(&rig.board, &rig.path, key, &rig.search, 3));
    });
}

#[test]
fn the_hundredth_quiet_halfmove_draws_unless_it_mates() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for (fen, expected) in [
            ("6k1/5ppp/8/8/8/8/5PPP/3Q2K1 b - - 100 80", 0),
            ("3Q2k1/5ppp/8/8/8/8/5PPP/6K1 b - - 100 80", mated(3)),
        ] {
            rig.set(fen);
            assert_eq!(rig.negamax(4, -INF, INF, 3), expected);
            assert_eq!(rig.quiescence(-INF, INF, 3), expected);
        }
        // One halfmove before, only a capture, a pawn move or a mate still counts.
        rig.set("6k1/5ppp/8/8/8/8/5PPP/Q5K1 w - - 99 80");
        assert_eq!(rig.negamax(3, -INF, INF, 2), -mated(3));
        rig.set("6k1/5pp1/7p/8/8/8/8/Q5K1 w - - 99 80");
        assert_eq!(rig.negamax(1, -INF, INF, 2), 0, "nothing resets the clock");
        rig.set("6k1/5pp1/7p/8/8/8/7P/Q5K1 w - - 99 80");
        assert!(rig.negamax(4, -INF, INF, 2) > 200, "a pawn move does");
    });
}

#[test]
fn material_that_cannot_win_is_a_draw() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for (fen, dead) in [
            ("8/8/4k3/8/8/2NK4/8/8 w - - 0 1", true),
            ("8/8/4k3/8/8/2BK4/8/8 b - - 0 1", true),
            ("8/8/4k3/8/8/2RK4/8/8 w - - 0 1", false),
            ("8/8/4k3/8/8/2NK4/7P/8 w - - 0 1", false),
        ] {
            rig.set(fen);
            assert_eq!(rig.negamax(2, -INF, INF, 2) == 0, dead, "{fen}");
            assert_eq!(rig.quiescence(-INF, INF, 2) == 0, dead, "{fen}");
        }
    });
}

#[test]
fn no_legal_move_is_mate_in_check_and_a_draw_otherwise() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for (fen, expected) in [("k7/2Q5/2K5/8/8/8/8/8 b - - 0 1", 0), ("k7/1Q6/2K5/8/8/8/8/8 b - - 0 1", mated(7))] {
            rig.set(fen);
            for depth in 0..5 {
                assert_eq!(rig.negamax(depth, -INF, INF, 7), expected, "depth {depth}: {fen}");
            }
        }
    });
}

// ---- Null move -------------------------------------------------------------

#[test]
fn a_null_move_is_never_followed_by_a_null_move() {
    every_node(|t, id, n| {
        let passes = n.kind == Kind::Main && t.parts(id).null.is_some();
        assert!(!passes || (n.prev.is_some() && n.allow_null), "{}", t.at(id));
        passes
    });
}

#[test]
fn passing_is_tried_only_where_it_could_hold() {
    every_node(|t, id, n| {
        if n.kind != Kind::Main || t.parts(id).null.is_none() {
            return false;
        }
        let side = color_index(n.position.side);
        let pieces = n.position.board().bb.pieces[side];
        assert!(pieces[1] | pieces[2] | pieces[3] | pieces[4] != 0, "zugzwang: {}", t.at(id));
        assert!(!n.in_check && null_window(n) && n.excluded.is_none(), "{}", t.at(id));
        assert!(n.static_eval >= n.beta, "{}", t.at(id));
        true
    });
}

#[test]
fn a_null_move_only_passes_the_turn() {
    every_node(|t, id, n| {
        let Some(null) = (n.kind == Kind::Main).then(|| t.parts(id).null).flatten().map(|c| &t.nodes[c]) else { return false };
        let (now, then) = (&n.position, &null.position);
        assert!(now.squares == then.squares && now.castling == then.castling && now.side != then.side, "{}", t.at(id));
        assert!(then.en_passant.is_none() && then.clock > now.clock, "{}", t.at(id));
        assert_eq!((null.alpha, null.beta), (-n.beta, -n.alpha), "{}", t.at(id));
        assert!(null.depth < n.depth - 1, "not reduced: {}", t.at(id));
        true
    });
}

/// The opponent wasted no move in a real game, so the mate is not proven.
#[test]
fn a_mate_found_after_passing_is_not_reported_as_a_mate() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        // Just enough above beta to pass, too deep to stop on the static eval.
        let beta = rig.static_eval() - crate::tunables::nmp_eval_margin();
        let depth = RFP_MAX_DEPTH + 2;
        // The table says that the opponent, to move, is mated.
        let passed = crate::tt::null_move_hash(rig.key(), rig.board.en_passant, &rig.engine.zobrist);
        rig.engine.tt.store(passed, depth, score_to_tt(mated(8), 2), None, Bound::Upper, None, false);
        assert_eq!(rig.negamax_as(depth, beta - 1, beta, 1, true), beta);
        assert_eq!(rig.search.nodes, 2, "more than the pass was searched");
    });
}

#[test]
fn every_node_leaves_board_path_and_marks_as_it_found_them() {
    every_node(|t, id, n| {
        assert!(n.restored, "{}", t.at(id));
        true
    });
    // Also when the search is stopped in the middle.
    for t in stopped_trees() {
        for (id, n) in t.nodes.iter().enumerate() {
            assert!(n.restored, "stopped: {}", t.at(id));
        }
    }
}

// ---- Pruning ---------------------------------------------------------------

/// Nodes that went through their moves without a cutoff, with what they tried.
fn exhausted(t: &Tree, id: usize, n: &Node) -> Option<Parts> {
    if n.kind == Kind::Quiescence || n.fails_high() {
        return None;
    }
    Some(t.parts(id)).filter(|p| !p.tried.is_empty())
}

fn skipped(n: &Node, p: &Parts) -> Vec<Move> {
    n.position.legal().into_iter().filter(|&mv| Some(mv) != n.excluded && !p.tried.iter().any(|t| t.mv == mv)).collect()
}

#[test]
fn no_move_is_pruned_in_check_or_on_the_principal_variation() {
    let (mut checks, mut open) = (0, 0);
    every_node(|t, id, n| {
        // One centipawn below beta the rest of the window is a null window.
        if !n.in_check && n.window().1 - n.score <= 1 {
            return false;
        }
        if !n.in_check && null_window(n) {
            return false;
        }
        let Some(p) = exhausted(t, id, n) else { return false };
        assert!(skipped(n, &p).is_empty(), "{}", t.at(id));
        checks += n.in_check as usize;
        open += !null_window(n) as usize;
        true
    });
    assert!(checks > 0 && open > 0);
}

#[test]
fn captures_alone_never_settle_a_node_on_the_principal_variation() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let eval = rig.static_eval();
        for depth in 1..=3 {
            rig.set(QUIET);
            let nodes = record(|| {
                rig.negamax(depth, eval + 3000, eval + 3100, 2);
            });
            assert!(nodes.iter().all(|n| !(n.handoff && n.ply == 2)), "depth {depth}");
        }
    });
}

#[test]
fn a_killer_or_counter_move_is_never_pruned() {
    every_node(|t, id, n| {
        if n.kind != Kind::Main {
            return false;
        }
        let Some(p) = exhausted(t, id, n) else { return false };
        // The singular test and passing may set new ones before the moves.
        if p.null.is_some() || p.verification.is_some() || !p.probcut.is_empty() {
            return false;
        }
        let kept = [n.killers[0], n.killers[1], n.counter];
        let skipped = skipped(n, &p);
        let board = n.position.board();
        for mv in &skipped {
            assert!(is_tactical_move(&board, *mv) || !kept.contains(&Some(*mv)), "{} skipped: {}", move_to_uci(*mv), t.at(id));
        }
        !skipped.is_empty() && kept.iter().flatten().any(|k| p.tried.iter().any(|t| t.mv == *k))
    });
}

#[test]
fn a_capture_or_queen_promotion_that_loses_nothing_is_never_pruned() {
    every_node(|t, id, n| {
        let Some(p) = exhausted(t, id, n) else { return false };
        let board = n.position.board();
        for mv in skipped(n, &p) {
            assert!(!is_tactical_move(&board, mv) || see(&board, mv) < 0, "{} skipped: {}", move_to_uci(mv), t.at(id));
        }
        p.tried.iter().any(|t| is_tactical_move(&board, t.mv))
    });
}

#[test]
fn a_capture_that_loses_little_for_the_depth_is_still_tried() {
    every_node(|t, id, n| {
        if n.kind != Kind::Main || !null_window(n) || n.in_check || n.score.abs() > MATE_NEAR {
            return false;
        }
        let p = t.parts(id);
        if p.tried.len() < 2 || !(2..=crate::tunables::see_capture_max_depth()).contains(&t.move_depth(id, &p)) {
            return false;
        }
        let board = n.position.board();
        p.tried[1..].iter().any(|m| is_capture_move(&board, m.mv) && see(&board, m.mv) < 0)
    });
}

#[test]
fn a_sound_quiet_is_skipped_only_when_the_eval_is_below_alpha_and_it_gives_no_check() {
    let (mut futile, mut checks) = (0, 0);
    every_node_of(trees_without_move_count_prune(), |t, id, n| {
        let Some(p) = exhausted(t, id, n) else { return false };
        let board = n.position.board();
        let info = CheckInfo::new(&board);
        checks += p.tried.iter().any(|t| info.gives_check(&board, t.mv)) as usize;
        for mv in skipped(n, &p) {
            if is_tactical_move(&board, mv) || see(&board, mv) < 0 {
                continue;
            }
            // (Alpha may have risen to one below beta: a null window again.)
            assert!(n.static_eval <= n.alpha.max(n.score), "{} skipped: {}", move_to_uci(mv), t.at(id));
            assert!(!info.gives_check(&board, mv), "check {} skipped: {}", move_to_uci(mv), t.at(id));
            // The move might have reached the eval plus the margin.
            assert!(n.score >= n.static_eval, "bound below the skipped {}: {}", move_to_uci(mv), t.at(id));
            futile += 1;
        }
        true
    });
    assert!(futile > 0 && checks > 0);
}

/// Checked with limits of 0, which the UCI options allow.
#[test]
fn a_node_with_a_legal_move_always_searches_one() {
    let trees = big_stack(|| {
        grow(|rig| {
            let p = &mut rig.engine.search_params;
            [p.lmp_limit_d1, p.lmp_limit_d2, p.lmp_limit_d3] = [0; 3];
        })
    });
    every_node_of(&trees, |t, id, n| {
        assert!(n.score.abs() <= MATE_SCORE, "{}", t.at(id));
        // A result to store takes a search of something.
        let learnt = n.kind == Kind::Main && !same_entry(n.entry, n.left);
        assert!(!learnt || !n.children.is_empty(), "{}", t.at(id));
        n.kind == Kind::Main && n.score < n.beta && t.parts(id).tried.len() == 1
    });
}

#[test]
fn a_shallow_node_far_above_beta_fails_high_and_sooner_when_improving() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let eval = rig.static_eval();
        // The least distance above beta at which nothing is searched.
        let mut margin = |depth, before: i32| {
            let mut at_once = |above: i32| {
                rig.set(QUIET);
                (rig.search.static_evals[1], rig.search.static_evals[2], rig.search.static_evals[3]) = (-before, before, -before);
                let beta = eval - above;
                let score = rig.negamax(depth, beta - 1, beta, 4);
                assert!(rig.search.nodes > 1 || score >= beta);
                rig.search.nodes == 1
            };
            assert!(at_once(5000) && !at_once(-50));
            let (mut searched, mut pruned) = (-50, 5000);
            while pruned - searched > 1 {
                let mid = (pruned + searched) / 2;
                *(if at_once(mid) { &mut pruned } else { &mut searched }) = mid;
            }
            pruned
        };
        for depth in 1..=RFP_MAX_DEPTH {
            let (improving, not) = (margin(depth, eval - 100), margin(depth, eval + 100));
            assert!(0 <= improving && improving < not, "depth {depth}: {improving} and {not}");
        }
    });
}

#[test]
fn a_probcut_needs_a_move_that_beats_the_raised_bound_twice() {
    let mut cuts = 0;
    every_node(|t, id, n| {
        let p = if n.kind == Kind::Main { t.parts(id) } else { return false };
        if p.probcut.is_empty() {
            return false;
        }
        assert!(!n.in_check && null_window(n) && n.excluded.is_none(), "{}", t.at(id));
        for &(first, second) in &p.probcut {
            let raised = -t.nodes[first].alpha;
            assert!(raised > n.beta && null_window(&t.nodes[first]), "{}", t.at(id));
            let Some(second) = second.map(|s| &t.nodes[s]) else { continue };
            assert_eq!((second.alpha, second.beta), (-raised, 1 - raised), "{}", t.at(id));
            if -second.score >= raised {
                assert!(p.tried.is_empty() && n.score >= raised, "{}", t.at(id));
                cuts += 1;
            }
        }
        // Ended without one of its own moves: a ProbCut move was good enough
        // (unless the singular test ended it, a rule of its own).
        if p.tried.is_empty() && p.verification.is_none() {
            let last = p.probcut.last().unwrap();
            assert!(last.1.is_some_and(|s| -t.nodes[s].score >= -t.nodes[last.0].alpha), "{}", t.at(id));
        }
        true
    });
    assert!(cuts > 0);
}

// ---- Reductions and re-searches --------------------------------------------

#[test]
fn a_node_without_a_table_move_is_searched_less_deeply() {
    every_node(|t, id, n| {
        let p = if n.kind == Kind::Main { t.parts(id) } else { return false };
        if p.tried.is_empty() || n.excluded.is_some() {
            return false;
        }
        let (full, used) = (n.depth + n.in_check as i32, t.move_depth(id, &p));
        let unknown = n.entry.and_then(|e| e.best).is_none();
        if unknown && full >= crate::tunables::iir_min_depth() {
            assert!(used < full, "{}", t.at(id));
            return true;
        }
        assert_eq!(used, full, "{}", t.at(id));
        false
    });
}

#[test]
fn only_late_quiets_out_of_check_are_reduced_and_never_into_quiescence() {
    every_node(|t, id, n| {
        let p = t.parts(id);
        if n.kind == Kind::Quiescence || p.tried.is_empty() {
            return false;
        }
        let depth = t.move_depth(id, &p);
        let board = n.position.board();
        let mut reduced = false;
        for (i, tried) in p.tried.iter().enumerate().skip(1) {
            let first = &t.nodes[tried.searches[0]];
            assert!(first.depth < depth, "extended: {} {}", move_to_uci(tried.mv), t.at(id));
            if first.depth < depth - 1 && n.kind == Kind::Main {
                assert!(i > 0 && !n.in_check && !is_tactical_move(&board, tried.mv), "{} {}", move_to_uci(tried.mv), t.at(id));
                assert!(first.depth >= 1, "{} {}", move_to_uci(tried.mv), t.at(id));
                reduced = true;
            }
        }
        reduced
    });
}

/// Reduced, then to full depth, then with the open window: a move takes over
/// only on the last of these that its scores call for.
#[test]
fn a_move_raises_alpha_only_after_an_unreduced_search() {
    let (mut verified, mut opened, mut at_root) = (0, 0, 0);
    let mut check = |t: &Tree, id: usize, n: &Node| {
        let p = t.parts(id);
        if n.kind == Kind::Quiescence || p.tried.is_empty() {
            return false;
        }
        let depth = t.move_depth(id, &p);
        let (mut alpha, beta) = n.window();
        // An available repetition lifts alpha to the draw.
        if n.kind == Kind::Main && alpha < 0 && t.nodes[p.tried[0].searches[0]].beta == 0 {
            alpha = 0;
        }
        for (i, tried) in p.tried.iter().enumerate() {
            let runs: Vec<&Node> = tried.searches.iter().map(|&s| &t.nodes[s]).collect();
            let what = || format!("{} at {}", move_to_uci(tried.mv), t.at(id));
            if i == 0 {
                assert_eq!((runs.len(), runs[0].alpha, runs[0].beta), (1, -beta, -alpha), "{}", what());
            } else {
                let mut want = vec![(-alpha - 1, -alpha)];
                let mut k = 0;
                if runs[0].depth < depth - 1 && -runs[0].score > alpha {
                    want.push((-alpha - 1, -alpha));
                    k = 1;
                    verified += 1;
                    at_root += (n.kind == Kind::Root) as usize;
                }
                assert!(runs.len() > k, "not searched again unreduced: {}", what());
                assert!(k == 0 || runs[k].depth == depth - 1, "{}", what());
                let score = -runs[k].score;
                if score > alpha && score < beta {
                    want.push((-beta, -alpha));
                    opened += 1;
                }
                let got: Vec<_> = runs.iter().map(|r| (r.alpha, r.beta)).collect();
                assert_eq!(got, want, "{}", what());
                assert!(-runs.last().unwrap().score <= alpha || runs.last().unwrap().depth == depth - 1, "{}", what());
            }
            alpha = alpha.max(-runs.last().unwrap().score);
        }
        assert!(n.score <= n.alpha || n.score >= alpha, "{}", t.at(id));
        true
    };
    every_node(&mut check);
    // A root search without earlier iterations finds its best move late.
    let unprepared = big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let mut trees = Vec::new();
        for (fen, _) in POSITIONS {
            rig.set(fen);
            let mut moves = rig.legal();
            let nodes = record(|| {
                rig.root(6, -INF, INF, &mut moves);
            });
            trees.push(Tree { name: fen.into(), nodes });
        }
        trees
    });
    every_node_of(&unprepared, &mut check);
    assert!(verified > 0 && opened > 0 && at_root > 0);
}

#[test]
fn a_node_reports_its_best_move_s_score() {
    every_node(|t, id, n| {
        let p = t.parts(id);
        if p.tried.is_empty() {
            return false;
        }
        let best = p.tried.iter().map(|m| -t.nodes[*m.searches.last().unwrap()].score).max().unwrap();
        assert!(n.score >= best, "{}", t.at(id));
        // More than its best move only as a fail-low, a draw in hand, or a stand pat.
        if n.kind == Kind::Main && n.score > n.alpha && n.score != 0 {
            assert_eq!(n.score, best, "{}", t.at(id));
        }
        true
    });
}

#[test]
fn a_child_of_an_expected_cut_node_is_an_expected_all_node() {
    every_node(|t, id, n| {
        let p = if n.kind == Kind::Main { t.parts(id) } else { return false };
        assert!(null_window(n) || !n.cut_node, "a cut node with an open window: {}", t.at(id));
        let flag = |c: usize| t.nodes[c].cut_node;
        for c in p.null.into_iter().chain(p.probcut.iter().filter_map(|c| c.1)) {
            assert_eq!(flag(c), !n.cut_node, "{}", t.at(id));
        }
        for (i, tried) in p.tried.iter().enumerate() {
            let child = &t.nodes[tried.searches[0]];
            if !null_window(child) {
                assert!(!child.cut_node, "{}", t.at(id));
            } else if n.cut_node && i == 0 {
                assert!(!child.cut_node, "{}", t.at(id));
            } else if !n.cut_node && null_window(n) {
                assert!(child.cut_node, "{}", t.at(id));
            }
        }
        !p.tried.is_empty()
    });
}

/// Reductions of the ordinary quiets of one node, all of which fail low by far
/// (so nothing but the rule decides): (move, gives check, plies), in order.
fn reductions(rig: &mut Rig, depth: i32, beta_above: i32, cut_node: bool) -> Vec<(Move, bool, i32)> {
    let alpha = 5000;
    let board = bare(&mut rig.board);
    let t = Tree {
        name: String::new(),
        nodes: record(|| {
            rig.negamax_as(depth, alpha, alpha + beta_above, 4, cut_node);
        }),
    };
    let p = t.parts(0);
    let depth = t.move_depth(0, &p);
    let info = CheckInfo::new(&board);
    let late = p.tried.iter().skip(rig.engine.search_params.lmr_min_move_index);
    late.filter(|m| !is_tactical_move(&board, m.mv))
        .map(|m| (m.mv, info.gives_check(&board, m.mv), depth - 1 - t.nodes[m.searches[0]].depth))
        .collect()
}

/// `more` and `less` prepare a node; over all positions the first must be
/// reduced more, and never less.
#[track_caller]
fn assert_reduced_more(depth: i32, window: i32, more: impl Fn(&mut Rig) -> bool + Sync, less: impl Fn(&mut Rig) -> bool + Sync) {
    let (m, l) = big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let mut sums = (0, 0);
        for (fen, _) in POSITIONS {
            let mut sum = |prepare: &dyn Fn(&mut Rig) -> bool| {
                rig.set(fen);
                if rig.board.is_in_check(rig.board.side_to_move) {
                    return 0;
                }
                let cut_node = prepare(&mut rig);
                reductions(&mut rig, depth, window, cut_node).iter().map(|r| r.2).sum()
            };
            let (m, l): (i32, i32) = (sum(&more), sum(&less));
            assert!(m >= l, "{m} plies against {l} in {fen}");
            sums = (sums.0 + m, sums.1 + l);
        }
        sums
    });
    assert!(m > l, "{m} plies against {l}");
}

const OPEN: i32 = 100;

#[test]
fn moves_at_an_expected_cut_node_are_reduced_more() {
    // Whatever the terms are tuned to, here and below they are on.
    let node = |cut_node: bool| {
        move |rig: &mut Rig| {
            rig.engine.search_params.lmr_cut_node = 1;
            cut_node
        }
    };
    assert_reduced_more(8, OPEN, node(true), node(false));
}

#[test]
fn moves_are_reduced_more_when_the_eval_is_not_improving() {
    let two_plies_ago = |eval: i32| {
        move |rig: &mut Rig| {
            rig.engine.search_params.lmr_not_improving = 1;
            // The opponent's eval, one ply ago, says the opposite.
            (rig.search.static_evals[2], rig.search.static_evals[3]) = (eval, -eval);
            false
        }
    };
    assert_reduced_more(8, OPEN, two_plies_ago(9000), two_plies_ago(-9000));
}

#[test]
fn moves_with_a_bad_history_are_reduced_more() {
    if crate::tunables::lmr_hist_continuous() != 0 && crate::tunables::lmr_hist_mul_1024() <= 0 {
        return; // tuned away
    }
    let history = |value: i16| {
        move |rig: &mut Rig| {
            rig.engine.history.iter_mut().flatten().flatten().flatten().flatten().for_each(|h| *h = value);
            false
        }
    };
    assert_reduced_more(8, OPEN, history(-8000), history(8000));
}

#[test]
fn moves_of_a_position_once_on_the_principal_variation_are_reduced_less() {
    use crate::tunables::*;
    if tt_pv_lmr_1024() == 0 {
        return; // tuned away
    }
    // Deeper than any prune at a null window.
    let depth = futility_max_depth().max(see_quiet_max_depth()).max(RFP_MAX_DEPTH) + 1;
    let stored = |pv: bool| {
        move |rig: &mut Rig| {
            let first = rig.legal()[0];
            rig.store(0, 0, 4, Bound::Upper, Some(first), pv);
            false
        }
    };
    assert_reduced_more(depth, 1, stored(false), stored(true));
}

#[test]
fn a_later_move_is_reduced_at_least_as_much_and_a_check_less() {
    big_stack(|| {
        let table = build_lmr_table();
        for d in 1..LMR_MAX_DEPTH {
            for m in 1..LMR_MAX_MOVES {
                assert!(table[d][m] >= table[d - 1][m] && table[d][m] >= table[d][m - 1], "depth {d} move {m}");
            }
        }
        let mut rig = Rig::new(QUIET);
        // In a search the history learns between two moves, so compare sums.
        let (mut early, mut late) = (0, 0);
        for (fen, _) in POSITIONS {
            rig.set(fen);
            if rig.board.is_in_check(rig.board.side_to_move) {
                continue;
            }
            let all = reductions(&mut rig, 8, OPEN, false);
            let plain: Vec<i32> = all.iter().filter(|r| !r.1).map(|r| r.2).collect();
            let half = plain.len() / 2;
            early += plain[..half].iter().sum::<i32>();
            late += plain[plain.len() - half..].iter().sum::<i32>();
        }
        assert!(late > early, "{early} plies, then {late}");
        // The same moves with the enemy king on every square: a check from one,
        // a plain move from another. (Plies, count) of both, by move.
        let mut moves = std::collections::BTreeMap::<u16, [(i32, i32); 2]>::new();
        for square in 0..64u8 {
            rig.set("7k/8/8/3N4/1Q6/8/PP6/1K5R w - - 0 1");
            let (king, home) = (rig.board.squares[63], rig.board.squares[square as usize]);
            if square != 63 && home.is_some() {
                continue;
            }
            (rig.board.squares[63], rig.board.black_king_sq) = (None, Some(square));
            rig.board.squares[square as usize] = king;
            rig.board.bb = rig.board.recompute_bb();
            rig.board.attach_nnue(rig.engine.active_net());
            rig.path = vec![board_hash(&rig.board, &rig.engine.zobrist)];
            if rig.board.is_in_check(Color::Black) {
                continue;
            }
            for (mv, check, plies) in reductions(&mut rig, 8, OPEN, false) {
                let sum = &mut moves.entry(mv.raw()).or_default()[check as usize];
                *sum = (sum.0 + plies, sum.1 + 1);
            }
        }
        let both = moves.values().filter(|[plain, check]| plain.1 > 0 && check.1 > 0);
        let less: f64 = both.map(|[plain, check]| plain.0 as f64 / plain.1 as f64 - check.0 as f64 / check.1 as f64).sum();
        assert!(less > 0.0, "checks are reduced {less} plies less");
    });
}

// ---- Extensions ------------------------------------------------------------

#[test]
fn a_node_in_check_is_searched_a_ply_deeper_once() {
    // The depth at which a node tests its table move for being singular
    // depends on its own depth alone, so an extension there counts once.
    let mut tested = std::collections::HashMap::new();
    every_node(|t, id, n| {
        let p = if n.kind == Kind::Main { t.parts(id) } else { return false };
        if let Some(v) = p.verification.map(|v| &t.nodes[v]) {
            let own = n.depth + n.in_check as i32;
            let its = v.depth + v.in_check as i32;
            assert_eq!(*tested.entry(own).or_insert(its), its, "{}", t.at(id));
        }
        // Without a table move the ply may go again.
        let known = n.entry.and_then(|e| e.best).is_some() && n.excluded.is_none();
        if !n.in_check || !known || p.tried.is_empty() {
            return false;
        }
        for tried in p.tried.iter().skip(1) {
            assert_eq!(t.nodes[tried.searches[0]].depth, n.depth, "{}", t.at(id));
        }
        p.tried.len() > 1
    });
    // Depth 0 in check is no quiescence node.
    big_stack(|| {
        let mut rig = Rig::new("4k3/8/8/8/4q3/8/PP6/R3K2R w - - 0 1");
        let nodes = record(|| {
            rig.negamax(0, -INF, INF, 2);
        });
        assert!(nodes.iter().all(|n| !(n.handoff && n.ply == 2)));
    });
}

#[test]
fn the_table_move_is_extended_only_when_every_other_move_fails_below_it() {
    let (mut singular, mut not) = (0, 0);
    every_node(|t, id, n| {
        let p = if n.kind == Kind::Main { t.parts(id) } else { return false };
        let normal = n.depth + n.in_check as i32 - 1;
        let known = n.entry.and_then(|e| e.best);
        let first = p.tried.first().filter(|m| Some(m.mv) == known).map(|m| t.nodes[m.searches[0]].depth);
        let Some(v) = p.verification.map(|v| &t.nodes[v]) else {
            assert!(first.is_none_or(|d| d == normal), "extended untested: {}", t.at(id));
            return false;
        };
        let e = n.entry.unwrap();
        assert!(v.excluded.is_some() && v.excluded == known && n.excluded.is_none(), "{}", t.at(id));
        assert!(e.bound != Bound::Upper, "nothing says the move is good: {}", t.at(id));
        assert!(null_window(v) && v.beta <= score_from_tt(e.score, n.ply), "{}", t.at(id));
        assert!(v.depth < n.depth && !v.allow_null, "{}", t.at(id));
        let Some(first) = first else {
            // Multi-cut: another move beats beta as well.
            assert!(null_window(n) && v.score >= n.beta && n.score >= n.beta, "{}", t.at(id));
            return true;
        };
        if v.score < v.beta {
            assert!(first > normal, "singular, not extended: {}", t.at(id));
            singular += 1;
        } else {
            assert!(first <= normal, "not singular, extended: {}", t.at(id));
            not += 1;
        }
        true
    });
    assert!(singular > 0 && not > 0);
}

#[test]
fn a_singular_test_never_searches_or_stores_the_whole_node() {
    every_node(|t, id, n| {
        let Some(left_out) = n.excluded else { return false };
        let p = t.parts(id);
        assert!(p.tried.iter().all(|m| m.mv != left_out), "{}", t.at(id));
        // Nor is it answered without looking at the alternatives.
        let alone = n.position.legal() == [left_out];
        assert!(!p.tried.is_empty() || alone || n.score == 0, "{}", t.at(id));
        assert!(p.handoff.is_none() && p.null.is_none() && p.probcut.is_empty() && p.verification.is_none(), "{}", t.at(id));
        // The slot may be lost to another position, never rewritten.
        assert!(n.left.is_none() || same_entry(n.left, n.entry), "{}", t.at(id));
        true
    });
}

#[test]
fn singular_extensions_on_a_path_stay_within_their_budget() {
    let mut most = 0;
    every_node(|t, id, n| {
        if n.kind == Kind::Root {
            return false;
        }
        // Count them on the way up, and compare with the search's own count.
        let (mut taken, mut i) = (0, id);
        while let Some(parent) = t.nodes[i].parent {
            let (up, child) = (&t.nodes[parent], &t.nodes[i]);
            let extended = child.kind == Kind::Main
                && up.kind == Kind::Main
                && child.ply > up.ply
                && child.depth > up.depth + up.in_check as i32 - 1;
            taken += extended as i32;
            i = parent;
        }
        if n.ply < MAX_PLY && n.kind == Kind::Main {
            assert_eq!(n.singular_on_path, taken, "{}", t.at(id));
        }
        // One is granted while the path is still within budget.
        assert!((taken - 1) * crate::tunables::se_path_plies_x4() < 4 * n.ply as i32, "{taken}: {}", t.at(id));
        most = most.max(taken);
        taken > 0
    });
    assert!(most > 1);
}

// ---- Quiescence ------------------------------------------------------------

#[test]
fn quiescence_out_of_check_tries_exactly_the_captures_that_lose_nothing() {
    every_node(|t, id, n| {
        let p = if n.kind == Kind::Quiescence && !n.in_check { t.parts(id) } else { return false };
        if p.tried.is_empty() {
            return false;
        }
        let board = n.position.board();
        let sound = |mv: Move| is_tactical_move(&board, mv) && see(&board, mv) >= 0;
        for m in &p.tried {
            assert!(sound(m.mv), "{} at {}", move_to_uci(m.mv), t.at(id));
        }
        if n.score < n.beta {
            for mv in skipped(n, &p) {
                assert!(!sound(mv), "{} skipped at {}", move_to_uci(mv), t.at(id));
            }
        }
        true
    });
}

#[test]
fn quiescence_in_check_tries_every_move_and_may_not_stand_pat() {
    every_node(|t, id, n| {
        if n.kind != Kind::Quiescence || !n.in_check || n.score >= n.beta || n.handoff {
            return false;
        }
        let p = t.parts(id);
        if p.tried.is_empty() {
            return false;
        }
        assert!(skipped(n, &p).is_empty(), "{}", t.at(id));
        let best = p.tried.iter().map(|m| -t.nodes[m.searches[0]].score).max().unwrap();
        assert!(n.score == best || n.score == 0, "{}", t.at(id));
        true
    });
    big_stack(|| {
        // A queen up, but every move loses it or the king.
        let mut rig = Rig::new("6k1/8/8/8/8/8/r7/1r4K1 w - - 0 1");
        assert_eq!(rig.quiescence(-INF, INF, 2), mated(2));
    });
}

#[test]
fn quiescence_out_of_check_may_decline_every_capture() {
    every_node(|t, id, n| {
        if n.kind != Kind::Quiescence || n.in_check || n.children.is_empty() {
            return false;
        }
        assert!(n.score >= n.static_eval, "{}", t.at(id));
        // The captures need only beat it.
        let first = &t.nodes[n.children[0]];
        assert_eq!(first.beta, -n.alpha.max(n.static_eval).max(if first.beta == 0 { 0 } else { -INF }), "{}", t.at(id));
        true
    });
}

// ---- Move picker -----------------------------------------------------------

#[test]
fn every_move_tried_is_legal_and_tried_once() {
    every_node(|t, id, n| {
        let p = t.parts(id);
        let legal = n.position.legal();
        for (i, m) in p.tried.iter().enumerate() {
            assert!(legal.contains(&m.mv), "{} at {}", move_to_uci(m.mv), t.at(id));
            assert!(p.tried[..i].iter().all(|o| o.mv != m.mv), "{} twice at {}", move_to_uci(m.mv), t.at(id));
        }
        !p.tried.is_empty()
    });
}

#[test]
fn the_table_move_is_tried_first() {
    every_node(|t, id, n| {
        let p = t.parts(id);
        let (Some(first), Some(best)) = (p.tried.first(), n.entry.and_then(|e| e.best)) else { return false };
        if n.kind != Kind::Main || n.excluded.is_some() {
            return false;
        }
        assert_eq!(move_to_uci(first.mv), move_to_uci(best), "{}", t.at(id));
        true
    });
}

/// Two positions can share a key, so the stored move may not fit this one.
#[test]
fn an_illegal_table_move_is_never_played() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for foreign in [Move::new(36, 28, None, false, false), Move::new(0, 56, None, false, false), Move::new(4, 6, None, false, true)] {
            rig.set(QUIET);
            assert!(!rig.legal().contains(&foreign));
            let t = Tree {
                name: "a foreign table move".into(),
                nodes: record(|| {
                    rig.store(0, 0, 2, Bound::Upper, Some(foreign), false);
                    rig.negamax(3, -INF, INF, 2);
                }),
            };
            let mut tried: Vec<u16> = t.parts(0).tried.iter().map(|m| m.mv.raw()).collect();
            let mut legal: Vec<u16> = rig.legal().iter().map(|m| m.raw()).collect();
            (tried.sort(), legal.sort());
            assert_eq!(tried, legal);
        }
    });
}

// ---- What the search learns ------------------------------------------------

#[test]
fn a_cutoff_credits_its_move_and_blames_only_the_moves_tried_before() {
    let (mut quiet_cuts, mut capture_cuts) = (0, 0);
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for (fen, _) in POSITIONS {
            rig.set(fen);
            for first in rig.legal() {
                // A one-ply search: its children are all quiescence.
                let start = |rig: &mut Rig| {
                    rig.set(fen);
                    rig.make(first);
                    let board = &rig.board;
                    !board.is_in_check(board.side_to_move)
                };
                if !start(&mut rig) {
                    continue;
                }
                let best = rig.negamax(1, -INF, INF, 3);
                start(&mut rig);
                let t = Tree {
                    name: fen.into(),
                    nodes: record(|| {
                        rig.negamax(1, best - 200, best, 3);
                    }),
                };
                let mut p = t.parts(0);
                if t.nodes[0].score < best || p.tried.is_empty() {
                    continue;
                }
                let cutter = p.tried.pop().unwrap().mv;
                let tried: Vec<Move> = p.tried.iter().map(|m| m.mv).collect();
                let (board, engine) = (&rig.board, &rig.engine);
                let side = board.side_to_move;
                let maps = node_threat_maps(board, &engine.search_params);
                let threats = history_threats(&maps, &engine.search_params);
                let quiet_cut = !is_tactical_move(board, cutter);
                // Two pieces of a kind that go to the same square share a slot.
                let slot = |mv: Move| (mover_kind(board, mv), mv.to());
                let shared = |mv: Move| tried.iter().chain([&cutter]).any(|&o| o != mv && slot(o) == slot(mv));
                for mv in t.nodes[0].position.legal().into_iter().filter(|&mv| !shared(mv)) {
                    let what = format!("{} after the cutoff by {} in {fen}", move_to_uci(mv), move_to_uci(cutter));
                    let (before, cut) = (tried.contains(&mv), mv == cutter);
                    if is_tactical_move(board, mv) {
                        // Promotions without a capture have no capture history.
                        if is_capture_move(board, mv) && (cut || before) {
                            assert_eq!(capture_history_score(engine, side, board, mv).signum(), cut as i32 - before as i32, "{what}");
                            capture_cuts += cut as usize;
                        }
                        continue;
                    }
                    let sign = if quiet_cut { cut as i32 - before as i32 } else { 0 };
                    assert_eq!(history_score(&engine.history, side, threats, mv).signum(), sign, "{what}");
                    assert_eq!(continuation_history_score(engine, board, Some(first), mv).signum(), sign, "{what}");
                }
                let remembered = quiet_cut.then_some(cutter);
                assert_eq!(counter_move_for(engine, side, Some(first)), remembered);
                assert_eq!(rig.search.killers[3], [remembered, None]);
                quiet_cuts += (quiet_cut && !tried.is_empty()) as usize;
            }
        }
    });
    assert!(quiet_cuts > 0 && capture_cuts > 0);
}

#[test]
fn the_last_two_different_quiet_cutoffs_are_the_killers() {
    every_node(|t, id, n| {
        let p = if n.kind == Kind::Main { t.parts(id) } else { return false };
        let Some(last) = p.tried.last().filter(|_| n.score >= n.beta && p.verification.is_none() && n.score != 0) else { return false };
        if is_tactical_move(&n.position.board(), last.mv) || -t.nodes[*last.searches.last().unwrap()].score < n.beta {
            return false;
        }
        let older = if n.killers[0] == Some(last.mv) { n.killers[1] } else { n.killers[0] };
        assert_eq!(n.killers_after, [Some(last.mv), older], "{}", t.at(id));
        true
    });
}

#[test]
fn history_stays_bounded_and_follows_the_last_results() {
    let mut h = 0i16;
    for sign in [1, -1] {
        for depth in (1..60).cycle().take(5000) {
            let before = h;
            apply_gravity(&mut h, sign * history_bonus(depth));
            assert!((h as i32).abs() <= HISTORY_MAX);
            assert!((h as i32 - before as i32) * sign >= 0);
        }
        assert!(h as i32 * sign > HISTORY_MAX / 2);
    }
    assert!((1..60).all(|d| history_bonus(d) > 0 && history_bonus(d) >= history_bonus(d - 1)));
}

#[test]
fn a_search_result_moves_the_eval_of_like_positions_towards_it() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let idx = CorrIdx::new(&rig.board, None);
        rig.board.side_to_move = rig.board.side_to_move.opposite();
        let other_side = CorrIdx::new(&rig.board, None);
        rig.board.side_to_move = rig.board.side_to_move.opposite();
        let quiet = parse_uci_move(&mut rig.board, "a2a3");
        // (result, bound, effect on an eval of 0): a bound only counts if it
        // contradicts the eval.
        for (result, bound, effect) in [
            (200, Bound::Exact, 1),
            (-200, Bound::Exact, -1),
            (200, Bound::Lower, 1),
            (-200, Bound::Lower, 0),
            (-200, Bound::Upper, -1),
            (200, Bound::Upper, 0),
            (-mated(9), Bound::Exact, 0),
            (mated(9), Bound::Exact, 0),
        ] {
            let Rig { board, engine, .. } = &mut rig;
            engine.corr.clear();
            for _ in 0..500 {
                update_correction(engine, board, &idx, 8, result, quiet, 0, bound);
            }
            let learnt = engine.corr.apply(&idx, 0);
            assert_eq!(learnt.signum(), effect, "result {result}");
            assert!(learnt.abs() < 1000, "unbounded: {learnt}");
            assert_eq!(engine.corr.apply(&other_side, 0), 0, "the other side to move has its own");
        }
        // A capture's gain is not an error of the static eval.
        rig.set("4k3/8/8/3q4/4P3/8/8/4K3 w - - 0 1");
        let takes = parse_uci_move(&mut rig.board, "e4d5");
        let idx = CorrIdx::new(&rig.board, None);
        update_correction(&mut rig.engine, &rig.board, &idx, 8, 900, takes, 0, Bound::Lower);
        assert_eq!(rig.engine.corr.apply(&idx, 0), 0);
    });
}

#[test]
fn the_eval_fades_towards_a_draw_as_the_fifty_move_clock_runs() {
    let p = SearchParams::default();
    let mut board = Board::new();
    for raw in [-900, -30, 30, 900] {
        let mut last = raw;
        for clock in 0..=100 {
            board.halfmove_clock = clock;
            let now = scale_static_eval(&board, raw, &p);
            assert!(now.abs() <= last.abs() && now * raw >= 0, "{raw} at {clock}: {now}");
            assert!(clock > 0 || now == raw);
            last = now;
        }
        assert!(last.abs() < raw.abs());
    }
}

#[test]
fn a_new_game_forgets_everything() {
    big_stack(|| {
        let go = |rig: &mut Rig| {
            handle_go("go depth 7", &mut rig.board, &mut rig.engine);
            (rig.engine.last_search_nodes, LAST_SEARCH_SCORE.get())
        };
        let mut rig = Rig::new(QUIET);
        let fresh = go(&mut rig);
        assert_ne!(go(&mut rig), fresh, "nothing was learnt");
        for _ in 0..3 {
            go(&mut rig);
        }
        rig.set(QUIET);
        assert_eq!(go(&mut rig), fresh);
    });
}

// ---- Root and iterations ---------------------------------------------------

#[test]
fn an_iteration_s_score_lies_inside_its_window() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for (fen, _) in &POSITIONS[..4] {
            for off in [-700, -100, 0, 100, 700] {
                rig.set(fen);
                let mut moves = rig.legal();
                let (score, _, _) = rig.root(4, -INF, INF, &mut moves);
                let mut result = 0;
                let key = rig.key();
                let nodes = record(|| {
                    let Rig { board, engine, search, path, .. } = &mut rig;
                    result = aspiration_search(board, 5, score + off, key, search, engine, &mut moves, path).0;
                });
                // Each pass over the root searches its first move with the whole
                // window, and the window only ever widens.
                let open = || nodes.iter().filter(|n| n.parent.is_none() && !n.cut_node);
                let alpha = open().map(|n| -n.beta).min().unwrap();
                let beta = open().map(|n| -n.alpha).max().unwrap();
                assert!(alpha < result && result < beta, "{result} in ({alpha}, {beta}), {off} off in {fen}");
            }
        }
    });
}

#[test]
fn the_move_played_comes_from_a_finished_iteration() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for (fen, _) in &POSITIONS[..4] {
            for limit in [1, 50, 700, 3000, 11_000] {
                rig.set(fen);
                let played = handle_go(&format!("go nodes {limit}"), &mut rig.board, &mut rig.engine).unwrap();
                assert!(parse_uci_move(&mut rig.board, &played).is_some(), "{played} in {fen}");
                let (depth, score) = (LAST_SEARCH_DEPTH.get(), LAST_SEARCH_SCORE.get());
                if depth > 0 {
                    rig.set(fen);
                    let full = handle_go(&format!("go depth {depth}"), &mut rig.board, &mut rig.engine).unwrap();
                    assert_eq!((played, score), (full, LAST_SEARCH_SCORE.get()), "{limit} nodes in {fen}");
                }
            }
        }
    });
}

// ---- Limits, stopping and threads ------------------------------------------

/// Trees of searches stopped by a node limit at many different places.
fn stopped_trees() -> &'static [Tree] {
    static TREES: OnceLock<Vec<Tree>> = OnceLock::new();
    TREES.get_or_init(|| {
        big_stack(|| {
            let mut rig = Rig::new(QUIET);
            let mut trees = Vec::new();
            for (fen, _) in &POSITIONS[..6] {
                for limit in [301, 807, 1511, 2503] {
                    rig.set(fen);
                    rig.search.node_limit = limit;
                    trees.push(Tree { name: format!("{fen}, {limit} nodes"), nodes: record(|| rig.deepen(30)) });
                }
            }
            trees
        })
    })
}

#[test]
fn a_stopped_node_stores_nothing() {
    let mut cases = 0;
    for t in stopped_trees() {
        for (id, n) in t.nodes.iter().enumerate().filter(|(_, n)| n.stopped) {
            assert!(same_entry(n.entry, n.left), "{}", t.at(id));
            cases += (n.kind == Kind::Main && !n.children.is_empty()) as usize;
        }
    }
    assert!(cases > 0);
}

#[test]
fn a_node_limit_is_exact_and_every_node_is_counted_once() {
    for t in stopped_trees() {
        let limit: usize = t.name.rsplit(' ').nth(1).unwrap().parse().unwrap();
        // The root and a hand-over to quiescence are no new nodes.
        assert_eq!(t.nodes.iter().filter(|n| n.kind != Kind::Root && !n.handoff).count(), limit, "{}", t.name);
    }
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        for limit in [1, 2, 1000, 5000] {
            rig.set(QUIET);
            assert!(handle_go(&format!("go nodes {limit}"), &mut rig.board, &mut rig.engine).is_some());
            assert_eq!(rig.engine.last_search_nodes, limit);
        }
    });
}

#[test]
fn a_search_past_its_deadline_ends_within_one_clock_check() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        rig.search = Search::new(Some(Instant::now()));
        rig.negamax(30, -INF, INF, 1);
        assert!(rig.search.stop);
        // `should_stop` reads the clock every so many nodes; allow for more.
        assert!(rig.search.nodes <= 10_000, "{}", rig.search.nodes);
    });
}

#[test]
fn several_threads_share_one_node_limit_and_play_a_legal_move() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let threads = 4;
        rig.engine.set_threads(threads);
        for limit in [1u64, 30_000] {
            let mv = handle_go(&format!("go nodes {limit}"), &mut rig.board, &mut rig.engine).unwrap();
            assert!(parse_uci_move(&mut rig.board, &mv).is_some());
            let nodes = rig.engine.last_search_nodes;
            // Each thread reports in batches, so each may add a few.
            assert!(nodes >= limit && nodes <= limit + threads as u64 * 10_000, "{nodes} of {limit}");
        }
        // A finished main thread ends the others, however deep they are.
        rig.set("k7/8/3K4/8/8/8/8/7Q w - - 0 1");
        handle_go("go depth 8", &mut rig.board, &mut rig.engine);
        assert!(LAST_SEARCH_SCORE.get() > MATE_NEAR);
        assert_eq!(rig.engine.helpers.len(), threads - 1);
    });
}

#[test]
fn a_helper_thread_ends_when_the_main_thread_has_finished() {
    big_stack(|| {
        let mut rig = Rig::new(QUIET);
        let smp = Arc::new(SmpShared::new(u64::MAX));
        smp.stop.store(true, Ordering::Relaxed);
        let (moves, key) = (rig.legal(), rig.key());
        helper_search(&mut rig.board, &mut rig.engine, rig.path.clone(), moves, 14, key, smp.clone(), 1, false);
        // Threads look at the shared state every so many nodes; allow for more.
        assert!(smp.nodes.load(Ordering::Relaxed) <= 10_000);
    });
}
