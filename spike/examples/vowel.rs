//! 動作確認用: `vowel out.wav` で合成母音を作り、`vowel -f in.wav` で声の高さを測る
use spike::{f0::F0, signal::*};
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a[0] == "-f" {
        let x: Vec<f32> = hound::WavReader::open(&a[1]).unwrap().samples::<i16>().map(|s| s.unwrap() as f32 / 32768.0).collect();
        let mut f = F0::new();
        let mut v: Vec<f32> = x.iter().filter_map(|s| if f.push(*s) && f.hz > 0.0 { Some(f.hz) } else { None }).collect();
        v.sort_by(|a, b| a.total_cmp(b));
        println!("{}: {:.1}秒 rms {:.3} 有声{:.0}% 高さ {:.1}Hz", a[1], x.len() as f32 / 48e3, rms(&x), v.len() as f32 * 100.0 / (x.len() as f32 / 240.0), v.get(v.len() / 2).unwrap_or(&0.0));
    } else {
        let x = vowel(|t| 120.0 + 2.0 * (t * 6.0).sin(), [700.0, 1200.0, 2600.0], 40.0);
        let mut w = hound::WavWriter::create(&a[0], hound::WavSpec { channels: 1, sample_rate: 48000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).unwrap();
        for s in x { w.write_sample((s * 32767.0) as i16).unwrap(); }
    }
}
