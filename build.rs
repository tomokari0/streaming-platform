//! Build script for Slint UI compilation

use std::env;
use std::path::PathBuf;

fn main() {
    // Compile Slint UI files
    slint_build::compile("src/ui/main.slint").expect("Slint compilation failed");
    slint_build::compile("src/ui/app.slint").expect("Slint compilation failed");

    // Tell cargo to re-run if UI files change
    println!("cargo:rerun-if-changed=src/ui/main.slint");
    println!("cargo:rerun-if-changed=src/ui/app.slint");
    println!("cargo:rerun-if-changed=src/ui/themes/colors.slint");

    // Platform-specific configuration
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();

    match target_os.as_str() {
        "windows" => {
            // Windows-specific settings
            println!("cargo:rustc-link-lib=dylib=gstreamer-1.0");
            println!("cargo:rustc-link-lib=dylib=gstvideo-1.0");
            println!("cargo:rustc-link-lib=dylib=gstplayer-1.0");
            println!("cargo:rustc-link-lib=dylib=gstapp-1.0");
            println!("cargo:rustc-link-lib=dylib=gstbase-1.0");
            println!("cargo:rustc-link-lib=dylib=gstpbutils-1.0");
            println!("cargo:rustc-link-lib=dylib=gstaudio-1.0");

            // Set GStreamer plugin path for Windows
            if let Ok(gstreamer_root) = env::var("GSTREAMER_ROOT_X86_64") {
                println!(
                    "cargo:rustc-env=GST_PLUGIN_PATH={}\\lib\\gstreamer-1.0",
                    gstreamer_root
                );
                println!(
                    "cargo:rustc-env=GST_PLUGIN_SYSTEM_PATH={}\\lib\\gstreamer-1.0",
                    gstreamer_root
                );
            }
        }
        "linux" => {
            // Linux-specific settings
            println!("cargo:rustc-link-lib=gstreamer-1.0");
            println!("cargo:rustc-link-lib=gstvideo-1.0");
            println!("cargo:rustc-link-lib=gstplayer-1.0");
            println!("cargo:rustc-link-lib=gstapp-1.0");
            println!("cargo:rustc-link-lib=gstbase-1.0");
            println!("cargo:rustc-link-lib=gstpbutils-1.0");
            println!("cargo:rustc-link-lib=gstaudio-1.0");

            // pkg-config for GStreamer
            pkg_config::Config::new()
                .atleast_version("1.20")
                .probe("gstreamer-1.0")
                .unwrap();
            pkg_config::Config::new()
                .probe("gstreamer-video-1.0")
                .unwrap();
            pkg_config::Config::new()
                .probe("gstreamer-player-1.0")
                .unwrap();
        }
        _ => {}
    }

    // Copy assets to output directory
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let assets_dir = out_dir.join("assets");
    std::fs::create_dir_all(&assets_dir).ok();
}
