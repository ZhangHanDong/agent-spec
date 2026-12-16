use std::process::Command;

fn git_stdout(args: &[&str]) -> Option<String> {
    Command::new("git")
        .args(args)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

// Embed the compiler build identity for provenance manifests (v2 records the
// exact build a compilation ran under). No git -> the env stays unset and the
// runtime falls back to the literal `unknown`.
fn main() -> std::io::Result<()> {
    // This build script belongs only to crates/contract-tools. Its tests use
    // the original contracts, examples, and fixtures at the repository root.
    let root = std::fs::canonicalize("../..")?;
    println!("cargo:rustc-env=AGENT_SPEC_WORKSPACE={}", root.display());
    if let Some(head) = git_stdout(&["rev-parse", "--git-path", "HEAD"]) {
        println!("cargo:rerun-if-changed={head}");
    }
    if let Some(symbolic_head) = git_stdout(&["rev-parse", "--symbolic-full-name", "HEAD"])
        && symbolic_head != "HEAD"
        && let Some(branch_ref) = git_stdout(&["rev-parse", "--git-path", &symbolic_head])
    {
        let path = std::path::Path::new(&branch_ref);
        if path.is_file() {
            println!("cargo:rerun-if-changed={branch_ref}");
        } else {
            // Git may have packed the branch. Watching a missing loose ref makes
            // Cargo rebuild on every test. Also watch for a new loose ref.
            if let Some(packed) = git_stdout(&["rev-parse", "--git-path", "packed-refs"])
                && std::path::Path::new(&packed).is_file()
            {
                println!("cargo:rerun-if-changed={packed}");
            }
            if let Some(dir) = path.ancestors().find(|p| p.is_dir()) {
                println!("cargo:rerun-if-changed={}", dir.display());
            }
        }
    }
    if let Some(commit) = git_stdout(&["rev-parse", "HEAD"]) {
        println!("cargo:rustc-env=AGENT_SPEC_BUILD_COMMIT={commit}");
    }
    Ok(())
}
