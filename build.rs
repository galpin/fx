use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::SystemTime;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

// Builds the same string as `examples/eval.rs`; a build script cannot share code with an example.
fn commit() -> Option<String> {
    let sha = git(&["rev-parse", "--short", "HEAD"])?;
    let dirty = if git(&["--no-optional-locks", "status", "--porcelain"])?.is_empty() {
        ""
    } else {
        "-dirty"
    };
    Some(format!("{sha}{dirty}"))
}

fn main() {
    let value = commit().unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string());
    println!("cargo:rustc-env=FX_COMMIT={value}");

    let head = git(&["rev-parse", "--git-path", "HEAD"]);
    let branch = git(&["symbolic-ref", "-q", "HEAD"])
        .and_then(|reference| git(&["rev-parse", "--git-path", &reference]));
    let index = git(&["rev-parse", "--git-path", "index"]);
    for path in [head, branch, index].into_iter().flatten() {
        println!("cargo:rerun-if-changed={path}");
    }

    page();
}

const PAGE: [&str; 7] = [
    "ui/src",
    "ui/index.html",
    "ui/package.json",
    "ui/package-lock.json",
    "ui/vite.config.ts",
    "ui/tsconfig.json",
    "ui/node_modules/.package-lock.json",
];

// `main` reruns this script whenever HEAD or the index changes, so `vite build` runs only when the source is newer than `ui/dist`.
fn page() {
    for path in PAGE {
        println!("cargo:rerun-if-changed={path}");
    }
    // npm rewrites node_modules/.package-lock.json on every install, so an older one means the lock file moved on.
    if newest(Path::new("ui/node_modules/.package-lock.json"))
        < newest(Path::new("ui/package-lock.json"))
    {
        npm(&["ci"]);
    }
    let source = PAGE.iter().map(|p| newest(Path::new(p))).max();
    if source > Some(newest(Path::new("ui/dist/index.html"))) {
        // Type errors are left to `just check`, so a half-edited page does not stop Rust builds.
        npm(&["exec", "--", "vite", "build"]);
    }
}

fn newest(path: &Path) -> SystemTime {
    let own = fs::metadata(path)
        .and_then(|m| m.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH);
    let children = fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| newest(&entry.path()));
    children.fold(own, SystemTime::max)
}

fn npm(args: &[&str]) {
    let status = Command::new("npm")
        .args(args)
        .current_dir("ui")
        .status()
        .expect("could not run npm; building fx needs Node.js and npm on PATH");
    assert!(status.success(), "`npm {}` failed in ui/", args.join(" "));
}
