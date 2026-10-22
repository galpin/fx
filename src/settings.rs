use crate::project::Project;
use crate::report::Role;
use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub setup: String,
    pub checks: Map<String, Value>,
    pub verify: Option<String>,
    pub roles: BTreeMap<Role, RoleSettings>,
    pub checkpoints: Checkpoints,
    pub agents: BTreeMap<String, Agent>,
    pub tiers: Tiers,
    pub limit: u32,
}

#[derive(Deserialize, Default, Clone)]
#[serde(deny_unknown_fields)]
pub struct RoleSettings {
    #[serde(default)]
    pub skills: Vec<String>,
    pub tier: Option<Tier>,
}

#[derive(Deserialize, Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Cheap,
    Standard,
    Strong,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum Checkpoints {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "after build")]
    AfterBuild,
}

#[derive(Deserialize, Clone)]
#[serde(deny_unknown_fields)]
pub struct Agent {
    pub command: String,
    pub mode: Option<String>,
    #[serde(default)]
    pub meta: Map<String, Value>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tiers {
    pub cheap: Vec<String>,
    pub standard: Vec<String>,
    pub strong: Vec<String>,
}

impl Tier {
    pub fn name(self) -> &'static str {
        match self {
            Tier::Cheap => "cheap",
            Tier::Standard => "standard",
            Tier::Strong => "strong",
        }
    }
}

impl Tiers {
    pub fn models(&self, tier: Tier) -> &[String] {
        match tier {
            Tier::Cheap => &self.cheap,
            Tier::Standard => &self.standard,
            Tier::Strong => &self.strong,
        }
    }
}

impl Settings {
    // The checks in the order the file gives them, as (name, command).
    pub fn checks(&self) -> Vec<(&str, &str)> {
        self.checks
            .iter()
            .filter_map(|(name, command)| Some((name.as_str(), command.as_str()?)))
            .collect()
    }
}

// Where each value came from, for `fx settings`.
pub struct Layer {
    pub name: &'static str,
    pub file: Option<PathBuf>,
    pub value: Value,
}

pub struct Loaded {
    pub settings: Settings,
    pub layers: Vec<Layer>,
    pub merged: Value,
}

fn defaults() -> Value {
    json!({
        "setup": "",
        "checks": {},
        "verify": null,
        "roles": {},
        "checkpoints": "none",
        "limit": 2,
        "agents": {
            "claude": {
                "command": "npx -y @agentclientprotocol/claude-agent-acp@0.89.1",
                "mode": "default",
                // Project settings only, and no AskUserQuestion, since nobody watches a bot to answer it.
                "meta": { "claudeCode": { "options": {
                    "settingSources": ["project"],
                    "disallowedTools": ["AskUserQuestion"]
                }}}
            }
        },
        "tiers": {
            "cheap": ["claude/haiku"],
            "standard": ["claude/sonnet"],
            "strong": ["claude/opus"]
        }
    })
}

pub fn load(project: &Project) -> Result<Loaded> {
    let mut layers = vec![Layer {
        name: "factory",
        file: None,
        value: defaults(),
    }];
    for (name, file) in [
        ("repository", project.root.join(".factory/settings.jsonc")),
        ("user", project.home.join("settings.jsonc")),
        ("project", project.dir().join("settings.jsonc")),
    ] {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        let value = jsonc_parser::parse_to_serde_value::<Value>(&text, &JSONC)
            .map_err(|e| anyhow!("{e}"))
            .with_context(|| format!("reading {}", file.display()))?;
        if !value.is_object() {
            bail!("{} must hold one JSON object", file.display());
        }
        layers.push(Layer {
            name,
            file: Some(file),
            value,
        });
    }
    let mut merged = Value::Null;
    for layer in &layers {
        merge(&mut merged, layer.value.clone());
    }
    let settings: Settings = serde_json::from_value(merged.clone()).with_context(|| {
        let files: Vec<String> = layers
            .iter()
            .filter_map(|l| l.file.as_ref().map(|f| f.display().to_string()))
            .collect();
        format!("settings in {}", files.join(", "))
    })?;
    if let Some((name, _)) = settings.checks.iter().find(|(_, c)| !c.is_string()) {
        bail!("check `{name}` must be a command, as a string");
    }
    if settings.limit == 0 {
        bail!("`limit` must be at least 1");
    }
    for tier in [Tier::Cheap, Tier::Standard, Tier::Strong] {
        let models = settings.tiers.models(tier);
        if models.is_empty() {
            bail!("`tiers.{}` needs at least one `agent/model`", tier.name());
        }
        for model in models {
            let agent = model.split_once('/').map(|(agent, _)| agent);
            if !agent.is_some_and(|a| settings.agents.contains_key(a)) {
                bail!("model `{model}` must be `agent/model`, naming an agent in `agents`");
            }
        }
    }
    Ok(Loaded {
        settings,
        layers,
        merged,
    })
}

// JSON with comments and trailing commas, as VS Code reads its settings, and nothing looser.
pub(crate) const JSONC: jsonc_parser::ParseOptions = jsonc_parser::ParseOptions {
    allow_comments: true,
    allow_trailing_commas: true,
    allow_loose_object_property_names: false,
    allow_missing_commas: false,
    allow_single_quoted_strings: false,
    allow_hexadecimal_numbers: false,
    allow_unary_plus_numbers: false,
    allow_bare_decimal_point_numbers: false,
    allow_non_finite_numbers: false,
    allow_extended_string_escapes: false,
};

fn merge(base: &mut Value, layer: Value) {
    match (base, layer) {
        (Value::Object(base), Value::Object(layer)) => {
            for (key, value) in layer {
                match base.get_mut(&key) {
                    Some(slot) => merge(slot, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (base, layer) => *base = layer,
    }
}

pub fn show(loaded: &Loaded) {
    let Some(merged) = loaded.merged.as_object() else {
        return;
    };
    for (key, value) in merged {
        let setters: Vec<&Layer> = loaded
            .layers
            .iter()
            .filter(|l| l.value.get(key).is_some())
            .collect();
        let Some(last) = setters.last() else { continue };
        let from = match &last.file {
            Some(file) => file.display().to_string(),
            None => "factory's default".into(),
        };
        let overrides = last.name != "repository" && setters.iter().any(|l| l.name == "repository");
        crate::out::setting(key, value, &from, overrides);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_merge_maps_and_replace_the_rest() {
        let mut base = json!({ "checks": { "test": "a" }, "tiers": { "cheap": ["claude/haiku"] } });
        merge(
            &mut base,
            json!({ "checks": { "types": "b" }, "tiers": { "cheap": ["codex/mini"] } }),
        );
        assert_eq!(
            base,
            json!({ "checks": { "test": "a", "types": "b" }, "tiers": { "cheap": ["codex/mini"] } })
        );
    }

    #[test]
    fn keeps_the_checks_in_the_files_order() {
        let mut value = defaults();
        merge(
            &mut value,
            json!({ "checks": { "types": "tsc", "lint": "eslint", "test": "vitest" } }),
        );
        let settings: Settings = serde_json::from_value(value).unwrap();
        assert_eq!(
            settings.checks(),
            [("types", "tsc"), ("lint", "eslint"), ("test", "vitest")]
        );
        assert_eq!(settings.limit, 2);
    }

    #[test]
    fn reads_jsonc_and_nothing_looser() {
        let read = |text: &str| jsonc_parser::parse_to_serde_value::<Value>(text, &JSONC);
        assert_eq!(
            read("{\n  // why\n  \"setup\": \"npm ci\", /* x */\n}").unwrap(),
            json!({ "setup": "npm ci" })
        );
        assert!(read("{ setup: 'npm ci' }").is_err());
    }

    #[test]
    fn refuses_an_unknown_key_and_a_model_without_an_agent() {
        let dir = std::env::temp_dir().join(format!("fx-settings-{}", std::process::id()));
        fs::create_dir_all(dir.join(".factory")).unwrap();
        let project = Project {
            root: dir.clone(),
            repo: "o/n".into(),
            home: dir.clone(),
        };
        let write = |text: &str| fs::write(dir.join(".factory/settings.jsonc"), text).unwrap();
        write("{ \"chekcs\": {} }");
        let error = load(&project).err().unwrap();
        assert!(format!("{error:#}").contains("chekcs"));
        write("{ \"roles\": { \"writer\": {} } }");
        assert!(load(&project).is_err());
        write("{ \"tiers\": { \"cheap\": [\"codex/mini\"] } }");
        let error = load(&project).err().unwrap();
        assert!(error.to_string().contains("codex/mini"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn refuses_the_old_shaper_role_and_names_proposer() {
        let dir = std::env::temp_dir().join(format!("fx-shaper-{}", std::process::id()));
        fs::create_dir_all(dir.join(".factory")).unwrap();
        let project = Project {
            root: dir.clone(),
            repo: "o/n".into(),
            home: dir.clone(),
        };
        fs::write(
            dir.join(".factory/settings.jsonc"),
            r#"{ "roles": { "shaper": { "tier": "strong" } } }"#,
        )
        .unwrap();
        let error = load(&project).err().unwrap();
        assert!(format!("{error:#}").contains("proposer"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn agent_env_merges_per_variable_and_refuses_a_number() {
        let dir = std::env::temp_dir().join(format!("fx-agent-env-{}", std::process::id()));
        fs::create_dir_all(dir.join(".factory")).unwrap();
        let project = Project {
            root: dir.clone(),
            repo: "o/n".into(),
            home: dir.clone(),
        };
        fs::write(
            dir.join(".factory/settings.jsonc"),
            r#"{ "agents": { "opencode": { "command": "opencode acp", "env": { "A": "1", "B": "repo" } } } }"#,
        )
        .unwrap();
        fs::write(
            dir.join("settings.jsonc"),
            r#"{ "agents": { "opencode": { "env": { "B": "user" } } } }"#,
        )
        .unwrap();
        let loaded = load(&project).unwrap();
        assert_eq!(
            loaded.settings.agents["opencode"].env,
            BTreeMap::from([("A".into(), "1".into()), ("B".into(), "user".into())])
        );
        fs::write(
            dir.join("settings.jsonc"),
            r#"{ "agents": { "opencode": { "env": { "B": 2 } } } }"#,
        )
        .unwrap();
        let error = load(&project).err().unwrap();
        assert!(format!("{error:#}").contains("settings.jsonc"));
        fs::remove_dir_all(dir).unwrap();
    }
}
