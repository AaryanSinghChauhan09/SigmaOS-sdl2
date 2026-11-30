//! sigmaos-sdl2 — SigmaOS SDL2 runtime detection and launcher CLI
#![forbid(unsafe_code)]

use sigmaos_sdl2::Sdl2Runtime;
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

fn find_on_path(name: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn find_lib() -> bool {
    let candidates = [
        "/usr/lib/libSDL2-2.0.so.0",
        "/usr/lib64/libSDL2-2.0.so.0",
        "/usr/lib/x86_64-linux-gnu/libSDL2-2.0.so.0",
    ];
    candidates.iter().any(|p| PathBuf::from(p).exists())
}

fn detect() -> Sdl2Runtime {
    let mut tools = Vec::new();
    for name in [
        "sdl2-config",
        "sdl2-image-config",
        "sdl2-mixer-config",
        "sdl2-ttf-config",
    ] {
        if find_on_path(name).is_some() {
            tools.push(name.to_string());
        }
    }
    Sdl2Runtime {
        sdl2_config: find_on_path("sdl2-config").is_some(),
        lib_present: find_lib(),
        tools,
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-sdl2 <command> [args]");
    eprintln!("commands:");
    eprintln!("  info                        detected SDL2 runtime");
    eprintln!("  env                         SDL hint environment exports");
    eprintln!("  launch <app> [args...]      run an SDL2 application");
    eprintln!("  config [args...]            run sdl2-config");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let rt = detect();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "info" => {
                println!("{}", rt.summary());
                for t in &rt.tools {
                    println!("tool {t}: yes");
                }
                println!(
                    "status: {}",
                    if rt.is_usable() {
                        "usable"
                    } else {
                        "no SDL2 support detected"
                    }
                );
            }
            "env" => {
                println!("{}", rt.render_env());
            }
            "launch" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-sdl2 launch <app> [args...]".into());
                }
                let status = Command::new(&args[1])
                    .args(&args[2..])
                    .envs(rt.env_exports())
                    .status()
                    .map_err(|e| format!("cannot run {}: {e}", args[1]))?;
                if !status.success() {
                    return Err(format!("{} exited with {status}", args[1]));
                }
            }
            "config" => {
                let cfg = find_on_path("sdl2-config")
                    .ok_or_else(|| "sdl2-config not found on PATH".to_string())?;
                let status = Command::new(cfg)
                    .args(&args[1..])
                    .status()
                    .map_err(|e| format!("cannot run sdl2-config: {e}"))?;
                if !status.success() {
                    return Err("sdl2-config failed".into());
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-sdl2: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
