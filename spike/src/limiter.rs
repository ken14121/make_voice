//! 先読み2msのリミッター。出力は必ず上限以下になる。
const L: usize = 96;
pub struct Limiter { ceil: f32, delay: [f32; L], gain: [f32; L], min: [f32; L], i: usize }
impl Limiter {
    pub const LATENCY: usize = L - 1;
    pub fn new(ceil_db: f32) -> Self {
        Self { ceil: 10f32.powf(ceil_db / 20.0), delay: [0.0; L], gain: [1.0; L], min: [1.0; L], i: 0 }
    }
    pub fn process(&mut self, buf: &mut [f32]) {
        for s in buf {
            let x = if s.is_finite() { *s } else { 0.0 };
            self.gain[self.i] = if x.abs() > self.ceil { self.ceil / x.abs() } else { 1.0 };
            self.min[self.i] = self.gain.iter().copied().fold(1.0, f32::min);
            let g = self.min.iter().sum::<f32>() / L as f32;
            self.delay[self.i] = x;
            self.i = (self.i + 1) % L;
            *s = (self.delay[self.i] * g).clamp(-self.ceil, self.ceil);
        }
    }
}
