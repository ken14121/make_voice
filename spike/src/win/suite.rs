//! 自動測定と、手動の確認。
use super::{device::*, engine::*};
use spike::{safe::*, signal::*, *};
use std::{fmt::Write as _, io::Write as _, process::{Child, Command}, sync::atomic::Ordering::*, thread::sleep, time::Duration};
use windows::{core::*, Win32::{UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}}};

const LOW_RAW: Mode = Mode { low: true, raw: true, loopback: false };
const STD_RAW: Mode = Mode { low: false, raw: true, loopback: false };
const STD: Mode = Mode { low: false, raw: false, loopback: false };
/// 合成音の間隔。約430msまでの遅延を、1つ前の音と取り違えずに測れる
const GAP: usize = SR / 2;

pub struct Args { pub v: Vec<String> }
impl Args {
    pub fn get(&self, k: &str) -> Option<&str> { self.v.iter().position(|a| a == k).and_then(|i| self.v.get(i + 1)).map(|s| s.as_str()) }
    pub fn has(&self, k: &str) -> bool { self.v.iter().any(|a| a == k) }
    fn num(&self, k: &str, d: f32) -> f32 { self.get(k).and_then(|s| s.parse().ok()).unwrap_or(d) }
}

struct Set { mic: Dev, cin: Dev, cout: Dev }
fn devices(a: &Args) -> std::result::Result<Set, String> {
    Ok(Set {
        mic: pick_mic(a.get("--mic")).ok_or("マイクが見つかりません")?,
        cin: find(false, a.get("--cable-in").unwrap_or("CABLE Input")).ok_or("「CABLE Input」が見つかりません。VB-CABLEを導入し、再起動してください")?,
        cout: find(true, a.get("--cable-out").unwrap_or("CABLE Output")).ok_or("「CABLE Output」が見つかりません。VB-CABLEを導入し、再起動してください")?,
    })
}

#[derive(Default)]
struct Dist { n: usize, p50: f64, p95: f64, max: f64, min: f64 }
fn dist(mut v: Vec<f64>) -> Dist {
    if v.is_empty() { return Dist::default(); }
    v.sort_by(|a, b| a.total_cmp(b));
    let q = |p: f64| v[((v.len() - 1) as f64 * p).round() as usize];
    Dist { n: v.len(), p50: q(0.5), p95: q(0.95), max: q(1.0), min: q(0.0) }
}

fn sys_info() -> String {
    let reg = |k: &str, v: &str| -> String {
        let o = Command::new("reg").args(["query", k, "/v", v]).output();
        o.ok().and_then(|o| String::from_utf8_lossy(&o.stdout).lines().find(|l| l.contains(v)).and_then(|l| l.split("REG_SZ").nth(1).map(|s| s.trim().to_string()))).unwrap_or("不明".into())
    };
    let nt = r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    format!("- CPU: {}\n- Windows: {} (ビルド {})\n", reg(r"HKLM\HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString"), reg(nt, "DisplayVersion"), reg(nt, "CurrentBuild"))
}

fn device_report(s: &Set) -> String {
    let mut r = String::from("| 役割 | 名前 | 形式 | 標準周期 | 最短周期 | RAW入力 |\n|---|---|---|---:|---:|---|\n");
    for (role, d) in [("マイク", &s.mic), ("ケーブル入口", &s.cin), ("ケーブル出口", &s.cout)] {
        match info(d) {
            Ok(i) => { let _ = writeln!(r, "| {role} | {} | {}Hz {}ch | {:.1}ms | {} | {} |", d.name, i.rate, i.ch, i.def_ms, i.low.map(|l| format!("{:.2}ms", l.0)).unwrap_or("非対応".into()), if !d.capture { "―" } else if i.raw { "対応" } else { "非対応" }); }
            Err(e) => { let _ = writeln!(r, "| {role} | {} | 取得失敗 {e} | | | |", d.name); }
        }
    }
    r.push('\n');
    for (label, cap, comm) in [("既定の再生", false, false), ("既定の通信用再生", false, true), ("既定の録音", true, false), ("既定の通信用録音", true, true)] {
        let n = default(cap, comm).map(|d| d.name).unwrap_or("なし".into());
        let _ = writeln!(r, "- {label}: {n}{}", if is_virtual(&n) { " ← **仮想ケーブルになっています。元の機器に戻してください**" } else { "" });
    }
    r
}

/// 合成音を流し、マイク側から仮想マイク側までの時間を測る
fn latency(s: &Set, mode: Mode, algo: Option<Algo>, count: usize) -> Result<(Dist, Dist, String)> {
    let conv = match algo { None => Converter::with(Source::TestTone), Some(a) => Converter::voice(a, semitones(3.0), 1.0).unwrap() };
    let secs = GAP * (count + 4) / SR + 2;
    let rec = Recorder::start(&s.cout, Mode { raw: false, ..mode }, secs)?;
    let e = Engine::start(Cfg { mic: s.mic.clone(), outs: vec![s.cin.clone()], mode, fill: 1, cushion: SR * 5 / 1000, input: Input::Bursts { gap: GAP, ms: 60 } }, conv)?;
    wait_sent(&e.st, count + 3, GAP);
    let st = e.stop();
    let rp = rec.period_ms;
    let t = rec.stop();
    let sent = st.sent.lock().unwrap().clone();
    let (dv, ar) = measure::delays(&t, &sent[2.min(sent.len())..], GAP, 60);
    if std::env::var_os("SPIKE_DEBUG").is_some() { eprintln!("sent {} tape {:.2}s packets {} first {:?} ar {ar:.1?}", sent.len(), t.x.len() as f64 / SR as f64, t.pk.len(), sent.first().map(|s| (s - t.pk[0].2) / 10000)); }
    let b = st.blocks.load(Relaxed).max(1);
    let info = format!("{} / 受け側 {rp:.1}ms周期 | {:.3} / {:.3} | {} | {} | {}回 {:.0}ms", st.note.lock().unwrap(), st.dsp_ns.load(Relaxed) as f64 / b as f64 / 1e6, st.dsp_max_ns.load(Relaxed) as f64 / 1e6, st.underrun.load(Relaxed), st.discont.load(Relaxed), st.trims.load(Relaxed), st.trimmed.load(Relaxed) as f64 / 48.0);
    Ok((dist(dv), dist(ar), info))
}

/// 合成音を n 回送り終え、最後の音が届くまで待つ
fn wait_sent(st: &Stats, n: usize, gap: usize) {
    let end = now() + ((n * gap / SR + 8) as i64) * 10_000_000;
    while (st.nsent.load(Relaxed) as usize) < n && now() < end && !st.stop.load(Relaxed) { sleep(Duration::from_millis(20)); }
    sleep(Duration::from_millis(400));
}

/// 連続した正弦波の乱れを数える
fn glitches(x: &[f32]) -> usize {
    let c = 2.0 * (2.0 * std::f64::consts::PI * SINE_HZ / SR as f64).cos();
    let (mut n, mut last) = (0, 0usize);
    let dbg = std::env::var_os("SPIKE_DEBUG").is_some();
    for i in 1..x.len() - 1 {
        let r = x[i + 1] as f64 + x[i - 1] as f64 - c * x[i] as f64;
        if r.abs() > 0.004 && (last == 0 || i - last > SR / 50) { n += 1; if dbg { eprint!("{:.0}ms[{:.3}→{:.3}] ", i as f64 / 48.0, x[i], x[i + 1]); } }
        if r.abs() > 0.004 { last = i; }
    }
    n
}
fn dropout(s: &Set, mode: Mode, fill: u32, secs: usize) -> Result<(usize, u32, u32)> {
    let e = Engine::start(Cfg { mic: s.mic.clone(), outs: vec![s.cin.clone()], mode, fill, cushion: SR * 5 / 1000, input: Input::Sine }, Converter::with(Source::TestTone))?;
    sleep(Duration::from_millis(800));
    let rec = Recorder::start(&s.cout, Mode { raw: false, ..mode }, secs)?;
    sleep(Duration::from_secs(secs as u64 + 1));
    let t = rec.stop();
    let st = e.stop();
    // 音が届き始めてから0.2秒後を開始点にする
    let i = t.x.iter().position(|v| v.abs() > 0.2).unwrap_or(t.x.len()) + SR / 5;
    if i + SR / 2 > t.x.len() { return Ok((usize::MAX, 0, 0)); }
    Ok((glitches(&t.x[i..]), st.underrun.load(Relaxed) + st.overrun.load(Relaxed), st.discont.load(Relaxed)))
}

struct Kid(Child);
impl Drop for Kid { fn drop(&mut self) { let _ = self.0.kill(); let _ = self.0.wait(); } }
fn kid(a: &Args, cmd: &str) -> std::io::Result<Kid> {
    let mut c = Command::new(std::env::current_exe()?);
    c.arg(cmd);
    for k in ["--mic", "--cable-in", "--cable-out"] { if let Some(v) = a.get(k) { c.args([k, v]); } }
    Ok(Kid(c.spawn()?))
}

/// 音を出している最中に強制終了し、その後に音が残らないか調べる。
/// guard: 別プロセスが同じケーブルへ無音を出し続けている状態で試す
fn kill_test(a: &Args, s: &Set, times: usize, guard: bool) -> std::result::Result<(Vec<(f64, f32)>, String), String> {
    let (mut v, mut log) = (vec![], String::new());
    let _g = if guard { Some(Direct::start(&s.cin, STD, GAP, true).map_err(|e| explain(&e))?) } else { None };
    for n in 0..times {
        let mut k = kid(a, "child-tone").map_err(|e| e.to_string())?;
        sleep(Duration::from_millis(2500));
        let rec = Recorder::start(&s.cout, STD, 5).map_err(|e| explain(&e))?;
        sleep(Duration::from_millis(1000));
        let t = now();
        k.0.kill().map_err(|e| e.to_string())?;
        let _ = k.0.wait();
        let dead = (now() - t) as f64 / 1e4;
        sleep(Duration::from_millis(1800));
        let tape = rec.stop();
        let i = tape.index_at(t);
        if rms(&tape.x[..i]) < 0.05 { return Err("強制終了の前に音が届いていません".into()); }
        let tail = &tape.x[i..];
        let end = tail.iter().rposition(|x| x.abs() > 1e-3).map(|p| p + 1).unwrap_or(0);
        let ms = if end == 0 { 0.0 } else { (tape.time((i + end - 1) as f64).1 - t) as f64 / 1e4 };
        let late = (SR * 3 / 10).min(tail.len());
        v.push((ms, tail[late..].iter().fold(0.0f32, |a, b| a.max(b.abs()))));
        // 100msごとの音量。残った音の形から原因を推定する
        let env: Vec<String> = tail.chunks(4800).take(12).map(|c| format!("{:.2}", rms(c))).collect();
        let _ = writeln!(log, "  - {}回目: 無音まで{ms:.0}ms、プロセス終了まで{dead:.0}ms、100msごとの音量 {}", n + 1, env.join(" "));
    }
    Ok((v, log))
}

/// ケーブル単体(出力の書き込み → 仮想マイクからの受け取り)を、開き直しながら測る
fn cable_only(s: &Set, mode: Mode, opens: usize, count: usize) -> Result<Vec<f64>> {
    let mut v = vec![];
    for _ in 0..opens {
        let rec = Recorder::start(&s.cout, Mode { raw: false, ..mode }, 10)?;
        let d = Direct::start(&s.cin, mode, GAP, false)?;
        wait_sent(&d.st, count + 2, GAP);
        let st = d.stop();
        let t = rec.stop();
        let sent = st.sent.lock().unwrap().clone();
        let x = dist(measure::delays(&t, &sent[1.min(sent.len())..], GAP, 60).1);
        if x.n > 0 { v.push(x.p50); }
    }
    Ok(v)
}

fn session_test(a: &Args, s: &Set) -> String {
    let Ok(k) = kid(a, "child-mic") else { return "子プロセスを起動できません".into() };
    sleep(Duration::from_millis(1500));
    let r = match users_of(&s.mic) {
        Ok(v) if v.iter().any(|(p, _)| *p == k.0.id()) => format!("**検出できた**(別プロセスによるマイク使用を検出。使用中のアプリは計{}個)", v.len()),
        Ok(v) => format!("**検出できなかった**(使用中と報告されたアプリ {}個)", v.len()),
        Err(e) => format!("取得失敗: {e}"),
    };
    r
}

pub fn child(a: &Args, tone: bool) -> i32 {
    let Ok(s) = devices(a) else { return 2 };
    if tone {
        let Ok(_e) = Engine::start(Cfg { mic: s.mic, outs: vec![s.cin], mode: STD_RAW, fill: 1, cushion: 240, input: Input::Sine }, Converter::with(Source::TestTone)) else { return 3 };
        sleep(Duration::from_secs(30));
    } else {
        let Ok(_r) = Recorder::start(&s.mic, STD, 1) else { return 3 };
        sleep(Duration::from_secs(10));
    }
    0
}

fn say(s: &str) { println!("{s}"); let _ = std::io::stdout().flush(); }

/// よくある失敗に、対処を添える
fn explain(e: &Error) -> String {
    match e.code().0 as u32 {
        0x8007_0005 => "マイクの使用が許可されていません。設定 → プライバシーとセキュリティ → マイク で「マイクへのアクセス」と「デスクトップ アプリにマイクへのアクセスを許可する」をオンにしてください".into(),
        0x8889_000A => "別のアプリが機器を独占しています。そのアプリを終了してください".into(),
        0x8889_0004 => "機器が取り外されたか、設定が変わりました".into(),
        _ => e.to_string(),
    }
}

pub fn auto(a: &Args) -> std::result::Result<(), String> {
    let label = a.get("--label").unwrap_or("測定");
    let count = a.num("--count", 100.0) as usize;
    let secs = a.num("--secs", 30.0) as usize;
    let want = |k: &str| a.get("--only").map_or(true, |o| o == k);
    let s = devices(a)?;
    let mut r = format!("# 測定結果: {label}\n\n{}- 方法: マイクの音を合成音に置き換え、仮想マイク側で録音して時間差を計算(声は録音しない)\n- ピッチ変換は+3半音\n\n## 機器\n\n{}\n", sys_info(), device_report(&s));
    say(&r);
    r += "## 遅延(マイクで音を受けた時刻から、仮想マイクから受け取るまで)\n\n| 設定 | 回数 | 中央値 | 95% | 最大 | 参考:機器時刻での中央値 | 周期 | DSP平均/最大ms | 出力不足 | 入力抜け | 余分の調整 |\n|---|---:|---:|---:|---:|---:|---|---:|---:|---:|---:|\n";
    let cases = [("変換なし・標準・加工あり入力", STD, None), ("変換なし・標準", STD_RAW, None), ("変換なし・短周期", LOW_RAW, None), ("PSOLA・標準", STD_RAW, Some(Algo::Psola)), ("PSOLA・短周期", LOW_RAW, Some(Algo::Psola)), ("Stretch30・短周期", LOW_RAW, Some(Algo::Stretch30))];
    for (i, (n, m, g)) in cases.into_iter().enumerate() {
        if !want("latency") { continue; }
        // 変換なしは内訳を知るための参考なので、回数を減らす
        let count = if g.is_none() { (count * 2 / 5).max(10) } else { count };
        say(&format!("[{}/{}] 遅延: {n} …約{}秒", i + 1, cases.len(), GAP * (count + 2) / SR + 1));
        match latency(&s, m, g, count) {
            Ok((d, w, info)) => { let _ = writeln!(r, "| {n} | {} | **{:.1}ms** | {:.1} | {:.1} | {:.1} | {info} |", w.n, w.p50, w.p95, w.max, d.p50); say(&format!("    中央値 {:.1}ms(最小 {:.1} / 最大 {:.1}、{}回)", w.p50, w.min, w.max, w.n)); }
            Err(e) => { let e = explain(&e); let _ = writeln!(r, "| {n} | 失敗: {e} |"); say(&format!("    失敗: {e}")); }
        }
    }
    if want("cable") {
        r += "\n## 仮想ケーブル単体の遅延(毎回開き直して測定)\n\n| 出力の周期 | 各回の中央値 |\n|---|---|\n";
        for (n, m) in [("標準", STD), ("短周期", LOW_RAW)] {
            say(&format!("ケーブル単体: {n} …約20秒"));
            let t = match cable_only(&s, m, 5, 4) { Ok(v) => v.iter().map(|x| format!("{x:.1}ms")).collect::<Vec<_>>().join(" / "), Err(e) => explain(&e) };
            let _ = writeln!(r, "| {n} | {t} |");
            say(&format!("    {t}"));
        }
    }
    r += "\n## 音切れ(正弦波を連続で流す)\n\n| 設定 | 秒数 | 波形の乱れ | 出力不足 | 入力抜け |\n|---|---:|---:|---:|---:|\n";
    for (n, m, f) in [("標準・余裕1周期", STD_RAW, 1), ("標準・余裕2周期", STD_RAW, 2), ("短周期・余裕1周期", LOW_RAW, 1), ("短周期・余裕2周期", LOW_RAW, 2)] {
        if !want("dropout") { continue; }
        say(&format!("音切れ: {n} …{secs}秒"));
        match dropout(&s, m, f, secs) {
            Ok((g, u, d)) => { let g = if g == usize::MAX { "音が届かず".into() } else { g.to_string() }; let _ = writeln!(r, "| {n} | {secs} | {g} | {u} | {d} |"); say(&format!("    乱れ {g}")); }
            Err(e) => { let e = explain(&e); let _ = writeln!(r, "| {n} | 失敗: {e} |"); say(&format!("    失敗: {e}")); }
        }
    }
    r += "\n## 強制終了したときの動作\n\n";
    if want("kill") {
        say("強制終了の試験 …約1分30秒");
        for (n, g, c) in [("本体だけ", false, a.num("--kills", 10.0) as usize), ("見張り役が無音を出し続ける場合", true, a.num("--kills", 10.0) as usize)] {
            let _ = writeln!(r, "### {n}\n");
            match kill_test(a, &s, c, g) {
                Ok((v, log)) => {
                    let bad = v.iter().filter(|x| x.1 > 1e-3).count();
                    let d = dist(v.iter().map(|x| x.0).collect());
                    let _ = writeln!(r, "- {}回中、0.3秒以降に音が残った回数: **{bad}回**\n- 無音になるまで: 中央値 {:.0}ms、最大 {:.0}ms\n{log}", v.len(), d.p50, d.max);
                    say(&format!("    {n}: 残った回数 {bad}、無音まで最大 {:.0}ms", d.max));
                }
                Err(e) => { let _ = writeln!(r, "- 失敗: {e}\n"); say(&format!("    失敗: {e}")); }
            }
        }
    }
    let t = session_test(a, &s);
    let _ = writeln!(r, "\n## 物理マイクを使用中のアプリの検出\n\n- {t}");
    let f = format!("result-{label}.md");
    std::fs::write(&f, &r).map_err(|e| e.to_string())?;
    say(&format!("\n完了。結果を {f} に保存しました。"));
    Ok(())
}

fn enter(p: &str) { print!("{p}"); let _ = std::io::stdout().flush(); let _ = std::io::stdin().read_line(&mut String::new()); }

fn wav(path: &str, x: &[f32]) {
    let sp = hound::WavSpec { channels: 1, sample_rate: SR as u32, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
    let mut w = hound::WavWriter::create(path, sp).unwrap();
    for s in x { w.write_sample((s.clamp(-1.0, 1.0) * 32767.0) as i16).unwrap(); }
    w.finalize().unwrap();
}

/// 自分の声を録音し、方式名を伏せた聴き比べ用ファイルを作る
pub fn listen(a: &Args) -> std::result::Result<(), String> {
    let mic = pick_mic(a.get("--mic")).ok_or("マイクが見つかりません")?;
    println!("マイク: {}\n15秒録音します。次のように話してください。\n  1. ふつうの文を2つ  2. 「さしすせそ、はひふへほ」  3. 笑い声  4. ささやき声\n録音はこのフォルダの listen に保存されるだけで、送信しません。", mic.name);
    enter("Enterキーで開始: ");
    let r = Recorder::start(&mic, STD_RAW, 15).map_err(|e| explain(&e))?;
    for i in (1..=15).rev() { print!("\r録音中… 残り{i:2}秒 "); let _ = std::io::stdout().flush(); sleep(Duration::from_secs(1)); }
    let x = r.stop().x;
    println!("\n録音レベル: {:.0} dB", 20.0 * rms(&x).max(1e-9).log10());
    if rms(&x) < 1e-4 { return Err("ほぼ無音です。マイクのミュートを解除してください".into()); }
    std::fs::create_dir_all("listen").map_err(|e| e.to_string())?;
    wav("listen/original.wav", &x);
    let mut key = String::new();
    for (vn, p, f) in [("high", 5.0, 2.5), ("low", -4.0, -2.0)] {
        let mut o = Algo::ALL.to_vec();
        let k = (now() / 7 % 6) as usize;
        o.rotate_left(k % 3);
        if k >= 3 { o.swap(0, 1); }
        for (l, al) in ["A", "B", "C"].iter().zip(o) {
            let mut c = Converter::voice(al, semitones(p), semitones(f)).unwrap();
            let mut y = vec![];
            for b in x.chunks(480) { y.extend_from_slice(c.process(b).samples()); }
            let g = (rms(&x) / rms(&y).max(1e-9)).min(0.9 / y.iter().fold(1e-9f32, |a, b| a.max(b.abs())));
            y.iter_mut().for_each(|v| *v *= g);
            wav(&format!("listen/{vn}-{l}.wav"), &y);
            let _ = writeln!(key, "{vn}-{l} = {}", al.name());
        }
        sleep(Duration::from_millis(37));
    }
    std::fs::write("listen/answer.txt", key).map_err(|e| e.to_string())?;
    println!("listen フォルダに保存しました。high と low のそれぞれで A/B/C を聴き、良い順を決めてから answer.txt を開いてください。");
    Ok(())
}

pub fn live(a: &Args) -> std::result::Result<(), String> {
    let s = devices(a)?;
    let (p, f) = (a.num("--pitch", 5.0), a.num("--formant", 2.5));
    let al = a.get("--algo").and_then(Algo::parse).unwrap_or(Algo::Psola);
    let c = Converter::voice(al, semitones(p), semitones(f)).map_err(|_| "変化が小さすぎて地声が出るため、開始しません")?;
    let mut outs = vec![s.cin];
    if a.has("--monitor") { outs.push(default(false, false).filter(|d| !is_virtual(&d.name)).ok_or("既定の再生機器が仮想ケーブルのため、モニターできません")?); }
    let e = Engine::start(Cfg { mic: s.mic, outs, mode: if a.has("--low") { LOW_RAW } else { STD_RAW }, fill: 2, cushion: 480, input: Input::Mic }, c).map_err(|e| explain(&e))?;
    println!("変換中: {} ピッチ{p:+} フォルマント{f:+}\n通話アプリの入力を「CABLE Output」にすると、変換した声が届きます。\n{}", al.name(), e.st.note.lock().unwrap());
    enter("Enterキーで終了: ");
    let st = e.stop();
    println!("出力不足 {}回 / 入力抜け {}回", st.underrun.load(Relaxed), st.discont.load(Relaxed));
    Ok(())
}

/// 他社製アプリの遅延を測る。ケーブル入口に合成音を入れ、既定の再生機器の音を録音する
pub fn external(a: &Args) -> std::result::Result<(), String> {
    let s = devices(a)?;
    let out = match a.get("--out") {
        Some(p) => find(false, p).ok_or("--out の機器が見つかりません")?,
        None => default(false, false).filter(|d| !is_virtual(&d.name)).ok_or("既定の再生機器が仮想ケーブルです。元の機器に戻してください")?,
    };
    println!("測りたいアプリの 入力を「CABLE Output」、出力を「{}」にして、変換を開始してください。", out.name);
    enter("準備ができたらEnterキー: ");
    let gap = SR;
    let n = a.num("--count", 40.0) as usize;
    let rec = Recorder::start(&out, Mode { low: false, raw: false, loopback: true }, n + 5).map_err(|e| e.to_string())?;
    let e = Engine::start(Cfg { mic: s.mic, outs: vec![s.cin], mode: STD_RAW, fill: 1, cushion: 240, input: Input::Bursts { gap, ms: 300 } }, Converter::with(Source::TestTone)).map_err(|e| e.to_string())?;
    wait_sent(&e.st, n + 4, gap);
    let st = e.stop();
    let t = rec.stop();
    let sent = st.sent.lock().unwrap().clone();
    let v = measure::delays(&t, &sent[3.min(sent.len())..], gap, 300).1;
    let d = dist(v);
    if d.n < n / 2 { return Err(format!("音を{}回しか検出できませんでした。アプリの入出力の設定と、変換が始まっているかを確認してください", d.n)); }
    let m = format!("外部アプリを含む合計: {}回、中央値 {:.1}ms、95% {:.1}ms、最大 {:.1}ms\n(自動測定の「変換なし・標準」を引いた値が、おおよそアプリ自体の遅延)\n", d.n, d.p50, d.p95, d.max);
    println!("{m}");
    std::fs::write(format!("result-external-{}.md", a.get("--label").unwrap_or("app")), m).map_err(|e| e.to_string())
}

pub fn hotkey() -> std::result::Result<(), String> {
    unsafe {
        RegisterHotKey(None, 1, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, VK_F10.0 as u32).map_err(|_| "Ctrl+Alt+F10 は別のアプリが使用中です")?;
        println!("ゲームなどを前面にして Ctrl+Alt+F10 を押し、少し待って離してください。5回で終了します(60秒で時間切れ)。");
        let end = now() + 600_000_000;
        let (mut n, mut m) = (0, MSG::default());
        while n < 5 && now() < end {
            if PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() && m.message == WM_HOTKEY {
                let t = now();
                while GetAsyncKeyState(VK_F10.0 as i32) < 0 && now() < end { sleep(Duration::from_millis(2)); }
                n += 1;
                println!("  {n}回目: 押下を検出、{:.0}ms後に離したことを検出", (now() - t) as f64 / 1e4);
            }
            sleep(Duration::from_millis(2));
        }
        let _ = UnregisterHotKey(None, 1);
        println!("検出 {n}/5回");
    }
    Ok(())
}

pub fn show(a: &Args) -> std::result::Result<(), String> {
    for (c, n) in [(false, "再生"), (true, "録音")] { for d in list(c).map_err(|e| e.to_string())? { println!("[{n}] {}", d.name); } }
    println!();
    print!("{}{}", sys_info(), device_report(&devices(a)?));
    Ok(())
}
