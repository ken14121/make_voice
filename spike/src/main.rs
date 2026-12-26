#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    use win::suite::*;
    unsafe {
        let _ = windows::Win32::System::Console::SetConsoleOutputCP(65001);
    }
    let a = Args { v: std::env::args().skip(1).collect() };
    win::device::init_com();
    let r = match a.v.first().map(|s| s.as_str()).unwrap_or("devices") {
        "devices" => show(&a),
        "auto" => auto(&a),
        "listen" => listen(&a),
        "live" => live(&a),
        "external" => external(&a),
        "hotkey" => hotkey(),
        "child-tone" => std::process::exit(child(&a, true)),
        "child-mic" => std::process::exit(child(&a, false)),
        c => Err(format!("不明なコマンド: {c}")),
    };
    if let Err(e) = r {
        println!("\nエラー: {e}");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    println!("このプログラムはWindows専用です。DSPの検証は `cargo test --release -- --nocapture` で行います。");
}
