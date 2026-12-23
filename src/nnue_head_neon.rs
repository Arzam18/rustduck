//! NEON kernels of the head that work on bytes (AArch64 with `dotprod`: every
//! Apple Silicon Mac, most ARM servers and phones since 2018). They compute
//! exactly what the scalar twins in `nnue_head.rs` compute; the older i16
//! kernels there stay for CPUs without the dot product.
//!
//! Per 32 lanes (16 pairs) the i16 path took 12 instructions for an add and
//! a subtract, 8 to clamp, 12 for the output sum, 5 for the pair products
//! and 3 for the nonzero mask. Here:
//!
//! - rows of `w / 4` are added with `smlal` by +-4: widen, scale and add in one;
//! - `sqxtun` narrows and clamps to 0..=255 at once, giving `c` as bytes;
//! - `(c c' + 256) >> 9` is the high byte of `c c'` halved with rounding;
//! - the output sum `Σ w c²` is two byte dot products, of the low and of the
//!   high bytes of `c²`. `udot` wants unsigned weights, so they are stored as
//!   `w + 128` (`OutW::b`) and `128 Σ c²`, one more `udot`, is taken off.
//!   CPUs with `i8mm` have `usdot` and need no detour;
//! - three pairwise maxima leave one byte per 4-byte chunk, so one compare
//!   finds the nonzero chunks of 64 inputs.

use super::*;
use std::arch::aarch64::*;

/// `acc += Σ_j a[4l+j] * b[4l+j]` per u32 lane.
#[inline(always)]
unsafe fn udot(mut acc: uint32x4_t, a: uint8x16_t, b: uint8x16_t) -> uint32x4_t {
    // SAFETY: register-only instruction; callers enable dotprod.
    unsafe {
        std::arch::asm!("udot {0:v}.4s, {1:v}.16b, {2:v}.16b", inout(vreg) acc, in(vreg) a, in(vreg) b, options(pure, nomem, nostack, preserves_flags));
    }
    acc
}

/// `acc += Σ_j a[4l+j] * b[4l+j]` per i32 lane, `a` unsigned and `b` signed.
#[inline(always)]
unsafe fn usdot(mut acc: int32x4_t, a: uint8x16_t, b: int8x16_t) -> int32x4_t {
    // SAFETY: register-only instruction; callers enable i8mm.
    unsafe {
        std::arch::asm!("usdot {0:v}.4s, {1:v}.16b, {2:v}.16b", inout(vreg) acc, in(vreg) a, in(vreg) b, options(pure, nomem, nostack, preserves_flags));
    }
    acc
}

/// `sqxtun` + `sqxtun2`: 16 lanes clamped to 0..=255. The empty `asm` hides
/// where the bytes come from: the compiler would else narrow the high half a
/// second time to turn each `umull2` into a `umull`.
#[inline(always)]
unsafe fn clamp16(v: [int16x8_t; 2]) -> uint8x16_t {
    // SAFETY: NEON is baseline; the `asm` is empty.
    unsafe {
        let mut c = vqmovun_high_s16(vqmovun_s16(v[0]), v[1]);
        std::arch::asm!("/* {0:v} */", inout(vreg) c, options(pure, nomem, nostack, preserves_flags));
        c
    }
}

/// The output sum in parts, per half of the lanes. With `MM` (`usdot`):
/// `Σ lo(c²) w` and `Σ hi(c²) w`, as i32. Without: the same with `w + 128`,
/// and `Σ c²` to take the 128 off, as u32. A lane gets at most `H / 8`
/// products below 2^16 in each: exact up to H = 2^18.
struct Sums<const MM: bool>([[uint32x4_t; 3]; 2]);

impl<const MM: bool> Sums<MM> {
    #[inline(always)]
    unsafe fn new() -> Self {
        // SAFETY: NEON is baseline.
        unsafe { Sums([[vdupq_n_u32(0); 3]; 2]) }
    }

    /// 16 activations `c` of half `h`, their weights at `at` in `w`.
    #[inline(always)]
    unsafe fn add(&mut self, h: usize, c: uint8x16_t, w: &OutW, at: usize) {
        // SAFETY: at + 16 <= H, and the caller enables dotprod (`MM`: i8mm).
        unsafe {
            let s0 = vreinterpretq_u8_u16(vmull_u8(vget_low_u8(c), vget_low_u8(c)));
            let s1 = vreinterpretq_u8_u16(vmull_high_u8(c, c));
            let (lo, hi) = (vuzp1q_u8(s0, s1), vuzp2q_u8(s0, s1));
            let s = &mut self.0[h];
            if MM {
                let w = vld1q_s8(w.signed.as_ptr().add(at));
                s[0] = vreinterpretq_u32_s32(usdot(vreinterpretq_s32_u32(s[0]), lo, w));
                s[1] = vreinterpretq_u32_s32(usdot(vreinterpretq_s32_u32(s[1]), hi, w));
            } else {
                let w = vld1q_u8((w.b.as_ptr() as *const u8).add(at));
                s[0] = udot(s[0], lo, w);
                s[1] = udot(s[1], hi, w);
                s[2] = udot(s[2], c, c);
            }
        }
    }

    #[inline(always)]
    unsafe fn total(&self) -> i64 {
        // SAFETY: NEON is baseline.
        let s = |k: usize| unsafe {
            let (a, b) = (self.0[0][k], self.0[1][k]);
            if MM {
                vaddlvq_s32(vreinterpretq_s32_u32(a)) + vaddlvq_s32(vreinterpretq_s32_u32(b))
            } else {
                (vaddlvq_u32(a) + vaddlvq_u32(b)) as i64
            }
        };
        s(0) + 256 * s(1) - if MM { 0 } else { 128 * s(2) }
    }
}

/// `v + 4 b` (`ADD`) or `v - 4 b` on 16 lanes: a row of `w / 4`.
#[inline(always)]
unsafe fn add4<const ADD: bool>(v: [int16x8_t; 2], b: int8x16_t) -> [int16x8_t; 2] {
    // SAFETY: NEON is baseline.
    unsafe {
        let four = vdupq_n_s8(4);
        if ADD {
            [vmlal_s8(v[0], vget_low_s8(b), vget_low_s8(four)), vmlal_high_s8(v[1], b, four)]
        } else {
            [vmlsl_s8(v[0], vget_low_s8(b), vget_low_s8(four)), vmlsl_high_s8(v[1], b, four)]
        }
    }
}

/// `v` plus (`ADD`) or minus lanes `at..at + 16` of the 8-bit row `r`.
#[inline(always)]
unsafe fn add_row<const ADD: bool, T: FtRow>(v: [int16x8_t; 2], r: &T, at: usize) -> [int16x8_t; 2] {
    // SAFETY: at + 16 <= H, and 8-bit rows hold H bytes.
    unsafe {
        let b = vld1q_s8((r as *const T as *const i8).add(at));
        if T::SHL2 {
            add4::<ADD>(v, b)
        } else if ADD {
            [vaddw_s8(v[0], vget_low_s8(b)), vaddw_high_s8(v[1], b)]
        } else {
            [vsubw_s8(v[0], vget_low_s8(b)), vsubw_high_s8(v[1], b)]
        }
    }
}

/// The activation of 16 pairs, `a` holding lanes `at..at + 16` and `b` the
/// lanes `HALF` further: their L1 input bytes; with `DOT` also the output sum.
#[inline(always)]
unsafe fn act16<const DOT: bool, const MM: bool>(s: &mut Sums<MM>, a: [int16x8_t; 2], b: [int16x8_t; 2], w: &OutW, at: usize) -> uint8x16_t {
    // SAFETY: at + 16 <= HALF; the caller enables what `Sums::add` needs.
    unsafe {
        let (a, b) = (clamp16(a), clamp16(b));
        if DOT {
            s.add(0, a, w, at);
            s.add(1, b, w, at + HALF);
        }
        // (ab + 256) >> 9 = ((ab >> 8) + 1) >> 1.
        let lo = vreinterpretq_u8_u16(vmull_u8(vget_low_u8(a), vget_low_u8(b)));
        let hi = vreinterpretq_u8_u16(vmull_high_u8(a, b));
        vrshrq_n_u8::<1>(vuzp2q_u8(lo, hi))
    }
}

/// One byte per 4-byte chunk of the 64 bytes `x`: nonzero if the chunk is.
#[inline(always)]
unsafe fn chunk_bytes(x: [uint8x16_t; 4]) -> uint8x16_t {
    // SAFETY: NEON is baseline.
    unsafe { vpmaxq_u8(vpmaxq_u8(x[0], x[1]), vpmaxq_u8(x[2], x[3])) }
}

/// For each byte, the positions of its set bits packed first, one per byte.
static BIT_LIST: [u64; 256] = {
    let mut t = [0u64; 256];
    let mut m = 0;
    while m < 256 {
        let (mut bit, mut n) = (0, 0);
        while bit < 8 {
            if m >> bit & 1 == 1 {
                t[m] |= bit << (8 * n);
                n += 1;
            }
            bit += 1;
        }
        m += 1;
    }
    t
};

/// The nonzero-chunk list (from entry `n` on) of 16 chunks per vector of `m`
/// (`chunk_bytes`), numbered from `base`: 64 chunks at a time, whose eight
/// parts all know at once where they go, from the running sum of the bit
/// counts that one multiplication gives.
#[inline(always)]
unsafe fn list(m: &[uint8x16_t; HALF / 64], nnz: &mut [u16; NNZ_BUF], mut n: usize, base: usize) -> usize {
    const { assert!(HALF / 64 % 4 == 0) };
    debug_assert!(n + HALF / 4 <= CHUNKS);
    // SAFETY: at most HALF / 4 entries are added to n <= CHUNKS - HALF / 4, and
    // the last store ends at most 8 entries past them: NNZ_BUF = CHUNKS + 8.
    unsafe {
        let bits = vreinterpretq_u8_u64(vdupq_n_u64(0x8040_2010_0804_0201));
        let (mut from, eight) = (vdupq_n_u16(base as u16), vdupq_n_u16(8));
        let to = nnz.as_mut_ptr();
        for m in m.chunks_exact(4) {
            let b = |k: usize| vandq_u8(vtstq_u8(m[k], m[k]), bits);
            let v = vpaddq_u8(vpaddq_u8(b(0), b(1)), vpaddq_u8(b(2), b(3)));
            let v = vpaddq_u8(v, v);
            let mask = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(v));
            let count = vgetq_lane_u64::<0>(vreinterpretq_u64_u8(vcntq_u8(v)));
            // Byte k: the entries of parts 0..=k, at most 64.
            let ends = count.wrapping_mul(0x0101_0101_0101_0101);
            let starts = ends << 8;
            macro_rules! part {
                ($($k:literal)*) => {$(
                    let l = vcreate_u8(BIT_LIST[(mask >> (8 * $k)) as usize & 0xFF]);
                    vst1q_u16(to.add(n + ((starts >> (8 * $k)) as usize & 0xFF)), vaddw_u8(from, l));
                    from = vaddq_u16(from, eight);
                )*};
            }
            part!(0 1 2 3 4 5 6 7);
            n += (ends >> 56) as usize;
        }
        n
    }
}

/// A kernel's body compiled twice: `$name` for CPUs with `dotprod` (M1) and
/// `$mm` for those with `i8mm` too (M2 and later).
///
/// # Safety
/// The kernels need those CPU features.
macro_rules! flavours {
    ($name:ident, $mm:ident, $body:ident, [$($c:ident: $ct:ty),*], ($($a:ident: $t:ty),*)) => {
        #[allow(clippy::too_many_arguments)]
        #[inline(never)]
        #[target_feature(enable = "dotprod")]
        pub(super) unsafe fn $name<$(const $c: $ct,)* T: FtRow>($($a: $t),*) -> (i64, usize) {
            // SAFETY: passed on to the caller.
            unsafe { $body::<false, $($c,)* T>($($a),*) }
        }
        #[allow(clippy::too_many_arguments)]
        #[inline(never)]
        #[target_feature(enable = "dotprod,i8mm")]
        pub(super) unsafe fn $mm<$(const $c: $ct,)* T: FtRow>($($a: $t),*) -> (i64, usize) {
            // SAFETY: passed on to the caller.
            unsafe { $body::<true, $($c,)* T>($($a),*) }
        }
    };
}
flavours!(update_pw, update_pw_mm, update_body, [DOT: bool, NA: usize, NS: usize],
    (out: &mut [i16; H], src: &[i16; H], adds: &[&T], subs: &[&T], w: &OutW, x: &mut [u8], base: usize, nnz: &mut [u16; NNZ_BUF], n: usize));
flavours!(refresh_pw, refresh_pw_mm, refresh_body, [DOT: bool, ACT: bool],
    (acc: &mut [i16; H], out: &mut [i16; H], adds: &[&T], subs: &[&T], w: &OutW, x: &mut [u8], base: usize, nnz: &mut [u16; NNZ_BUF], n: usize));

/// `scalar::update_pw_t` for 8-bit rows (not `I10`), `NA` added and `NS`
/// subtracted.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
unsafe fn update_body<const MM: bool, const DOT: bool, const NA: usize, const NS: usize, T: FtRow>(
    out: &mut [i16; H],
    src: &[i16; H],
    adds: &[&T],
    subs: &[&T],
    w: &OutW,
    x: &mut [u8],
    base: usize,
    nnz: &mut [u16; NNZ_BUF],
    n: usize,
) -> (i64, usize) {
    assert!(T::NARROW && !T::LO2 && T::PAIR == 0 && HALF % 64 == 0);
    assert!(x.len() == HALF);
    let (adds, subs): (&[&T; NA], &[&T; NS]) = (adds.try_into().unwrap(), subs.try_into().unwrap());
    let (o, sp) = (out.as_mut_ptr(), src.as_ptr());
    // SAFETY: every lane offset is <= H - 16, every byte offset <= HALF - 16.
    unsafe {
        let mut s = Sums::<MM>::new();
        let mut m = [vdupq_n_u8(0); HALF / 64];
        for (j, m) in m.iter_mut().enumerate() {
            // Macros: closures called this often are not inlined, and as
            // a loop over the four groups `xs` went through the stack.
            macro_rules! run {
                ($at:expr) => {{
                    let mut v = [vld1q_s16(sp.add($at)), vld1q_s16(sp.add($at + 8))];
                    for r in adds {
                        v = add_row::<true, T>(v, r, $at);
                    }
                    for r in subs {
                        v = add_row::<false, T>(v, r, $at);
                    }
                    vst1q_s16(o.add($at), v[0]);
                    vst1q_s16(o.add($at + 8), v[1]);
                    v
                }};
            }
            macro_rules! pairs {
                ($at:expr) => {{
                    let at = $at;
                    let (a, b) = (run!(at), run!(at + HALF));
                    let v = act16::<DOT, MM>(&mut s, a, b, w, at);
                    vst1q_u8(x.as_mut_ptr().add(at), v);
                    v
                }};
            }
            let i = 64 * j;
            *m = chunk_bytes([pairs!(i), pairs!(i + 16), pairs!(i + 32), pairs!(i + 48)]);
        }
        (if DOT { s.total() } else { 0 }, list(&m, nnz, n, base))
    }
}

/// A finny-table refresh in one pass over the lanes: `acc += Σ adds - Σ subs`
/// in place, the result also to `out`, and with `ACT` the L1 input, the
/// nonzero-chunk list and (`DOT`) the output sum of the result, as
/// `update_pw` gives them. Any number of 8-bit rows.
#[allow(clippy::too_many_arguments)]
#[inline(always)]
unsafe fn refresh_body<const MM: bool, const DOT: bool, const ACT: bool, T: FtRow>(
    acc: &mut [i16; H],
    out: &mut [i16; H],
    adds: &[&T],
    subs: &[&T],
    w: &OutW,
    x: &mut [u8],
    base: usize,
    nnz: &mut [u16; NNZ_BUF],
    n: usize,
) -> (i64, usize) {
    assert!(T::NARROW && !T::LO2 && T::PAIR == 0 && HALF % 64 == 0);
    assert!(!ACT || x.len() == HALF);
    let (acc, out) = (acc.as_mut_ptr(), out.as_mut_ptr());
    // SAFETY: every lane offset is <= H - 16, every byte offset <= HALF - 16.
    unsafe {
        let mut s = Sums::<MM>::new();
        let mut m = [vdupq_n_u8(0); HALF / 64];
        for (j, m) in m.iter_mut().enumerate() {
            // 128 lanes per walk over the rows: 16 sums fit the registers.
            let i = 64 * j;
            let at = [i, i + 16, i + 32, i + 48, i + HALF, i + HALF + 16, i + HALF + 32, i + HALF + 48];
            macro_rules! each {
                ($k:ident => $e:expr) => {
                    [{ let $k = 0; $e }, { let $k = 1; $e }, { let $k = 2; $e }, { let $k = 3; $e },
                     { let $k = 4; $e }, { let $k = 5; $e }, { let $k = 6; $e }, { let $k = 7; $e }]
                };
            }
            let mut v = each!(k => [vld1q_s16(acc.add(at[k])), vld1q_s16(acc.add(at[k] + 8))]);
            for r in adds {
                v = each!(k => add_row::<true, T>(v[k], r, at[k]));
            }
            for r in subs {
                v = each!(k => add_row::<false, T>(v[k], r, at[k]));
            }
            each!(k => {
                vst1q_s16(acc.add(at[k]), v[k][0]);
                vst1q_s16(acc.add(at[k] + 8), v[k][1]);
                vst1q_s16(out.add(at[k]), v[k][0]);
                vst1q_s16(out.add(at[k] + 8), v[k][1]);
            });
            if ACT {
                macro_rules! pairs {
                    ($g:expr) => {{
                        let b = act16::<DOT, MM>(&mut s, v[$g], v[$g + 4], w, at[$g]);
                        vst1q_u8(x.as_mut_ptr().add(at[$g]), b);
                        b
                    }};
                }
                *m = chunk_bytes([pairs!(0), pairs!(1), pairs!(2), pairs!(3)]);
            }
        }
        (if ACT && DOT { s.total() } else { 0 }, if ACT { list(&m, nnz, n, base) } else { n })
    }
}
