//! Build script for the optional c-probe FFI bridge.
//!
//! When the `c-probe` feature is enabled, this builds `src/ffi/video_probe.c`
//! against the system FFmpeg libraries (located via pkg-config) and links
//! the resulting static library into the Rust crate. The C bridge uses
//! libavformat's stateless API: each call creates its own
//! `AVFormatContext`, so concurrent calls from rayon are safe (R17).
//!
//! Note: the `pkg-config` crate's `.includes()` integration with `cc-rs`
//! was unreliable here (the include paths weren't always reaching clang),
//! so we invoke `pkg-config` directly and parse the flags ourselves.
//!
//! **Every library the C file calls into directly is queried, not just
//! libavformat** ([`FFMPEG_LIBS`]). `pkg-config --libs libavformat`
//! prints only `-lavformat`: its own dependencies (libavcodec, ...)
//! sit in `Libs.private`, which a shared build does not print. And a
//! modern linker (lld, `ld --no-copy-dt-needed-entries`) does not
//! resolve a symbol through another library's `DT_NEEDED`, so the
//! direct `avcodec_get_name` call failed to link ("undefined symbol")
//! -- unnoticed while CI only ever `cargo check`ed this feature.

/// The FFmpeg libraries `src/ffi/video_probe.c` calls into directly.
///
/// Keep in step with the C file: a function from a library missing
/// here compiles (the headers are found through the other packages'
/// include paths) and then fails to **link**.
///
/// | library     | used for |
/// |-------------|----------|
/// | libavformat | `avformat_open_input`, `avformat_find_stream_info`, `avformat_close_input` |
/// | libavcodec  | `avcodec_get_name` |
/// | libavutil   | `AVRational` / `av_q2d` (`libavutil/rational.h`) |
#[cfg(feature = "c-probe")]
const FFMPEG_LIBS: &[&str] = &["libavformat", "libavcodec", "libavutil"];

fn main() {
    #[cfg(feature = "c-probe")]
    {
        let cflags = pkg_config_flags("--cflags", FFMPEG_LIBS);
        let libflags = pkg_config_flags("--libs", FFMPEG_LIBS);

        let mut build = cc::Build::new();
        build.file("src/ffi/video_probe.c");

        for flag in cflags.split_whitespace() {
            if let Some(path) = flag.strip_prefix("-I") {
                build.include(path);
            }
            // Other flags (-D, etc.) ignored — we don't need them.
        }

        build.compile("rencoder_probe");

        for flag in libflags.split_whitespace() {
            if let Some(lib) = flag.strip_prefix("-l") {
                println!("cargo:rustc-link-lib={}", lib);
            } else if let Some(dir) = flag.strip_prefix("-L") {
                println!("cargo:rustc-link-search=native={}", dir);
            }
        }
        println!("cargo:rerun-if-changed=src/ffi/video_probe.c");
        println!("cargo:rerun-if-changed=build.rs");
    }
}

#[cfg(feature = "c-probe")]
fn pkg_config_flags(mode: &str, packages: &[&str]) -> String {
    let output = std::process::Command::new("pkg-config")
        .arg(mode)
        .args(packages)
        .output()
        .unwrap_or_else(|e| panic!("failed to invoke pkg-config: {e}"));
    if !output.status.success() {
        panic!(
            "pkg-config {} {} failed: {}",
            mode,
            packages.join(" "),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    String::from_utf8_lossy(&output.stdout).into_owned()
}
