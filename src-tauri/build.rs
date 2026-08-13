fn main() {
    tauri_build::build();

    let target_os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let platform_dir = match (target_os.as_str(), target_arch.as_str()) {
        ("linux", "x86_64") => "linux-x86-64",
        ("windows", "x86_64") => "windows-x86_64",
        ("macos", "aarch64") => "darwin-arm",
        ("macos", "x86_64") => "darwin-x86-64",
        _ => "",
    };
    if !platform_dir.is_empty() {
        println!("cargo:rustc-env=FFMPEG_STUDIO_PLATFORM_DIR={platform_dir}");
    }
}
