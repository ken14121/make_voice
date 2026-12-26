//! 声の高さの推定。12kHzに落とした信号の正規化相互相関(YIN系の考え方)を使う。
use crate::SR;

const DEC: usize = 4;
const FS: f32 = (SR / DEC) as f32;
pub const MIN_F0: f32 = 75.0;
pub const MAX_F0: f32 = 500.0;
const LMAX: usize = (FS / MIN_F0) as usize; // 160
const LMIN: usize = (FS / MAX_F0) as usize; // 24
const WIN: usize = 160;
const HIST: usize = WIN + LMAX + 2;
const HOP: usize = 60; // 5ms

pub struct F0 {
    lp: [[f32; 2]; 2],
    c: [f32; 5],
    phase: usize,
    hist: [f32; HIST],
    since: usize,
    nc: [f32; LMAX + 2],
    /// 0.0 は無声
    pub hz: f32,
}

impl Default for F0 {
    fn default() -> Self {
        Self::new()
    }
}

impl F0 {
    pub fn new() -> Self {
        // 1kHzの2次ローパスを2段
        let w = 2.0 * std::f32::consts::PI * 1000.0 / SR as f32;
        let (s, c) = w.sin_cos();
        let a = s / 1.4142;
        let a0 = 1.0 + a;
        let b = (1.0 - c) / 2.0 / a0;
        Self {
            lp: [[0.0; 2]; 2],
            c: [b, 2.0 * b, b, -2.0 * c / a0, (1.0 - a) / a0],
            phase: 0,
            hist: [0.0; HIST],
            since: 0,
            nc: [0.0; LMAX + 2],
            hz: 0.0,
        }
    }

    /// 1サンプル入れる。推定を更新したら true。
    #[inline]
    pub fn push(&mut self, x: f32) -> bool {
        let mut v = x;
        for z in &mut self.lp {
            let y = self.c[0] * v + z[0];
            z[0] = self.c[1] * v - self.c[3] * y + z[1];
            z[1] = self.c[2] * v - self.c[4] * y;
            v = y;
        }
        self.phase += 1;
        if self.phase < DEC {
            return false;
        }
        self.phase = 0;
        self.hist.copy_within(1.., 0);
        self.hist[HIST - 1] = v;
        self.since += 1;
        if self.since < HOP {
            return false;
        }
        self.since = 0;
        self.estimate();
        true
    }

    fn estimate(&mut self) {
        let cur = &self.hist[HIST - WIN..];
        let e0: f32 = cur.iter().map(|v| v * v).sum();
        if e0 / (WIN as f32) < 1e-6 {
            self.hz = 0.0;
            return;
        }
        let mut best = 0.0f32;
        for l in LMIN - 1..=LMAX + 1 {
            let past = &self.hist[HIST - WIN - l..HIST - l];
            let (mut xy, mut yy) = (0.0f32, 1e-12f32);
            for (a, b) in cur.iter().zip(past) {
                xy += a * b;
                yy += b * b;
            }
            let v = xy / (e0 * yy).sqrt();
            self.nc[l] = v;
            if (LMIN..=LMAX).contains(&l) {
                best = best.max(v);
            }
        }
        let gate = if self.hz > 0.0 { 0.45 } else { 0.6 };
        if best < gate {
            self.hz = 0.0;
            return;
        }
        // 倍の周期を選ばないよう、十分高い山のうち最も短い周期を選ぶ
        for l in LMIN..=LMAX {
            let (a, b, c) = (self.nc[l - 1], self.nc[l], self.nc[l + 1]);
            if b >= 0.88 * best && b >= a && b >= c {
                let d = a - 2.0 * b + c;
                let off = if d.abs() > 1e-9 { 0.5 * (a - c) / d } else { 0.0 };
                self.hz = FS / (l as f32 + off.clamp(-0.5, 0.5));
                return;
            }
        }
        self.hz = 0.0;
    }
}
