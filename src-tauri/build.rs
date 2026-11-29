fn main() {
    // Lets debug builds find sidecars in src-tauri/binaries/<name>-<target triple>.
    println!(
        "cargo:rustc-env=GRAB_TARGET_TRIPLE={}",
        std::env::var("TARGET").unwrap_or_default()
    );
    tauri_build::build()
}
