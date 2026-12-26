//! 「出してよい音」を型で分ける仕組みの検証。
//! 仮想マイクへの書き込みは SafeFrame だけを受け取る。SafeFrame はこのモジュールの外では作れない。
use crate::{limiter::Limiter, Algo, Shifter};

pub struct SafeFrame<'a>(&'a [f32]);
impl SafeFrame<'_> {
    pub fn samples(&self) -> &[f32] { self.0 }
}

pub enum Source {
    /// マイクの声。変換器を通したものだけが SafeFrame になる
    Voice(Box<dyn Shifter>),
    /// 検証用の合成音。人の声ではないので、変換なしでも出してよい
    TestTone,
}

pub struct Converter { src: Source, lim: Limiter, buf: Vec<f32> }

#[derive(Debug, PartialEq, Eq)]
pub struct NotConverted;

impl Converter {
    /// ピッチもフォルマントも実質変わらない設定は、地声が出るため拒否する
    pub fn voice(algo: Algo, pitch: f32, formant: f32) -> Result<Self, NotConverted> {
        let changed = |r: f32| r.is_finite() && r > 0.0 && (12.0 * r.log2()).abs() >= 0.5;
        if !changed(pitch) && !changed(formant) { return Err(NotConverted); }
        Ok(Self::with(Source::Voice(algo.build(pitch, formant))))
    }
    pub fn with(src: Source) -> Self {
        Self { src, lim: Limiter::new(-1.0), buf: vec![0.0; 9600] }
    }
    pub fn process(&mut self, input: &[f32]) -> SafeFrame<'_> {
        let n = input.len().min(self.buf.len());
        let out = &mut self.buf[..n];
        match &mut self.src {
            Source::Voice(s) => s.process(&input[..n], out),
            Source::TestTone => out.copy_from_slice(&input[..n]),
        }
        self.lim.process(out);
        SafeFrame(out)
    }
}
