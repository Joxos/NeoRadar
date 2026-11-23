//! The single entry point for game-asset extraction.
//!
//! It is the only program that reads the client's packed data
//! (`bin/<build>/idx` + `res_packages`). It writes one bundle directory:
//!
//! ```text
//! <out>/manifest.json   ships, achievements, localized strings, provenance
//! <out>/gui/...         client GUI files mirrored at their virtual paths
//! ```
//!
//! The desktop app never unpacks the install again; it opens the bundle through
//! `neoradar_infrastructure::GameAssetStore` (the single asset interface).
//!
//! ```text
//! $env:WOWS_GAME_PATH='D:\Games\World_of_Warships_CN360'
//! cargo run -p neoradar-asset-extractor
//! cargo run -p neoradar-asset-extractor -- --game-root <dir> --out <bundle dir>
//! ```

mod game_data;
mod unpack;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut game_root: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--game-root" => {
                game_root = Some(PathBuf::from(
                    args.next().ok_or("--game-root needs a directory")?,
                ));
            }
            "--out" => {
                out = Some(PathBuf::from(args.next().ok_or("--out needs a directory")?));
            }
            "-h" | "--help" => {
                print_help();
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let game_root = game_root
        .or_else(|| std::env::var_os("WOWS_GAME_PATH").map(PathBuf::from))
        .ok_or("set WOWS_GAME_PATH or pass --game-root <dir>")?;
    let out = out.unwrap_or_else(default_bundle_dir);

    let summary = unpack::extract(&game_root, &out).map_err(|error| error.to_string())?;
    println!(
        "extracted {} ships, {} achievements, {} texts, {} files ({:.1} MB) from build {} ({}) into {}",
        summary.ships,
        summary.achievements,
        summary.texts,
        summary.files,
        summary.bytes as f64 / (1024.0 * 1024.0),
        summary.client_build.as_deref().unwrap_or("unknown"),
        summary.locale,
        out.display()
    );
    Ok(())
}

fn print_help() {
    println!(
        "usage: neoradar-asset-extractor [--game-root <dir>] [--out <dir>]\n\
         \n\
         --game-root  game install directory (falls back to WOWS_GAME_PATH)\n\
         --out        bundle directory (default: apps/desktop/game-assets)"
    );
}

/// Dev/release builds run from the workspace, so the bundle lives next to the
/// desktop app; the `--out` flag overrides it.
fn default_bundle_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/desktop/game-assets")
}
