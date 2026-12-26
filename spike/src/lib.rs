//! フェーズ3 技術検証用のDSPと計測部品。
pub mod f0;
pub mod limiter;
pub mod measure;
pub mod psola;
pub mod resample;
pub mod safe;
pub mod signal;
pub mod stretch;

pub const SR: usize = 48_000;

/// ピッチとフォルマントを独立に変える処理の共通の形。
pub trait Shifter: Send {
    fn process(&mut self, input: &[f32], out: &mut [f32]);
    /// 処理そのものが持つ遅延(サンプル)
    fn latency(&self) -> usize;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Algo {
    Psola,
    Stretch30,
    Stretch40,
}

impl Algo {
    pub const ALL: [Algo; 3] = [Algo::Psola, Algo::Stretch30, Algo::Stretch40];
    pub fn name(self) -> &'static str {
        match self {
            Algo::Psola => "psola",
            Algo::Stretch30 => "stretch30",
            Algo::Stretch40 => "stretch40",
        }
    }
    pub fn parse(s: &str) -> Option<Algo> {
        Self::ALL.into_iter().find(|a| a.name() == s)
    }
    /// pitch / formant は倍率(1.0で変化なし)
    pub fn build(self, pitch: f32, formant: f32) -> Box<dyn Shifter> {
        let ms = |m: f32| (SR as f32 * m / 1000.0) as usize;
        match self {
            Algo::Psola => Box::new(psola::Psola::new(pitch, formant)),
            Algo::Stretch30 => Box::new(stretch::Stretch::new(ms(30.0), ms(7.5), pitch, formant)),
            Algo::Stretch40 => Box::new(stretch::Stretch::new(ms(40.0), ms(10.0), pitch, formant)),
        }
    }
}

pub fn semitones(s: f32) -> f32 {
    2f32.powf(s / 12.0)
}
