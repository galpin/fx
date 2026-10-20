use crate::acp::{self, Unavailable};
use crate::log::{Cost, Event, now};
use crate::report::{Finding, Outcome, Resolution, Role, Stage};
use crate::settings::Tier;
use crate::{Ctx, out, skills};
use anyhow::{Result, anyhow, bail};
use serde::de::DeserializeOwned;
use std::path::Path;
use std::time::Instant;

// What an attempt's report says about how it went, for its `AttemptEnded`.
pub struct Ended {
    pub outcome: Outcome,
    pub summary: String,
    pub findings: Vec<Finding>,
    pub resolutions: Vec<Resolution>,
}

pub trait Report: DeserializeOwned {
    fn check(&self) -> Result<(), String>;
    fn ended(&self) -> Ended;
}

pub struct Job<'a> {
    pub issue: u64,
    pub role: Role,
    pub stage: Stage,
    pub tier: Tier,
    pub cwd: &'a Path,
    pub brief: String,
}

pub fn default_tier(role: Role) -> Tier {
    match role {
        Role::Scribe => Tier::Cheap,
        Role::Lead => Tier::Strong,
        _ => Tier::Standard,
    }
}

// The tier a role runs on: the settings' choice, or factory's.
pub fn tier(ctx: &Ctx, role: Role) -> Tier {
    ctx.settings
        .settings
        .roles
        .get(&role)
        .and_then(|r| r.tier)
        .unwrap_or_else(|| default_tier(role))
}

// The brief's skills section: the role's bundled skills, then the project's, as paths to read.
pub fn skill_list(ctx: &Ctx, role: Role) -> Result<String> {
    let extra = ctx
        .settings
        .settings
        .roles
        .get(&role)
        .map(|r| r.skills.clone())
        .unwrap_or_default();
    let paths = skills::for_role(&ctx.project, role, &extra)?;
    Ok(paths
        .iter()
        .map(|p| format!("- {}\n", p.display()))
        .collect())
}

// Runs one attempt: the first model of the job's tier whose agent starts. Returns the report, or
// None when the bot got stuck. Interrupting returns an error after the attempt is recorded.
pub fn run<T: Report>(ctx: &Ctx, job: Job) -> Result<Option<T>> {
    let settings = &ctx.settings.settings;
    let attempt = next_attempt(ctx, job.issue)?;
    let transcript = ctx
        .project
        .transcript(job.issue, &format!("{attempt}-{}", name(job.stage)))?;
    let mut unavailable = Vec::new();
    for model in settings.tiers.models(job.tier) {
        let (agent_name, model_name) = model
            .split_once('/')
            .ok_or_else(|| anyhow!("model `{model}` must be `agent/model`"))?;
        let agent = &settings.agents[agent_name];
        ctx.log.append(
            job.issue,
            Event::AttemptStarted {
                attempt,
                stage: job.stage,
                role: job.role,
                model: model.clone(),
            },
        )?;
        let started = Instant::now();
        let mut retried = false;
        let reply = acp::converse(
            agent,
            model_name,
            job.cwd,
            &transcript,
            job.brief.clone(),
            |reply| {
                let error = accept::<T>(&reply.text).err()?;
                if retried {
                    return None;
                }
                retried = true;
                Some(format!(
                    "Your report was not accepted: {error}\nReply again, ending with the corrected fenced json block."
                ))
            },
        );
        let end = |outcome: Outcome, summary: String, usd: f64, ended: Option<Ended>| {
            let ended = ended.unwrap_or(Ended {
                outcome,
                summary,
                findings: Vec::new(),
                resolutions: Vec::new(),
            });
            let secs = started.elapsed().as_secs();
            ctx.log.end_attempt(
                Event::AttemptEnded {
                    attempt,
                    outcome: ended.outcome,
                    summary: ended.summary,
                    usd,
                    secs,
                    findings: ended.findings,
                    resolutions: ended.resolutions,
                },
                Cost {
                    at: now(),
                    project: ctx.log.project().to_string(),
                    issue: job.issue,
                    attempt,
                    stage: job.stage,
                    role: job.role,
                    agent: agent_name.to_string(),
                    model: model_name.to_string(),
                    tier: job.tier,
                    usd,
                    secs,
                    outcome: ended.outcome,
                },
            )
        };
        let reply = match reply {
            Err(e) if e.downcast_ref::<Unavailable>().is_some() => {
                end(Outcome::Stuck, format!("unavailable: {e:#}"), 0.0, None)?;
                unavailable.push(format!("{model}: {e:#}"));
                continue;
            }
            reply => reply?,
        };
        if out::interrupted() {
            end(Outcome::Interrupted, "interrupted".into(), reply.cost, None)?;
            bail!("interrupted");
        }
        if let Some(reason) = reply.stopped {
            end(
                Outcome::Stuck,
                format!("the agent stopped: {reason}"),
                reply.cost,
                None,
            )?;
            return Ok(None);
        }
        return match accept::<T>(&reply.text) {
            Ok(report) => {
                end(
                    Outcome::Done,
                    String::new(),
                    reply.cost,
                    Some(report.ended()),
                )?;
                Ok(Some(report))
            }
            Err(error) => {
                end(
                    Outcome::Stuck,
                    format!("no valid report: {error}"),
                    reply.cost,
                    None,
                )?;
                Ok(None)
            }
        };
    }
    bail!(
        "no model in the `{}` tier could run:\n{}",
        job.tier.name(),
        unavailable.join("\n")
    )
}

fn next_attempt(ctx: &Ctx, issue: u64) -> Result<u32> {
    let started = ctx
        .log
        .events(issue)?
        .iter()
        .filter_map(|e| match e {
            Event::AttemptStarted { attempt, .. } => Some(*attempt),
            _ => None,
        })
        .max();
    Ok(started.map_or(1, |a| a + 1))
}

fn name(stage: Stage) -> &'static str {
    match stage {
        Stage::Triage => "triage",
        Stage::Shape => "shape",
        Stage::Build => "build",
        Stage::Fix => "fix",
        Stage::Verify => "verify",
        Stage::Review => "review",
        Stage::Lead => "lead",
        Stage::Message => "message",
        Stage::Init => "init",
    }
}

// The last fenced json block of a reply, parsed and checked. Fences count only on lines of their
// own, since a string inside the json may quote markdown with fences of its own.
fn accept<T: Report>(text: &str) -> Result<T, String> {
    let lines: Vec<&str> = text.lines().collect();
    let start = lines
        .iter()
        .rposition(|l| l.trim() == "```json")
        .ok_or("no fenced json block")?
        + 1;
    let end = start
        + lines[start..]
            .iter()
            .position(|l| l.trim() == "```")
            .ok_or("unterminated json block")?;
    let report: T =
        serde_json::from_str(&lines[start..end].join("\n")).map_err(|e| e.to_string())?;
    report.check()?;
    Ok(report)
}

// Fills `{{name}}` placeholders in a brief.
pub fn render(template: &str, values: &[(&str, &str)]) -> String {
    let mut text = template.to_string();
    for (name, value) in values {
        text = text.replace(&format!("{{{{{name}}}}}"), value);
    }
    debug_assert!(
        !text.contains("{{"),
        "a placeholder was left unfilled:\n{text}"
    );
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Note {
        text: String,
    }

    impl Report for Note {
        fn check(&self) -> Result<(), String> {
            if self.text.is_empty() {
                return Err("text is empty".into());
            }
            Ok(())
        }

        fn ended(&self) -> Ended {
            Ended {
                outcome: Outcome::Done,
                summary: self.text.clone(),
                findings: Vec::new(),
                resolutions: Vec::new(),
            }
        }
    }

    #[test]
    fn accepts_the_last_json_block_and_checks_it() {
        let reply = "Here:\n```json\n{\"text\": \"first\"}\n```\nThen:\n```json\n{\"text\": \"a ``` b\"}\n```\n";
        assert_eq!(accept::<Note>(reply).unwrap().text, "a ``` b");
        assert_eq!(
            accept::<Note>("none").err().unwrap(),
            "no fenced json block"
        );
        let empty = "```json\n{\"text\": \"\"}\n```";
        assert_eq!(accept::<Note>(empty).err().unwrap(), "text is empty");
    }

    #[test]
    fn fills_placeholders() {
        assert_eq!(
            render("#{{n}}: {{t}}", &[("n", "12"), ("t", "x")]),
            "#12: x"
        );
    }
}
