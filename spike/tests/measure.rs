use spike::{measure::*, signal::*, *};

/// 既知の遅延で届いた録音を作り、測定値と比べる
fn simulate(delay_ms: f64, algo: Option<Algo>, gap: usize) -> (f64, f64, usize, usize) {
    let n = 40;
    let b = burst(60);
    let c = centroid(&b).unwrap();
    let mut x = vec![0.0f32; gap * (n + 2)];
    let mut sent = vec![];
    let base = 5_000_000_000i64;
    for k in 0..n {
        x[k * gap..k * gap + b.len()].copy_from_slice(&b);
        sent.push(base + ((k * gap) as f64 + c) as i64 * 10_000_000 / SR as i64);
    }
    if let Some(a) = algo {
        let mut s = a.build(semitones(3.0), 1.0);
        let mut y = vec![0.0; x.len()];
        for (i, o) in x.chunks(480).zip(y.chunks_mut(480)) { s.process(i, o); }
        x = y;
    }
    // 録音は送信の100ms前に始まり、10msごとに、最後のサンプルの直後に届く
    let lead = SR / 10;
    let mut t = Tape { x: vec![0.0; lead + (delay_ms * SR as f64 / 1e3) as usize], pk: vec![] };
    t.x.extend(x);
    let tick = |i: usize| i as i64 * 10_000_000 / SR as i64;
    for i in (0..t.x.len()).step_by(480) {
        let q = base - tick(lead) + tick(i);
        t.pk.push((i, q, q + 100_000));
    }
    let (d, a) = delays(&t, &sent[2..], gap, 60);
    let med = |mut v: Vec<f64>| { v.sort_by(|a, b| a.total_cmp(b)); v[v.len() / 2] };
    let m = d.len();
    (med(d), med(a), m, n - 2)
}

#[test]
fn known_delay_is_recovered() {
    for delay in [0.0, 12.0, 48.0, 74.0, 128.0, 190.0, 380.0] {
        for (al, extra) in [(None, 0.0), (Some(Algo::Psola), 19.4), (Some(Algo::Stretch30), 25.9), (Some(Algo::Stretch40), 39.0)] {
            let (d, a, n, want) = simulate(delay, al, SR / 2);
            println!("与えた遅延 {delay:5.1} + {:?} {extra:4.1} -> 機器時刻 {d:6.1} 受取 {a:6.1} ({n}/{want}回)", al.map(|a| a.name()));
            assert!((d - delay - extra).abs() < 2.0);
            assert!(a >= d - 0.1 && a <= d + 10.1);
            assert!(n >= want - 1);
        }
    }
}
