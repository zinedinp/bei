//! Pack `bei/` into a zip. Builds the targets `melon-mod.toml` lists (or
//! those of `--targets`), checks the folder against the manifest, then zips
//! it.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut targets: Vec<String> = Vec::new();
    let mut out = PathBuf::from("dist/bei.zip");
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print_help();
                return ExitCode::SUCCESS;
            }
            "--out" => match args.next() {
                Some(path) => out = PathBuf::from(path),
                None => {
                    eprintln!("--out needs a path");
                    return ExitCode::from(2);
                }
            },
            "--targets" => match args.next() {
                Some(list) => {
                    targets.extend(
                        list.split(',')
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(str::to_owned),
                    );
                }
                None => {
                    eprintln!("--targets needs a comma-separated list");
                    return ExitCode::from(2);
                }
            },
            other => {
                eprintln!("unknown argument: {other}");
                print_help();
                return ExitCode::from(2);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("bei");
    let manifest = match std::fs::read_to_string(root.join("melon-mod.toml"))
        .map_err(|e| e.to_string())
        .and_then(|text| pumpkin_mod::Manifest::parse(&text).map_err(|e| e.to_string()))
    {
        Ok(manifest) => manifest,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };

    let mut triples = if targets.is_empty() {
        pumpkin_mod::default_targets(&manifest)
    } else {
        Vec::new()
    };
    for name in &targets {
        match pumpkin_mod::resolve_target(name) {
            Some(triple) => triples.push(triple),
            None => {
                eprintln!("unknown target '{name}'. known:");
                for t in pumpkin_mod::TARGETS {
                    eprintln!("  {}  {}", t.alias, t.triple);
                }
                return ExitCode::from(2);
            }
        }
    }

    println!("packing {} -> {}", root.display(), out.display());
    if triples.is_empty() {
        println!("targets: none (content and source only)");
    } else {
        println!("targets: {}", triples.join(", "));
    }
    match pumpkin_mod::pack_dir(&root, &out, &triples) {
        Ok(steps) => {
            for step in steps {
                if let Some(note) = &step.note {
                    if step.output.as_os_str().is_empty() {
                        println!("  {}  skipped ({note})", step.triple);
                    } else {
                        println!(
                            "  {}  {}ms  {}  ({note})",
                            step.triple,
                            step.millis,
                            step.output.display()
                        );
                    }
                } else {
                    println!(
                        "  {}  {}ms  {}",
                        step.triple,
                        step.millis,
                        step.output.display()
                    );
                }
            }
            println!("wrote {}", out.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn print_help() {
    eprintln!(
        "\
pack a Melon/Pumpkin zip-mod

  cargo run --release -- --targets linux-x64,wasm --out dist/bei.zip

aliases: host, linux-x64, linux-arm64, windows-x64, macos-arm64, macos-x64, wasm
         or a full rustc triple

default targets: those melon-mod.toml lists ([provides.native] prebuilt, and
                 wasm when it has [provides.wasm] modules)
default output:  dist/bei.zip

a native target must be listed in [provides.native] prebuilt first.

needs rustc 1.100.1 and `rustup target add` for each rustc triple.
linux-arm64 from x86_64 uses rust-lld (no_std). windows-x64 from Linux uses mingw.
macos needs a Mac."
    );
}
