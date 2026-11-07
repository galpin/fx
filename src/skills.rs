use crate::project::Project;
use anyhow::{Result, anyhow};
use rust_embed::RustEmbed;
use std::fs;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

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
    // Unique to this call, since two threads of one fx may install at once.
    static STAGED: AtomicUsize = AtomicUsize::new(0);
    let staging = dir.with_extension(format!(
        "tmp{}-{}",
        std::process::id(),
        STAGED.fetch_add(1, Ordering::SeqCst)
    ));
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

pub fn is_bundled(name: &str) -> bool {
    Bundled::get(&format!("{name}/SKILL.md")).is_some()
}

pub fn bundled(name: &str) -> Option<Vec<u8>> {
    Bundled::get(&format!("{name}/SKILL.md")).map(|f| f.data.into_owned())
}

fn in_project(project: &Project, name: &str) -> Option<PathBuf> {
    PROJECT_DIRS
        .iter()
        .map(|dir| project.root.join(dir).join(name).join("SKILL.md"))
        .find(|p| p.is_file())
}

fn unknown(name: &str) -> anyhow::Error {
    anyhow!(
        "skill `{name}` was not found in {}, or among the bundled skills",
        PROJECT_DIRS.join(", ")
    )
}

// Settings can name a skill that only the project has; checking it writes nothing.
pub fn check(project: &Project, name: &str) -> Result<()> {
    if is_bundled(name) || in_project(project, name).is_some() {
        Ok(())
    } else {
        Err(unknown(name))
    }
}

// The SKILL.md for a name: the project's own folders first, then the bundled skills.
pub fn resolve(project: &Project, name: &str) -> Result<PathBuf> {
    if let Some(path) = in_project(project, name) {
        return Ok(path);
    }
    if is_bundled(name) {
        return Ok(installed(project)?.join(name).join("SKILL.md"));
    }
    Err(unknown(name))
}

pub fn resolve_all(project: &Project, names: &[String]) -> Result<Vec<PathBuf>> {
    names.iter().map(|name| resolve(project, name)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_skill_shadows_a_bundled_one_and_an_unknown_name_is_an_error() {
        let dir = std::env::temp_dir().join(format!("fx-skills-{}", std::process::id()));
        let own = dir.join(".claude/skills/tdd");
        fs::create_dir_all(&own).unwrap();
        fs::write(own.join("SKILL.md"), "ours").unwrap();
        let project = Project {
            root: dir.clone(),
            repo: "o/n".into(),
            home: dir.join("home"),
        };
        assert_eq!(resolve(&project, "tdd").unwrap(), own.join("SKILL.md"));
        let bundled = resolve(&project, "no-comments").unwrap();
        assert!(bundled.starts_with(dir.join("home/skills")));
        let error = resolve(&project, "nope").unwrap_err().to_string();
        assert!(
            error.contains("`nope`") && error.contains(".claude/skills"),
            "{error}"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn two_threads_can_install_the_bundled_skills_at_once() {
        let dir = std::env::temp_dir().join(format!("fx-skills-race-{}", std::process::id()));
        let project = Project {
            root: dir.clone(),
            repo: "o/n".into(),
            home: dir.join("home"),
        };
        std::thread::scope(|s| {
            let installs: Vec<_> = (0..4).map(|_| s.spawn(|| installed(&project))).collect();
            for install in installs {
                assert!(install.join().unwrap().unwrap().is_dir());
            }
        });
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn every_role_skill_is_bundled() {
        for definition in crate::roles::all() {
            for name in &definition.skills {
                assert!(is_bundled(name), "{name} is missing from skills/");
            }
        }
    }
}
