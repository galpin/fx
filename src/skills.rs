use crate::project::Project;
use crate::report::Role;
use crate::roles;
use anyhow::{Result, bail};
use rust_embed::RustEmbed;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;

#[derive(RustEmbed)]
#[folder = "skills/"]
struct Bundled;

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
    let mut paths: Vec<PathBuf> = roles::get(role)
        .skills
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

    #[test]
    fn every_role_skill_is_bundled() {
        for definition in roles::all() {
            for name in &definition.skills {
                assert!(
                    Bundled::get(&format!("{name}/SKILL.md")).is_some(),
                    "{name} is missing from skills/"
                );
            }
        }
    }

    #[test]
    fn every_bundled_skill_a_prompt_names_is_in_its_roles_skills() {
        for definition in roles::all() {
            for name in definition.prompt.split('`').skip(1).step_by(2) {
                if Bundled::get(&format!("{name}/SKILL.md")).is_some() {
                    assert!(
                        definition.skills.iter().any(|s| s == name),
                        "{:?} names `{name}` but does not list it in its skills",
                        definition.role
                    );
                }
            }
        }
    }
}
