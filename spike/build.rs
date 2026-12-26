fn main() {
    println!("cargo:rerun-if-changed=cpp/shim.cpp");
    println!("cargo:rerun-if-changed=third_party");
    let mut b = cc::Build::new();
    b.cpp(true).std("c++17").file("cpp/shim.cpp").include("third_party").opt_level(3).warnings(false);
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu")
        && std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
    {
        // 追加DLLなしで動くように、C++の実行時ライブラリを静的に結合する
        b.cpp_link_stdlib(None);
        let f = b.get_compiler().to_command().arg("-print-file-name=libstdc++.a").output().unwrap();
        let p = std::path::PathBuf::from(String::from_utf8(f.stdout).unwrap().trim());
        println!("cargo:rustc-link-search=native={}", p.parent().unwrap().display());
        println!("cargo:rustc-link-lib=static=stdc++");
        println!("cargo:rustc-link-arg=-static");
    }
    b.compile("shim");
}
