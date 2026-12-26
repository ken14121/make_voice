//! 検証用の合成音と、波形の測定。
use crate::SR;
use std::f32::consts::PI;

/// 声に似せた合成音(声門パルス列+3つの共鳴)。実在の人の声は使わない。
pub fn vowel(f0: impl Fn(f32) -> f32, formants: [f32; 3], secs: f32) -> Vec<f32> {
    let n = (secs * SR as f32) as usize;
    let mut x = vec![0.0f32; n];
    let mut ph = 0.0f32;
    for (i, v) in x.iter_mut().enumerate() {
        ph += f0(i as f32 / SR as f32) / SR as f32;
        if ph >= 1.0 { ph -= 1.0; }
        // なだらかに開いて急に閉じる声門波の微分
        *v = if ph < 0.6 { (PI * ph / 0.6).sin() * 0.3 } else if ph < 0.65 { -1.0 } else { 0.0 };
    }
    let mut out = vec![0.0f32; n];
    for (k, f) in formants.iter().enumerate() {
        let r = (-PI * (60.0 + 40.0 * k as f32) / SR as f32).exp();
        let (a1, a2) = (2.0 * r * (2.0 * PI * f / SR as f32).cos(), -r * r);
        let (mut y1, mut y2) = (0.0f32, 0.0f32);
        for i in 0..n {
            let y = x[i] + a1 * y1 + a2 * y2;
            y2 = y1; y1 = y;
            out[i] += y * (1.0 - r) * [1.0, 0.6, 0.35][k] * 8.0;
        }
    }
    let m = out.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    out.iter_mut().for_each(|v| *v *= 0.5 / m);
    out
}

/// 遅延測定用の音(150Hzの倍音、前後対称の窓)
pub fn burst(ms: usize) -> Vec<f32> {
    let n = SR * ms / 1000;
    (0..n).map(|i| {
        let t = i as f32 / SR as f32;
        let w = 0.5 - 0.5 * (2.0 * PI * i as f32 / n as f32).cos();
        w * 0.12 * (1..=6).map(|h| (2.0 * PI * 150.0 * h as f32 * t).cos()).sum::<f32>()
    }).collect()
}

/// エネルギーの重心(サンプル位置)。波形がにじんでも遅延を測れる。
pub fn centroid(x: &[f32]) -> Option<f64> {
    let peak = x.iter().fold(0.0f32, |a, b| a.max(b.abs()));
    if peak < 1e-3 { return None; }
    let th = peak * 0.1;
    let (mut e, mut m) = (0.0f64, 0.0f64);
    for (i, v) in x.iter().enumerate() {
        if v.abs() < th { continue; }
        let p = (*v as f64).powi(2);
        e += p; m += p * i as f64;
    }
    Some(m / e)
}

/// 周波数 hz の成分の強さ
pub fn tone_level(x: &[f32], hz: f32) -> f32 {
    let (mut re, mut im) = (0.0f64, 0.0f64);
    let n = x.len() as f64;
    for (i, v) in x.iter().enumerate() {
        let w = 0.5 - 0.5 * (2.0 * std::f64::consts::PI * i as f64 / n).cos();
        let p = 2.0 * std::f64::consts::PI * hz as f64 * i as f64 / SR as f64;
        re += *v as f64 * w * p.cos(); im += *v as f64 * w * p.sin();
    }
    ((re * re + im * im).sqrt() / n * 4.0) as f32
}

pub fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len().max(1) as f64).sqrt() as f32
}
