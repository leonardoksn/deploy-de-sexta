//! Links raylib 6.2. `RAYLIB_LINK` is the folder with `libraylib.a` and, without the X11 headers
//! package, a `libX11.so`; the README tells how to make it.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-env-changed=RAYLIB_LINK");
    let folder = std::env::var_os("RAYLIB_LINK")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").expect("RAYLIB_LINK or HOME")).join(".local/raylib/link"));
    println!("cargo:rustc-link-search=native={}", folder.display());
    println!("cargo:rustc-link-lib=static=raylib");
    let is_windows = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|system| system == "windows");
    let system: &[&str] =
        if is_windows { &["opengl32", "gdi32", "winmm", "user32", "shell32"] } else { &["X11", "m", "dl", "pthread"] };
    for library in system {
        println!("cargo:rustc-link-lib=dylib={library}");
    }
    // The ld of mingw marks the thread-local variables as addresses to correct, and Windows spoils them when
    // it moves the program: it crashed before `main`. So the program always stays at the same address.
    if is_windows && std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|env| env == "gnu") {
        println!("cargo:rustc-link-arg=-Wl,--disable-dynamicbase,--disable-reloc-section");
    }
}
