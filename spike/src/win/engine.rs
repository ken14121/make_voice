//! マイク → 変換 → 仮想ケーブル の最小経路と、出力側の録音。
use super::device::*;
use rtrb::{Consumer, Producer, RingBuffer};
use spike::{measure::Tape, resample::Decimator, safe::{Converter, SafeFrame}, signal::*, SR};
use std::{
    sync::{atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::*}, Arc, Mutex},
    thread::JoinHandle,
};
use windows::{core::*, Win32::Media::Audio::*};

/// 入力を何に置き換えるか
#[derive(Clone, Copy, PartialEq)]
pub enum Input { Mic, Bursts { gap: usize, ms: usize }, Sine }

pub struct Cfg { pub mic: Dev, pub outs: Vec<Dev>, pub mode: Mode, pub fill: u32, pub cushion: usize, pub input: Input }

#[derive(Default)]
pub struct Stats {
    pub stop: AtomicBool,
    pub underrun: AtomicU32,
    pub overrun: AtomicU32,
    pub trims: AtomicU32,
    pub trimmed: AtomicU32,
    pub discont: AtomicU32,
    pub blocks: AtomicU64,
    pub dsp_ns: AtomicU64,
    pub dsp_max_ns: AtomicU64,
    pub nsent: AtomicU32,
    /// 合成音の重心がマイク側を通過した時刻
    pub sent: Mutex<Vec<i64>>,
    pub note: Mutex<String>,
}

/// 仮想ケーブルへの入口。変換済みの型だけを受け取る
struct SafeSink { tx: Producer<f32> }
impl SafeSink {
    fn write(&mut self, f: &SafeFrame, over: &AtomicU32) {
        for s in f.samples() { if self.tx.push(*s).is_err() { over.fetch_add(1, Relaxed); break; } }
    }
}

struct Gen { input: Input, n: usize, burst: Vec<f32>, center: f64, ph: f64, prev_wrapped: bool }
impl Gen {
    fn new(input: Input) -> Self {
        let burst = burst(if let Input::Bursts { ms, .. } = input { ms } else { 60 });
        let center = centroid(&burst).unwrap();
        Self { input, n: 0, burst, center, ph: 0.0, prev_wrapped: false }
    }
    /// t0: このブロック先頭の時刻。合成音の重心時刻を sent に積む
    fn fill(&mut self, x: &mut [f32], t0: i64, sent: &mut Vec<i64>) {
        match self.input {
            Input::Mic => {}
            Input::Sine => for v in x {
                *v = 0.3 * self.ph.sin() as f32;
                self.ph = (self.ph + 2.0 * std::f64::consts::PI * SINE_HZ / SR as f64) % (2.0 * std::f64::consts::PI);
            },
            Input::Bursts { gap, .. } => for (i, v) in x.iter_mut().enumerate() {
                let k = self.n % gap;
                *v = self.burst.get(k).copied().unwrap_or(0.0);
                if k == 0 && self.prev_wrapped && sent.len() < sent.capacity() {
                    sent.push(t0 + ((i as f64 + self.center) * 1e7 / SR as f64) as i64);
                }
                self.n += 1;
                self.prev_wrapped = true;
            },
        }
    }
}
pub const SINE_HZ: f64 = 437.0;

pub struct Engine { pub st: Arc<Stats>, th: Vec<JoinHandle<()>> }
impl Engine {
    pub fn start(cfg: Cfg, conv: Converter) -> Result<Engine> {
        let st = Arc::new(Stats::default());
        let mic = Stream::open(&cfg.mic, &cfg.mode)?;
        let mut note = format!("入力 {:.1}ms周期{}", mic.period_ms(), if mic.raw { "・RAW" } else { "" });
        let mut th = vec![];
        let mut sinks = vec![];
        for o in &cfg.outs {
            let s = Stream::open(o, &Mode { raw: false, ..cfg.mode })?;
            note += &format!(" / 出力 {:.1}ms周期", s.period_ms());
            let (tx, rx) = RingBuffer::new(SR / 2);
            sinks.push(SafeSink { tx });
            let (st, fill, cushion) = (st.clone(), cfg.fill, cfg.cushion);
            th.push(std::thread::spawn(move || { if let Err(e) = render(s, rx, fill, cushion, &st) { eprintln!("出力エラー: {e}"); st.stop.store(true, Relaxed); } }));
        }
        *st.note.lock().unwrap() = note;
        let s2 = st.clone();
        let input = cfg.input;
        th.push(std::thread::spawn(move || { if let Err(e) = capture(mic, conv, sinks, input, &s2) { eprintln!("入力エラー: {e}"); s2.stop.store(true, Relaxed); } }));
        Ok(Engine { st, th })
    }
    pub fn stop(self) -> Arc<Stats> {
        self.st.stop.store(true, Relaxed);
        for t in self.th { let _ = t.join(); }
        self.st
    }
}

fn capture(s: Stream, mut conv: Converter, mut sinks: Vec<SafeSink>, input: Input, st: &Stats) -> Result<()> {
    init_com();
    pro_audio();
    let cap: IAudioCaptureClient = unsafe { s.client.GetService()? };
    let mut dec = Decimator::new((s.rate / 48000) as usize);
    let dec_lat = (dec.latency() as f64 * 1e7 / SR as f64) as i64;
    let mut gen = Gen::new(input);
    let mut sent = Vec::with_capacity(4096);
    let mut buf = vec![0.0f32; 9600];
    s.start()?;
    let begin = now();
    let mut warm = false;
    while !st.stop.load(Relaxed) {
        if !s.wait(200) { continue; }
        // 起動直後の1秒は集計から外す
        if !warm && now() - begin > 10_000_000 {
            warm = true;
            st.underrun.store(0, Relaxed); st.overrun.store(0, Relaxed); st.trims.store(0, Relaxed); st.trimmed.store(0, Relaxed); st.discont.store(0, Relaxed);
            st.dsp_ns.store(0, Relaxed); st.dsp_max_ns.store(0, Relaxed); st.blocks.store(0, Relaxed);
        }
        unsafe {
            while cap.GetNextPacketSize()? > 0 {
                let (mut p, mut n, mut fl, mut qpc) = (std::ptr::null_mut(), 0u32, 0u32, 0u64);
                cap.GetBuffer(&mut p, &mut n, &mut fl, None, Some(&mut qpc))?;
                let silent = fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                if fl & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY.0 as u32 != 0 { st.discont.fetch_add(1, Relaxed); }
                let x = std::slice::from_raw_parts(p as *const f32, n as usize * s.ch);
                let mut m = 0;
                for f in x.chunks_exact(s.ch) {
                    let v = if silent { 0.0 } else { f.iter().sum::<f32>() / s.ch as f32 };
                    if let Some(y) = dec.push(v) { if m < buf.len() { buf[m] = y; m += 1; } }
                }
                cap.ReleaseBuffer(n)?;
                // 間引きフィルターの遅延も「アプリの遅延」に含めるため、時刻を戻しておく
                gen.fill(&mut buf[..m], qpc as i64 - dec_lat, &mut sent);
                let t = now();
                let f = conv.process(&buf[..m]);
                let d = ((now() - t) * 100) as u64;
                for k in &mut sinks { k.write(&f, &st.overrun); }
                st.nsent.store(sent.len() as u32, Relaxed);
                st.blocks.fetch_add(1, Relaxed);
                st.dsp_ns.fetch_add(d, Relaxed);
                st.dsp_max_ns.fetch_max(d, Relaxed);
            }
        }
    }
    *st.sent.lock().unwrap() = sent;
    Ok(())
}

fn render(s: Stream, mut rx: Consumer<f32>, fill: u32, cushion: usize, st: &Stats) -> Result<()> {
    init_com();
    pro_audio();
    let r: IAudioRenderClient = unsafe { s.client.GetService()? };
    let target = (s.period * fill).min(s.buffer);
    unsafe { r.GetBuffer(target)?; r.ReleaseBuffer(target, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)?; }
    let mut tmp = vec![0.0f32; SR];
    let (mut run, mut low, mut seen) = (false, usize::MAX, 0usize);
    s.start()?;
    while !st.stop.load(Relaxed) {
        if !s.wait(200) { continue; }
        unsafe {
            let n = target.saturating_sub(s.client.GetCurrentPadding()?) as usize;
            if n == 0 { continue; }
            if !run && rx.slots() >= cushion + n {
                // 始める時点の余分を捨て、待ち合わせの長さをそろえる
                while rx.slots() > cushion + n { let _ = rx.pop(); }
                run = true;
            }
            // 直近0.3秒でずっと余っていた分は遅延になるだけなので、つなぎ目をぼかして捨てる
            let mut drop = 0;
            if seen >= SR * 3 / 10 {
                if low != usize::MAX && low > cushion + 96 {
                    drop = (low - cushion).min(tmp.len() - n).min(rx.slots().saturating_sub(n));
                    st.trims.fetch_add(1, Relaxed);
                    st.trimmed.fetch_add(drop as u32, Relaxed);
                }
                (low, seen) = (usize::MAX, 0);
            }
            let out = std::slice::from_raw_parts_mut(r.GetBuffer(n as u32)? as *mut f32, n * s.ch);
            let mut miss = false;
            for v in &mut tmp[..n + drop] { *v = if run { rx.pop().unwrap_or_else(|_| { miss = true; 0.0 }) } else { 0.0 }; }
            let fade = n.min(240);
            for (i, f) in out.chunks_exact_mut(s.ch).enumerate() {
                let w = if drop == 0 || i >= fade { 1.0 } else { i as f32 / fade as f32 };
                let v = tmp[i + drop] * w + tmp[i] * (1.0 - w);
                for (c, o) in f.iter_mut().enumerate() { *o = if c < 2 { v } else { 0.0 }; }
            }
            r.ReleaseBuffer(n as u32, 0)?;
            low = low.min(rx.slots());
            seen += n;
            if miss { st.underrun.fetch_add(1, Relaxed); }
        }
    }
    Ok(())
}

/// ケーブルだけの遅延を測るため、出力側で直接合成音を作る。silent なら無音を出し続ける(見張り役)
pub struct Direct { pub st: Arc<Stats>, th: JoinHandle<()> }
impl Direct {
    pub fn start(d: &Dev, mode: Mode, gap: usize, silent: bool) -> Result<Self> {
        let s = Stream::open(d, &mode)?;
        let st = Arc::new(Stats::default());
        *st.note.lock().unwrap() = format!("出力 {:.1}ms周期", s.period_ms());
        let s2 = st.clone();
        let th = std::thread::spawn(move || {
            init_com();
            pro_audio();
            let f = || -> Result<()> { unsafe {
                let r: IAudioRenderClient = s.client.GetService()?;
                let mut g = Gen::new(Input::Bursts { gap, ms: 60 });
                let mut sent = Vec::with_capacity(4096);
                let mut b = vec![0.0f32; 9600];
                r.GetBuffer(s.period)?;
                r.ReleaseBuffer(s.period, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)?;
                s.start()?;
                while !s2.stop.load(Relaxed) {
                    if !s.wait(200) { continue; }
                    let n = s.period.saturating_sub(s.client.GetCurrentPadding()?) as usize;
                    if n == 0 { continue; }
                    b[..n].fill(0.0);
                    if !silent { g.fill(&mut b[..n], now(), &mut sent); }
                    let out = std::slice::from_raw_parts_mut(r.GetBuffer(n as u32)? as *mut f32, n * s.ch);
                    for (f, v) in out.chunks_exact_mut(s.ch).zip(&b) { for (c, o) in f.iter_mut().enumerate() { *o = if c < 2 { *v } else { 0.0 }; } }
                    r.ReleaseBuffer(n as u32, 0)?;
                    s2.nsent.store(sent.len() as u32, Relaxed);
                }
                *s2.sent.lock().unwrap() = sent;
                Ok(())
            } };
            if let Err(e) = f() { eprintln!("出力エラー: {e}"); s2.stop.store(true, Relaxed); }
        });
        Ok(Self { st, th })
    }
    pub fn stop(self) -> Arc<Stats> { self.st.stop.store(true, Relaxed); let _ = self.th.join(); self.st }
}

pub struct Recorder { stop: Arc<AtomicBool>, th: JoinHandle<Tape>, pub period_ms: f64 }
impl Recorder {
    pub fn start(d: &Dev, mode: Mode, secs: usize) -> Result<Self> {
        let s = Stream::open(d, &mode)?;
        let period_ms = s.period_ms();
        let stop = Arc::new(AtomicBool::new(false));
        let st = stop.clone();
        let th = std::thread::spawn(move || {
            let mut t = Tape { x: Vec::with_capacity(SR * (secs + 5)), pk: Vec::with_capacity(500 * (secs + 5)) };
            if let Err(e) = rec(s, &st, &mut t) { eprintln!("録音エラー: {e}"); }
            t
        });
        Ok(Self { stop, th, period_ms })
    }
    pub fn stop(self) -> Tape { self.stop.store(true, Relaxed); self.th.join().unwrap() }
}
fn rec(s: Stream, stop: &AtomicBool, t: &mut Tape) -> Result<()> {
    init_com();
    pro_audio();
    let cap: IAudioCaptureClient = unsafe { s.client.GetService()? };
    let mut dec = Decimator::new((s.rate / 48000) as usize);
    let lat = (dec.latency() as f64 * 1e7 / SR as f64) as i64;
    s.start()?;
    while !stop.load(Relaxed) {
        s.wait(100);
        unsafe {
            while cap.GetNextPacketSize()? > 0 {
                let (mut p, mut n, mut fl, mut qpc) = (std::ptr::null_mut(), 0u32, 0u32, 0u64);
                cap.GetBuffer(&mut p, &mut n, &mut fl, None, Some(&mut qpc))?;
                t.pk.push((t.x.len(), qpc as i64 - lat, now()));
                let silent = fl & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0;
                for f in std::slice::from_raw_parts(p as *const f32, n as usize * s.ch).chunks_exact(s.ch) {
                    if let Some(y) = dec.push(if silent { 0.0 } else { f[0] }) { t.x.push(y); }
                }
                cap.ReleaseBuffer(n)?;
            }
        }
    }
    Ok(())
}
