use crate::report::{Role, Stage};
use crate::settings::Tier;
use crate::{Ctx, bot, costs::name, out};
use anyhow::{Result, anyhow};
use rust_embed::RustEmbed;
use serde::{Deserialize, Deserializer};
use std::sync::LazyLock;

#[derive(RustEmbed)]
#[folder = "roles/"]
struct Files;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Definition {
    pub role: Role,
    // None for the builder, which runs on the tier the proposer picked.
    #[serde(deserialize_with = "tier")]
    pub tier: Option<Tier>,
    pub read_only: bool,
    pub verify_skill: bool,
    pub skills: Vec<String>,
    #[serde(skip)]
    pub prompt: String,
}

const CHANGE: [(Role, &[Stage]); 8] = [
    (Role::Triager, &[Stage::Triage]),
    (Role::Proposer, &[Stage::Propose]),
    (Role::Builder, &[Stage::Build, Stage::Fix]),
    (Role::Verifier, &[Stage::Verify]),
    (Role::Reviewer, &[Stage::Review]),
    (Role::Lead, &[Stage::Lead]),
    (Role::Scribe, &[Stage::Message]),
    (Role::Explorer, &[Stage::Explore]),
];
const INIT: [(Role, &[Stage]); 2] = [
    (Role::InitChecks, &[Stage::Init]),
    (Role::InitVerifySkill, &[Stage::Init]),
];

static ALL: LazyLock<Vec<Definition>> = LazyLock::new(|| {
    CHANGE
        .iter()
        .chain(&INIT)
        .map(|(role, _)| load(*role))
        .collect()
});

fn tier<'de, D: Deserializer<'de>>(d: D) -> std::result::Result<Option<Tier>, D::Error> {
    use serde::de::IntoDeserializer;
    let name = String::deserialize(d)?;
    if name == "proposer" {
        return Ok(None);
    }
    Tier::deserialize(IntoDeserializer::<D::Error>::into_deserializer(name)).map(Some)
}

fn load(role: Role) -> Definition {
    let file = format!("{}.md", name(&role));
    let data = Files::get(&file).unwrap_or_else(|| panic!("roles/{file} is missing"));
    let text = String::from_utf8(data.data.into_owned()).expect("a role file is UTF-8");
    parse(&text).unwrap_or_else(|e| panic!("roles/{file}: {e}"))
}

fn parse(text: &str) -> Result<Definition, String> {
    let (front, prompt) = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .ok_or("no front matter between `---` lines")?;
    let mut definition: Definition = serde_yaml_ng::from_str(front).map_err(|e| e.to_string())?;
    definition.prompt = prompt.to_string();
    Ok(definition)
}

pub fn all() -> &'static [Definition] {
    &ALL
}

pub fn get(role: Role) -> &'static Definition {
    ALL.iter()
        .find(|d| d.role == role)
        .expect("every role has a definition")
}

pub fn show(ctx: &Ctx, role: Option<&str>) -> Result<()> {
    let Some(wanted) = role else {
        list(ctx);
        return Ok(());
    };
    let definition = ALL
        .iter()
        .find(|d| name(&d.role) == wanted)
        .ok_or_else(|| {
            let names: Vec<String> = ALL.iter().map(|d| name(&d.role)).collect();
            anyhow!(
                "there is no role `{wanted}`; the roles are {}",
                names.join(", ")
            )
        })?;
    print!("{}", front_matter(ctx, definition));
    print!("{}", definition.prompt);
    Ok(())
}

fn front_matter(ctx: &Ctx, definition: &Definition) -> String {
    let tier = match definition.tier {
        None => "proposer",
        Some(_) => bot::tier(ctx, definition.role).name(),
    };
    let mut text = format!(
        "---\nrole: {}\ntier: {tier}\nread_only: {}\nverify_skill: {}\nskills:\n",
        name(&definition.role),
        definition.read_only,
        definition.verify_skill
    );
    for skill in &ctx.settings.settings.roles[&definition.role].skills {
        text.push_str(&format!("  - {skill}\n"));
    }
    text.push_str("---\n");
    text
}

fn list(ctx: &Ctx) {
    let row = |(role, stages): &(Role, &[Stage])| -> [String; 5] {
        let stages: Vec<String> = stages.iter().map(name).collect();
        let (tier, models) = match get(*role).tier {
            None => ("proposer".to_string(), String::new()),
            Some(_) => {
                let tier = bot::tier(ctx, *role);
                let models = ctx.settings.settings.tiers.models(tier).join(", ");
                (tier.name().to_string(), models)
            }
        };
        let skills = bot::skills(ctx, *role);
        [
            name(role),
            stages.join(", "),
            tier,
            models,
            skills.join(", "),
        ]
    };
    let header = ["ROLE", "STAGE", "TIER", "MODELS", "SKILLS"].map(String::from);
    let change: Vec<[String; 5]> = CHANGE.iter().map(row).collect();
    let init: Vec<[String; 5]> = INIT.iter().map(row).collect();
    let mut widths = [0; 5];
    for cells in std::iter::once(&header).chain(&change).chain(&init) {
        for (width, cell) in widths.iter_mut().zip(cells) {
            *width = (*width).max(cell.chars().count());
        }
    }
    out::row(&header, &widths, "", false);
    for cells in &change {
        out::row(cells, &widths, "", false);
    }
    println!();
    out::heading("At fx init");
    for cells in &init {
        out::row(cells, &widths, "", false);
    }
    let limits = ctx.settings.settings.limits;
    println!();
    println!(
        "Limits: {} fix steps for a failing check, {} lead steps",
        limits.fixes, limits.lead_steps
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_role_file_loads_as_its_own_role() {
        assert_eq!(Files::iter().count(), CHANGE.len() + INIT.len());
        for (role, _) in CHANGE.iter().chain(&INIT) {
            assert_eq!(get(*role).role, *role);
        }
    }

    #[test]
    fn a_definition_must_be_complete_and_known() {
        let missing = "---\nrole: scribe\ntier: cheap\nread_only: false\nskills: []\n---\nhi";
        assert!(parse(missing).err().unwrap().contains("verify_skill"));
        let unknown = "---\nrole: scribe\ntier: cheap\nread_only: false\nverify_skill: false\nskills: []\nmodel: x\n---\nhi";
        assert!(parse(unknown).err().unwrap().contains("model"));
        let bad_tier = "---\nrole: scribe\ntier: huge\nread_only: false\nverify_skill: false\nskills: []\n---\nhi";
        assert!(parse(bad_tier).is_err());
        assert!(parse("hi").is_err());
    }

    #[test]
    fn reads_the_prompt_after_the_front_matter() {
        let text = "---\nrole: builder\ntier: proposer\nread_only: false\nverify_skill: false\nskills: [tdd]\n---\nBuild {{it}}.\n";
        let definition = parse(text).unwrap();
        assert_eq!(definition.tier, None);
        assert_eq!(definition.skills, ["tdd"]);
        assert_eq!(definition.prompt, "Build {{it}}.\n");
    }
}
