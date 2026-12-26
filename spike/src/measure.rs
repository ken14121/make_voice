//! 録音と時刻から遅延を求める計算。音声機器がなくても検証できるように分けてある。
use crate::{signal::centroid, SR};

/// 仮想ケーブルの出口などを録音したもの
pub struct Tape { pub x: Vec<f32>, pub pk: Vec<(usize, i64, i64)> }
impl Tape {
    /// サンプル位置 → (機器の時刻, アプリが受け取った時刻)
    pub fn time(&self, i: f64) -> (i64, i64) {
        let k = self.pk.partition_point(|p| p.0 as f64 <= i).max(1) - 1;
        let p = self.pk[k];
        (p.1 + ((i - p.0 as f64) * 1e7 / SR as f64) as i64, p.2)
    }
    /// 受け取り時刻が t 以降になる最初の位置
    pub fn index_at(&self, t: i64) -> usize {
        self.pk.iter().find(|p| p.2 >= t).map(|p| p.0).unwrap_or(self.x.len())
    }
}

/// 送った時刻(合成音の重心)ごとに、(機器時刻での差, 受け取り時刻での差) をミリ秒で返す
pub fn delays(t: &Tape, sent: &[i64], gap: usize, len_ms: i64) -> (Vec<f64>, Vec<f64>) {
    let (mut dv, mut ar) = (vec![], vec![]);
    let half = len_ms * 5_000 + 100_000; // 合成音の半分+余裕10ms
    for &t0 in sent {
        // 遅延が0以上なので、送った音は (送った時刻-合成音の半分) より前には届かない。
        // 次の音は (送った時刻+間隔-合成音の半分) より前には届かない。
        let i0 = t.index_at(t0 - half);
        let i1 = i0 + gap;
        if i1 > t.x.len() || i0 == 0 { continue; }
        if let Some(c) = centroid(&t.x[i0..i1]) {
            let (d, a) = t.time(i0 as f64 + c);
            dv.push((d - t0) as f64 / 1e4);
            ar.push((a - t0) as f64 / 1e4);
        }
    }
    (dv, ar)
}
