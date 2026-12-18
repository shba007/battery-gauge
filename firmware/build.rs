use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Files read for build-time configuration, relative to `firmware/`. Earlier files win.
///   .env          your real values (git-ignored)
///   ../.env       same, when .env lives at the repo root (the usual place)
///   ../.env.example  committed placeholders, so CI and fresh clones still compile
const DOTENV_FILES: &[&str] = &[".env", "../.env", "../.env.example"];

fn parse_dotenv(path: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let Ok(text) = fs::read_to_string(path) else {
        return out;
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            let value = value.trim().trim_matches('"').trim_matches('\'');
            out.insert(key.trim().to_string(), value.to_string());
        }
    }
    out
}

fn content_type(url_path: &str) -> &'static str {
    match url_path.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "svg" => "image/svg+xml",
        "json" => "application/json",
        "png" => "image/png",
        "ico" => "image/x-icon",
        _ => "application/octet-stream",
    }
}

fn collect(dir: &Path, root: &Path, out: &mut Vec<(String, PathBuf)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, root, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push((
                format!("/{}", rel.to_string_lossy().replace('\\', "/")),
                path,
            ));
        }
    }
}

/// Generate `web_assets.rs`: every file of `web/dist` as `(url, mime, include_bytes!)`.
fn embed_web_assets() {
    let dist = Path::new("../web/dist");
    println!("cargo:rerun-if-changed=../web/dist");
    let mut files = Vec::new();
    if dist.join("index.html").exists() {
        collect(dist, dist, &mut files);
        files.sort();
    } else {
        println!("cargo:warning=web/dist not found: run `bun run build` in web/ (the device will serve a placeholder)");
    }

    let mut code = String::from("pub static WEB_ASSETS: &[(&str, &str, &[u8])] = &[\n");
    for (url, path) in &files {
        let abs = fs::canonicalize(path).unwrap_or_else(|_| path.clone());
        let abs = abs
            .to_string_lossy()
            .trim_start_matches(r"\\?\")
            .replace('\\', "/");
        code.push_str(&format!(
            "    ({url:?}, {:?}, include_bytes!({abs:?})),\n",
            content_type(url)
        ));
    }
    code.push_str("];\n");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("web_assets.rs");
    fs::write(out, code).expect("write web_assets.rs");
}

fn main() {
    // Link ESP-IDF (always required).
    embuild::espidf::sysenv::output();

    // Resolve configuration: process environment > .env > .env.example.
    let mut config: BTreeMap<String, String> = BTreeMap::new();
    for file in DOTENV_FILES {
        println!("cargo:rerun-if-changed={file}");
        for (key, value) in parse_dotenv(Path::new(file)) {
            config.entry(key).or_insert(value);
        }
    }
    for (key, value) in config.iter_mut() {
        println!("cargo:rerun-if-env-changed={key}");
        if let Ok(from_env) = env::var(key) {
            if !from_env.is_empty() {
                *value = from_env;
            }
        }
    }

    // Every key becomes a compile-time constant: `env!("WIFI_SSID")`.
    for (key, value) in &config {
        println!("cargo:rustc-env={key}={value}");
    }

    // ── feature: web ────────────────────────────────────────────────────────
    if env::var_os("CARGO_FEATURE_WEB").is_some() {
        embed_web_assets();
    }
    // ── end feature: web ────────────────────────────────────────────────────

    // ── feature: wifi ───────────────────────────────────────────────────────
    // Build scripts cannot use `#[cfg(feature = ..)]`; cargo exposes enabled
    // features as CARGO_FEATURE_* environment variables instead.
    if env::var_os("CARGO_FEATURE_WIFI").is_some() {
        for key in ["WIFI_SSID", "WIFI_PASSWORD"] {
            if !config.contains_key(key) {
                println!("cargo:warning={key} is not set: copy .env.example to .env");
                println!("cargo:rustc-env={key}=");
            }
        }
    }
    // ── end feature: wifi ───────────────────────────────────────────────────
}
