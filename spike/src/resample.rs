//! 48kHzの整数倍(96/192kHz)から48kHzへの間引き。
pub struct Decimator { m: usize, h: Vec<f32>, z: Vec<f32>, phase: usize }
impl Decimator {
    pub fn new(m: usize) -> Self {
        assert!((1..=4).contains(&m));
        let n = if m == 1 { 1 } else { 32 * m + 1 };
        let c = (n - 1) as f32 / 2.0;
        let fc = 0.45 / m as f32; // 21.6kHz
        let mut h: Vec<f32> = (0..n).map(|i| {
            if n == 1 { return 1.0; }
            let t = i as f32 - c;
            let pi = std::f32::consts::PI;
            let s = if t == 0.0 { 2.0 * fc } else { (2.0 * pi * fc * t).sin() / (pi * t) };
            let w = i as f32 / (n - 1) as f32 * 2.0 * pi;
            s * (0.42 - 0.5 * w.cos() + 0.08 * (2.0 * w).cos())
        }).collect();
        let g: f32 = h.iter().sum();
        h.iter_mut().for_each(|v| *v /= g);
        Self { m, z: vec![0.0; n], h, phase: 0 }
    }
    /// 出力側(48kHz)のサンプル数で表した遅延
    pub fn latency(&self) -> f32 { (self.h.len() - 1) as f32 / 2.0 / self.m as f32 }
    #[inline]
    pub fn push(&mut self, x: f32) -> Option<f32> {
        if self.m == 1 { return Some(x); }
        self.z.copy_within(1.., 0);
        *self.z.last_mut().unwrap() = x;
        self.phase += 1;
        if self.phase < self.m { return None; }
        self.phase = 0;
        Some(self.z.iter().zip(&self.h).map(|(a, b)| a * b).sum())
    }
}
