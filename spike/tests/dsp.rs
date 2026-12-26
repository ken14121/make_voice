use spike::{f0::F0, limiter::Limiter, resample::Decimator, safe::*, signal::*, *};
use std::time::Instant;

fn run(a: Algo, p: f32, f: f32, x: &[f32], block: usize) -> Vec<f32> {
    let mut s = a.build(p, f);
    let mut y = vec![0.0; x.len()];
    for (i, o) in x.chunks(block).zip(y.chunks_mut(block)) { s.process(i, o); }
    y
}
fn f0_of(x: &[f32]) -> f32 {
    let mut f = F0::new();
    let mut v = vec![];
    for (i, s) in x.iter().enumerate() { if f.push(*s) && i > SR / 2 && f.hz > 0.0 { v.push(f.hz); } }
    if v.is_empty() { return 0.0; }
    v.sort_by(|a, b| a.total_cmp(b));
    v[v.len() / 2]
}
/// 倍音の強さから、包絡の重心(200〜1800Hz)を求める
fn envelope_center(x: &[f32], f0: f32) -> f32 {
    let x = &x[SR / 2..SR * 3 / 2];
    let (mut a, mut b) = (0.0, 0.0);
    let mut h = 1.0;
    while h * f0 < 1800.0 {
        if h * f0 > 200.0 { let l = tone_level(x, h * f0).powi(2); a += l * h * f0; b += l; }
        h += 1.0;
    }
    a / b
}

#[test]
fn f0_accuracy() {
    for hz in [85.0, 110.0, 150.0, 220.0, 330.0, 440.0] {
        let e = f0_of(&vowel(|_| hz, [700.0, 1200.0, 2600.0], 1.5));
        println!("f0 {hz} -> {e}");
        assert!((e / hz - 1.0).abs() < 0.02);
    }
}

#[test]
fn pitch_and_formant_are_independent() {
    let hz = 120.0;
    let x = vowel(|_| hz, [700.0, 1200.0, 2600.0], 2.0);
    let base = envelope_center(&x, hz);
    for a in Algo::ALL {
        for (ps, fs) in [(-4.0, 0.0), (5.0, 0.0), (12.0, 0.0), (0.0, 3.0), (0.0, -3.0), (7.0, 3.0)] {
            let y = run(a, semitones(ps), semitones(fs), &x, 480);
            let want = hz * semitones(ps);
            let got = f0_of(&y[SR / 4..]);
            let env = envelope_center(&y, want) / base;
            println!("{:9} pitch{ps:+} formant{fs:+}: f0 {got:.1}/{want:.1}  formant x{env:.2} (want x{:.2})  rms {:.2}", a.name(), semitones(fs), rms(&y[SR/2..]) / rms(&x[SR/2..]));
        }
    }
}

#[test]
fn psola_pitch_is_correct() {
    for hz in [90.0, 120.0, 200.0, 300.0] {
        let x = vowel(|_| hz, [700.0, 1200.0, 2600.0], 1.5);
        for ps in [-5.0, -3.0, 3.0, 5.0] {
            let want = hz * semitones(ps);
            if want < 76.0 || want > 480.0 { continue; }
            let got = f0_of(&run(Algo::Psola, semitones(ps), 1.0, &x, 480)[SR / 4..]);
            assert!((got / want - 1.0).abs() < 0.03, "{hz} {ps} {got} {want}");
        }
    }
}

#[test]
fn measured_latency_matches_reported() {
    let b = burst(60);
    let mut x = vec![0.0; SR];
    x[9600..9600 + b.len()].copy_from_slice(&b);
    for a in Algo::ALL {
        let y = run(a, semitones(3.0), 1.0, &x, 480);
        let d = centroid(&y).unwrap() - centroid(&x).unwrap();
        let rep = a.build(1.2, 1.0).latency() as f64;
        println!("{:9} latency measured {:.1}ms reported {:.1}ms", a.name(), d / 48.0, rep / 48.0);
        assert!((d - rep).abs() < 48.0 * 6.0);
    }
}

#[test]
fn block_size_does_not_change_psola() {
    let x = vowel(|t| 110.0 + 30.0 * t, [600.0, 1100.0, 2500.0], 1.0);
    let a = run(Algo::Psola, 1.3, 1.1, &x, 480);
    let b = run(Algo::Psola, 1.3, 1.1, &x, 144);
    assert_eq!(a, b);
}

#[test]
fn stable_on_odd_input() {
    for a in Algo::ALL {
        let mut x = vec![0.0f32; SR];
        for (i, v) in x.iter_mut().enumerate() {
            *v = match i / 4800 { 0 | 1 => 0.0, 2 => 1.0, 3 => if i % 2 == 0 { 1.0 } else { -1.0 }, 4 => ((i * 7919) % 1000) as f32 / 500.0 - 1.0, _ => 0.0 };
        }
        let mut c = Converter::voice(a, 1.3, 1.1).unwrap();
        for b in x.chunks(480) { for v in c.process(b).samples() { assert!(v.is_finite() && v.abs() <= 0.892); } }
        // 入力が無音に戻れば、出力も無音に戻る
        assert!(rms(c.process(&[0.0; 480]).samples()) < 1e-4, "{}", a.name());
    }
}

#[test]
fn unconverted_voice_is_refused() {
    assert!(Converter::voice(Algo::Psola, 1.0, 1.0).is_err());
    assert!(Converter::voice(Algo::Psola, semitones(0.2), 1.0).is_err());
    assert!(Converter::voice(Algo::Psola, f32::NAN, 1.0).is_err());
    assert!(Converter::voice(Algo::Psola, semitones(3.0), 1.0).is_ok());
}

#[test]
fn limiter_and_decimator() {
    let mut l = Limiter::new(-1.0);
    let mut x: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.05).sin() * if i > 2000 { 4.0 } else { 0.5 }).collect();
    l.process(&mut x);
    assert!(x.iter().all(|v| v.abs() <= 0.8913));
    let mut d = Decimator::new(2);
    let tone = |hz: f32| (0..19200).map(move |i| (2.0 * std::f32::consts::PI * hz * i as f32 / 96000.0).sin());
    let y: Vec<f32> = tone(1000.0).filter_map(|v| d.push(v)).collect();
    assert!((rms(&y[1000..]) - 0.707).abs() < 0.01);
    let y: Vec<f32> = tone(30000.0).filter_map(|v| d.push(v)).collect();
    assert!(rms(&y[1000..]) < 0.001);
}

#[test]
fn speed() {
    let x = vowel(|t| 90.0 + 40.0 * (t * 3.0).sin(), [700.0, 1200.0, 2600.0], 10.0);
    for a in Algo::ALL {
        let mut c = Converter::voice(a, 1.3, 1.1).unwrap();
        let (mut mx, mut sum, mut n) = (0.0f64, 0.0, 0);
        for b in x.chunks(480) {
            let t = Instant::now();
            c.process(b);
            let e = t.elapsed().as_secs_f64() * 1e3;
            mx = mx.max(e); sum += e; n += 1;
        }
        println!("{:9} per 10ms: avg {:.3}ms max {:.3}ms", a.name(), sum / n as f64, mx);
    }
}
