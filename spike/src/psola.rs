//! 声に特化した TD-PSOLA 方式のピッチ・フォルマント変換(自作)。
//! 1周期ぶんずつ波形を切り出し、間隔を変えて重ねることで高さを、
//! 切り出した波形の伸び縮みでフォルマントを変える。
use crate::{f0::{F0, MIN_F0}, Shifter, SR};
use std::f64::consts::PI;

const RING: usize = 1 << 14;
const MASK: u64 = RING as u64 - 1;
const CHUNK: usize = 48;
const MARKS: usize = 32;
const GRAINS: usize = 32;
const PMAX: f64 = SR as f64 / MIN_F0 as f64;
/// 無声区間で使う見かけの周期(5ms)
const PUNV: f64 = SR as f64 / 200.0;

#[derive(Clone, Copy, Default)]
struct Mark { pos: f64, period: f64, voiced: bool }

#[derive(Clone, Copy, Default)]
struct Grain { on: bool, out: f64, src: f64, half: f64, gain: f32 }

pub struct Psola {
    pitch: f64,
    formant: f64,
    delay: usize,
    ring: Box<[f32; RING]>,
    written: u64,
    f0: F0,
    marks: [Mark; MARKS],
    nmarks: u64,
    grains: [Grain; GRAINS],
    next: f64,
}

impl Psola {
    pub fn new(pitch: f32, formant: f32) -> Self {
        let start = RING as u64;
        let mut marks = [Mark::default(); MARKS];
        marks[0] = Mark { pos: start as f64 - PMAX * 2.0, period: PUNV, voiced: false };
        Self {
            pitch: pitch as f64,
            formant: formant as f64,
            delay: (1.5 * PMAX) as usize,
            ring: vec![0.0; RING].into_boxed_slice().try_into().unwrap(),
            written: start,
            f0: F0::new(),
            marks,
            nmarks: 1,
            grains: [Grain::default(); GRAINS],
            next: start as f64 - PMAX * 2.0,
        }
    }

    #[inline]
    fn at(&self, i: i64) -> f32 {
        self.ring[(i as u64 & MASK) as usize]
    }

    #[inline]
    fn interp(&self, p: f64) -> f32 {
        let p = p.min(self.written as f64 - 3.0);
        let i = p.floor();
        let t = (p - i) as f32;
        let i = i as i64;
        let (a, b, c, d) = (self.at(i - 1), self.at(i), self.at(i + 1), self.at(i + 2));
        let (c1, c2, c3) = (0.5 * (c - a), a - 2.5 * b + 2.0 * c - 0.5 * d, 0.5 * (d - a) + 1.5 * (b - c));
        ((c3 * t + c2) * t + c1) * t + b
    }

    fn last(&self) -> Mark {
        self.marks[((self.nmarks - 1) % MARKS as u64) as usize]
    }

    fn add_marks(&mut self) {
        loop {
            let last = self.last();
            let voiced = self.f0.hz > 0.0;
            let p = if voiced { SR as f64 / self.f0.hz as f64 } else { PUNV };
            let guess = last.pos + p;
            let reach = if voiced { p * 0.75 } else { 2.0 };
            if guess + reach > self.written as f64 {
                return;
            }
            let pos = if !voiced {
                guess
            } else if !last.voiced {
                // 有声の始まり:最も強い山に合わせる
                let r = (p * 0.5) as i64;
                let g = guess as i64;
                let mut best = (g, -1.0f32);
                for i in g - r..=g + r {
                    let v = self.at(i).abs();
                    if v > best.1 { best = (i, v); }
                }
                best.0 as f64
            } else {
                // 直前の周期と最も似る位置を探す
                let h = (p * 0.5) as i64;
                let r = (p * 0.2) as i64;
                let (g, l) = (guess.round() as i64, last.pos.round() as i64);
                let score = |c: i64| {
                    let (mut xy, mut yy) = (0.0f32, 1e-9f32);
                    let mut k = -h;
                    while k <= h {
                        let y = self.at(c + k);
                        xy += self.at(l + k) * y;
                        yy += y * y;
                        k += 3;
                    }
                    xy / yy.sqrt()
                };
                let mut best = (g, f32::MIN);
                let mut c = g - r;
                while c <= g + r {
                    let s = score(c);
                    if s > best.1 { best = (c, s); }
                    c += 3;
                }
                for c in best.0 - 2..=best.0 + 2 {
                    let s = score(c);
                    if s > best.1 { best = (c, s); }
                }
                best.0 as f64
            };
            self.marks[(self.nmarks % MARKS as u64) as usize] = Mark { pos, period: p, voiced };
            self.nmarks += 1;
        }
    }

    fn nearest(&self, s: f64) -> Mark {
        let n = self.nmarks.min(MARKS as u64);
        let mut best = self.last();
        for k in 0..n {
            let m = self.marks[((self.nmarks - 1 - k) % MARKS as u64) as usize];
            if (m.pos - s).abs() <= (best.pos - s).abs() { best = m; } else { break; }
        }
        best
    }

    fn chunk(&mut self, input: &[f32], out: &mut [f32]) {
        for &x in input {
            self.ring[(self.written & MASK) as usize] = x;
            self.written += 1;
            self.f0.push(x);
        }
        self.add_marks();
        let end = (self.written - self.delay as u64) as f64;
        let start = end - input.len() as f64;
        loop {
            let m = self.nearest(self.next);
            let half = m.period / self.formant;
            if self.next - half >= end { break; }
            let step = if m.voiced { m.period / self.pitch } else { m.period };
            if let Some(g) = self.grains.iter_mut().find(|g| !g.on) {
                *g = Grain { on: true, out: self.next, src: m.pos, half, gain: (step / half).min(1.0) as f32 };
            }
            self.next += step;
        }
        out.fill(0.0);
        for gi in 0..GRAINS {
            let g = self.grains[gi];
            if !g.on { continue; }
            let from = (g.out - g.half - start).max(0.0).ceil() as usize;
            let to = ((g.out + g.half - start).max(0.0) as usize).min(out.len());
            for (i, o) in out.iter_mut().enumerate().take(to).skip(from) {
                let tau = start + i as f64 - g.out;
                let w = 0.5 + 0.5 * (PI * tau / g.half).cos();
                *o += g.gain * w as f32 * self.interp(g.src + self.formant * tau);
            }
            if g.out + g.half <= end { self.grains[gi].on = false; }
        }
    }
}

impl Shifter for Psola {
    fn process(&mut self, input: &[f32], out: &mut [f32]) {
        for (i, o) in input.chunks(CHUNK).zip(out.chunks_mut(CHUNK)) {
            self.chunk(i, o);
        }
    }
    fn latency(&self) -> usize {
        self.delay
    }
}
