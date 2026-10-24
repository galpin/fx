use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

// Builds the same string as `examples/eval.rs`; a build script cannot share code with an example.
fn commit() -> Option<String> {
    let sha = git(&["rev-parse", "--short", "HEAD"])?;
    let dirty = if git(&["status", "--porcelain"])?.is_empty() {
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
}
