fn main() {
    println!("cargo:rustc-check-cfg=cfg(has_pack)");
    println!("cargo:rerun-if-changed=bin/windows/scrcpy-pack.zip");
    // Kalau zip rilis scrcpy Windows ada, tanam ke dalam exe.
    if std::path::Path::new("bin/windows/scrcpy-pack.zip").exists() {
        println!("cargo:rustc-cfg=has_pack");
    }
    tauri_build::build()
}
