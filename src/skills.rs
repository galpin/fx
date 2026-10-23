use crate::project::Project;
use crate::report::Role;
use anyhow::{Result, bail};
use rust_embed::RustEmbed;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

#[derive(RustEmbed)]
#[folder = "skills/"]
struct Bundled;

fn bundled(role: Role) -> &'static [&'static str] {
    match role {
        Role::Triager => &[
            "triage-issue",
            "how",
            "principle-minimize-reader-load",
            "unslop",
        ],
        Role::Proposer => &[
            "openspec-explore",
            "openspec-propose",
            "blast-radius",
            "sharpen",
            "principle-sequence-verifiable-units",
        ],
        Role::Builder => &[
            "openspec-apply-change",
            "tdd",
            "no-comments",
            "principle-fix-root-causes",
            "principle-subtract-before-you-add",
            "fix-merge-conflicts",
        ],
        Role::Verifier => &[
            "control-ui",
            "control-cli",
            "openspec-verify-change",
            "create-verification-skill",
            "maintain-verification-skill",
        ],
        Role::Reviewer => &[
            "interrogate",
            "ponytail-review",
            "thermo-nuclear-code-quality-review",
            "deslop",
            "blast-radius",
            "openspec-verify-change",
        ],
        Role::Lead => &["principle-attack-the-premise"],
        Role::Scribe => &["technical-writing", "unslop"],
    }
}

const PROJECT_DIRS: [&str; 4] = [
    ".claude/skills",
    ".cursor/skills",
    ".agents/skills",
    "skills",
];

// Writes the bundled skills out once for each set fx carries, and returns where they are.
fn installed(project: &Project) -> Result<PathBuf> {
    let mut hasher = DefaultHasher::new();
    for file in Bundled::iter() {
        file.hash(&mut hasher);
        if let Some(content) = Bundled::get(&file) {
            content.metadata.sha256_hash().hash(&mut hasher);
        }
    }
    let dir = project
        .home
        .join("skills")
        .join(format!("{:016x}", hasher.finish()));
    if dir.is_dir() {
        return Ok(dir);
    }
    let staging = dir.with_extension(format!("tmp{}", std::process::id()));
    for file in Bundled::iter() {
        let target = staging.join(file.as_ref());
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        if let Some(content) = Bundled::get(&file) {
            fs::write(target, content.data)?;
        }
    }
    // Another fx may have finished first; either copy will do.
    if let Err(e) = fs::rename(&staging, &dir) {
        fs::remove_dir_all(&staging)?;
        if !dir.is_dir() {
            return Err(e.into());
        }
    }
    Ok(dir)
}

// The SKILL.md of each skill a role follows: its bundled ones, then the project's `extra`.
pub fn for_role(project: &Project, role: Role, extra: &[String]) -> Result<Vec<PathBuf>> {
    let root = installed(project)?;
    let mut paths: Vec<PathBuf> = bundled(role)
        .iter()
        .map(|name| root.join(name).join("SKILL.md"))
        .collect();
    for name in extra {
        let found = PROJECT_DIRS
            .iter()
            .map(|dir| project.root.join(dir).join(name).join("SKILL.md"))
            .find(|p| p.is_file());
        match found {
            Some(path) => paths.push(path),
            None => bail!(
                "skill `{name}` in `roles` was not found in {}",
                PROJECT_DIRS.join(", ")
            ),
        }
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Role;

    #[test]
    fn every_role_skill_is_bundled() {
        for role in [
            Role::Triager,
            Role::Proposer,
            Role::Builder,
            Role::Verifier,
            Role::Reviewer,
            Role::Lead,
            Role::Scribe,
        ] {
            for name in bundled(role) {
                assert!(
                    Bundled::get(&format!("{name}/SKILL.md")).is_some(),
                    "{name} is missing from skills/"
                );
            }
        }
    }
}
