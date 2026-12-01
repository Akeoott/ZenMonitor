// SPDX-FileCopyrightText: 2026 Ame <ame@akeoot.org>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::env;
use std::path::{Path, PathBuf};
use std::process::{self, Command, Stdio};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const CSPROJ: &str = "ffi/ZenMonitor.csproj";
const PUBLISH_SUBDIR: &str = "target/dotnet";
const LIB_STEM: &str = "dotnet-backend";

struct Platform {
    rid: &'static str,
    lib_ext: &'static str,
    link_ext: &'static str,
    rpath: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        process::exit(1);
    }
}

fn run() -> Result<()> {
    println!("cargo::rerun-if-changed=ffi/");
    println!("cargo::rerun-if-changed=ui/");

    let target = env::var("TARGET")?;
    let host = env::var("HOST")?;
    if target != host {
        return Err(format!(
            "cross-compilation is not supported (host={host}, target={target}): \
             .NET NativeAOT requires building on the target platform"
        )
        .into());
    }

    let platform = platform_for(env::consts::OS, env::consts::ARCH).ok_or_else(|| {
        format!(
            "unsupported host: {}/{}",
            env::consts::OS,
            env::consts::ARCH
        )
    })?;

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let out_dir = manifest_dir.join(PUBLISH_SUBDIR);
    publish(&manifest_dir.join(CSPROJ), &out_dir, platform.rid)?;

    let lib_path = out_dir.join(format!("{LIB_STEM}.{}", platform.lib_ext));
    if !lib_path.exists() {
        return Err(format!(
            "dotnet publish succeeded but {} is missing",
            lib_path.display()
        )
        .into());
    }

    println!("cargo::rustc-link-search=native={}", out_dir.display());
    println!(
        "cargo::rustc-link-lib=dylib:+verbatim={LIB_STEM}.{}",
        platform.link_ext
    );
    if platform.rpath {
        println!("cargo::rustc-link-arg=-Wl,-rpath,{}", out_dir.display());
    }

    slint_build::compile(".")?;

    Ok(())
}

fn platform_for(os: &str, arch: &str) -> Option<Platform> {
    Some(match (os, arch) {
        ("linux", "x86_64") => Platform {
            rid: "linux-x64",
            lib_ext: "so",
            link_ext: "so",
            rpath: true,
        },
        ("windows", "x86_64") => Platform {
            rid: "win-x64",
            lib_ext: "dll",
            link_ext: "lib",
            rpath: false,
        },
        _ => return None,
    })
}

fn publish(csproj: &Path, out_dir: &Path, rid: &str) -> Result<()> {
    let output = Command::new("dotnet")
        .arg("publish")
        .arg(csproj)
        .args(["-c", "Release", "-r", rid])
        .arg("-o")
        .arg(out_dir)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("failed to run `dotnet publish`: {e}\n  is the .NET SDK on PATH?"))?;

    if !output.status.success() {
        return Err(format!(
            "`dotnet publish` failed (exit {:?})\n{}\n{}",
            output.status.code(),
            String::from_utf8_lossy(&output.stdout).trim(),
            String::from_utf8_lossy(&output.stderr).trim(),
        )
        .into());
    }
    Ok(())
}
