use crate::acp::{self, Reply, Unavailable};
use crate::drive::commit;
use crate::git::git;
use crate::log::{Cost, Event, FX, now};
use crate::report::{Finding, Outcome, Resolution, Role, Stage};
use crate::settings::{Agent, Tier};
use crate::{Ctx, out, roles, skills};
use anyhow::{Result, anyhow, bail};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::path::Path;
use std::time::Instant;

pub struct Ended {
    pub outcome: Outcome,
    pub summary: String,
    pub findings: Vec<Finding>,
    pub resolutions: Vec<Resolution>,
    pub head: String,
}

impl Ended {
    pub fn plain(outcome: Outcome, summary: impl Into<String>) -> Self {
        Ended {
            outcome,
            summary: summary.into(),
            findings: Vec::new(),
            resolutions: Vec::new(),
            head: String::new(),
        }
    }
}

pub trait Report: DeserializeOwned + Serialize {
    fn check(&self) -> Result<(), String>;
    fn ended(&self) -> Ended;
}

pub struct Job<'a> {
    pub issue: u64,
    pub role: Role,
    pub stage: Stage,
    pub tier: Tier,
    pub cwd: &'a Path,
    pub prompt: String,
    pub commit: Option<String>,
}

pub fn tier(ctx: &Ctx, role: Role) -> Tier {
    ctx.settings.settings.roles[&role]
        .tier
        .expect("the builder runs on the tier its proposal picked")
}

// A role's skills: its settings, then the project's verify skill when the role uses it.
pub fn skills(ctx: &Ctx, role: Role) -> Vec<String> {
    let settings = &ctx.settings.settings;
    let mut names = settings.roles[&role].skills.clone();
    if roles::get(role).verify_skill {
        names.extend(settings.verify.clone());
    }
    names
}

// The prompt's skills section: the role's skills as paths to read.
pub fn skill_list(ctx: &Ctx, role: Role) -> Result<String> {
    let paths = skills::resolve_all(&ctx.project, &skills(ctx, role))?;
    Ok(paths
        .iter()
        .map(|p| format!("- {}\n", p.display()))
        .collect())
}

// Runs one attempt on the first model of the job's tier whose agent starts. Ok(Err(reason)) means
// the bot got stuck, with its transcript named in the reason. Interrupting records the attempt,
// then returns an error.
pub fn run<T: Report>(ctx: &Ctx, job: Job) -> Result<Result<T, String>> {
    let attempt = next_attempt(ctx, job.issue)?;
    let stage = format!("{:?}", job.stage).to_lowercase();
    let transcript = ctx
        .project
        .transcript(job.issue, &format!("{attempt}-{stage}"))?;
    out::detail(&transcript.display().to_string());
    let started = Instant::now();
    let before = job.commit.as_ref().map(|_| head(job.cwd)).transpose()?;
    let (model, reply) = first_model(ctx, job.tier, |agent, model, _| {
        let mut retried = false;
        acp::converse(
            agent,
            model,
            job.cwd,
            &transcript,
            job.prompt.clone(),
            roles::get(job.role).read_only,
            None,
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
        )
    })?;
    let end =
        |ended: Ended, spent: &Reply| end_attempt(ctx, &job, attempt, model, started, ended, spent);
    let stuck = |reason: String| {
        Err(format!(
            "the {stage} bot got stuck on #{}: {reason}\ntranscript: {}",
            job.issue,
            transcript.display()
        ))
    };
    let reply = match reply {
        Ok(reply) => reply,
        Err(e) => {
            end(
                Ended::plain(Outcome::Stuck, format!("the agent failed: {e:#}")),
                &Reply::default(),
            )?;
            return Ok(stuck(format!("the agent failed: {e:#}")));
        }
    };
    if out::interrupted() {
        end(Ended::plain(Outcome::Interrupted, "interrupted"), &reply)?;
        bail!("interrupted");
    }
    if let Some(reason) = &reply.stopped {
        let reason = format!("the agent stopped: {reason}");
        end(Ended::plain(Outcome::Stuck, reason.clone()), &reply)?;
        return Ok(stuck(reason));
    }
    match accept::<T>(&reply.text) {
        Ok(report) => {
            let mut ended = report.ended();
            if let (Some(message), Some(before)) = (&job.commit, before) {
                commit(job.cwd, message)?;
                ended.head = kept_head(ctx, &job, attempt, &before)?;
            }
            end(ended, &reply)?;
            Ok(Ok(report))
        }
        Err(error) => {
            let reason = format!("no valid report: {error}");
            end(Ended::plain(Outcome::Stuck, reason.clone()), &reply)?;
            Ok(stuck(reason))
        }
    }
}

// The commit the attempt made, pinned under refs/fx/<issue>/<attempt> so it outlives the branch.
// Empty when the attempt made none or `keepAttempts` is off.
fn kept_head(ctx: &Ctx, job: &Job, attempt: u32, before: &str) -> Result<String> {
    let after = head(job.cwd)?;
    if after == before || !ctx.settings.settings.keep_attempts {
        return Ok(String::new());
    }
    git(
        job.cwd,
        &[
            "update-ref",
            &format!("refs/fx/{}/{attempt}", job.issue),
            &after,
        ],
    )?;
    Ok(after)
}

fn head(dir: &Path) -> Result<String> {
    git(dir, &["rev-parse", "HEAD"])
}

// Writes the attempt to the log and the ledger once it is over. `model` is `agent/model`.
pub fn end_attempt(
    ctx: &Ctx,
    job: &Job,
    attempt: u32,
    model: &str,
    started: Instant,
    ended: Ended,
    spent: &Reply,
) -> Result<()> {
    let (agent_name, model_name) = model.split_once('/').unwrap_or_default();
    let secs = started.elapsed().as_secs();
    let outcome = ended.outcome;
    ctx.log.append(
        job.issue,
        Event::AttemptStarted {
            attempt,
            stage: job.stage,
            role: job.role,
            model: model.to_string(),
        },
    )?;
    ctx.log.end_attempt(
        Event::AttemptEnded {
            attempt,
            outcome,
            summary: ended.summary,
            usd: spent.cost,
            secs,
            fx: FX.to_string(),
            findings: ended.findings,
            resolutions: ended.resolutions,
            head: ended.head,
            tokens: spent.tokens,
            model_id: spent.model_id.clone(),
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
            usd: spent.cost,
            secs,
            outcome,
            fx: FX.to_string(),
            tokens: spent.tokens,
            model_id: spent.model_id.clone(),
        },
    )
}

// Converses with the first model of `tier` whose agent starts, and returns that model with how the
// conversation went. `converse` is given the agent, the model's name and the whole `agent/model`.
pub fn first_model<T>(
    ctx: &Ctx,
    tier: Tier,
    mut converse: impl FnMut(&Agent, &str, &str) -> Result<T>,
) -> Result<(&str, Result<T>)> {
    let settings = &ctx.settings.settings;
    let mut unavailable = Vec::new();
    for model in settings.tiers.models(tier) {
        if out::interrupted() {
            bail!("interrupted");
        }
        let (agent, name) = model
            .split_once('/')
            .ok_or_else(|| anyhow!("model `{model}` must be `agent/model`"))?;
        match converse(&settings.agents[agent], name, model) {
            Err(e) if e.downcast_ref::<Unavailable>().is_some() => {
                unavailable.push(format!("{model}: {e:#}"));
            }
            reply => return Ok((model, reply)),
        }
    }
    bail!(
        "the coding agent does not start for any model in the `{}` tier:\n{}\nInstall the agent and sign in to it, or fix the tier's `models` with `fx settings`.",
        tier.name(),
        unavailable.join("\n")
    )
}

pub fn next_attempt(ctx: &Ctx, issue: u64) -> Result<u32> {
    let last = ctx
        .log
        .events(issue)?
        .iter()
        .filter_map(|e| match e {
            Event::AttemptStarted { attempt, .. } => Some(*attempt),
            _ => None,
        })
        .max();
    Ok(last.map_or(1, |a| a + 1))
}

fn accept<T: Report>(text: &str) -> Result<T, String> {
    let (_, block) = json_block(text)?;
    let report: T = serde_json::from_str(&block).map_err(|e| e.to_string())?;
    let sent: serde_json::Value = serde_json::from_str(&block).map_err(|e| e.to_string())?;
    let kept = serde_json::to_value(&report).map_err(|e| e.to_string())?;
    if let Some((path, expected)) = unknown_field(&sent, &kept, "") {
        return Err(format!(
            "unknown field `{path}`, expected one of {expected}"
        ));
    }
    report.check()?;
    Ok(report)
}

// Report types the log stores read leniently, so a report's strictness is checked here: the path of
// the first key in `sent` that the parsed report does not serialize back, with the fields that
// level of the report has.
fn unknown_field(
    sent: &serde_json::Value,
    kept: &serde_json::Value,
    path: &str,
) -> Option<(String, String)> {
    use serde_json::Value::{Array, Object};
    match (sent, kept) {
        (Object(sent), Object(kept)) => sent.iter().find_map(|(key, value)| {
            let path = if path.is_empty() {
                key.clone()
            } else {
                format!("{path}.{key}")
            };
            match kept.get(key) {
                Some(kept) => unknown_field(value, kept, &path),
                None => Some((
                    path,
                    kept.keys()
                        .map(|k| format!("`{k}`"))
                        .collect::<Vec<_>>()
                        .join(", "),
                )),
            }
        }),
        (Array(sent), Array(kept)) => sent
            .iter()
            .zip(kept)
            .enumerate()
            .find_map(|(i, (sent, kept))| unknown_field(sent, kept, &format!("{path}.{i}"))),
        _ => None,
    }
}

// The text before a reply's last fenced json block, and the block. Fences count only on lines of
// their own, since a string inside the json may quote markdown with fences of its own.
pub fn json_block(text: &str) -> Result<(String, String), String> {
    let lines: Vec<&str> = text.lines().collect();
    let fence = lines
        .iter()
        .rposition(|l| l.trim().eq_ignore_ascii_case("```json"))
        .ok_or("no fenced json block")?;
    let end = fence
        + 1
        + lines[fence + 1..]
            .iter()
            .position(|l| l.trim() == "```")
            .ok_or("unterminated json block")?;
    Ok((
        lines[..fence].join("\n").trim_end().to_string(),
        lines[fence + 1..end].join("\n"),
    ))
}

// Fills `{{name}}` placeholders in one pass, so text that goes in is never read as a placeholder.
pub fn render(template: &str, values: &[(&str, &str)]) -> String {
    let mut text = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find("{{") {
        text.push_str(&rest[..open]);
        let after = &rest[open + 2..];
        let close = after
            .find("}}")
            .expect("a prompt has an unclosed placeholder");
        let name = &after[..close];
        let value = values
            .iter()
            .find(|(n, _)| *n == name)
            .unwrap_or_else(|| panic!("a prompt's placeholder `{name}` was not given"));
        text.push_str(value.1);
        rest = &after[close + 2..];
    }
    text.push_str(rest);
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Deserialize, Serialize)]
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
            Ended::plain(Outcome::Done, self.text.clone())
        }
    }

    #[test]
    fn accepts_the_last_json_block_and_checks_it() {
        let reply = "Here:\n```json\n{\"text\": \"first\"}\n```\nThen:\n```JSON\n{\"text\": \"a ``` b\"}\n```\n";
        assert_eq!(accept::<Note>(reply).unwrap().text, "a ``` b");
        assert_eq!(
            accept::<Note>("none").err().unwrap(),
            "no fenced json block"
        );
        let empty = "```json\n{\"text\": \"\"}\n```";
        assert_eq!(accept::<Note>(empty).err().unwrap(), "text is empty");
    }

    fn reply(json: &str) -> String {
        format!("```json\n{json}\n```")
    }

    #[test]
    fn rejects_unknown_fields_in_every_report_the_log_stores() {
        let verdict = r#"{"state":"not_planned","kind":"bug","summary":"s","sub_issues":[]}"#;
        let question = r#"{"state":"not_planned","kind":"bug","summary":"s","questions":[{"question":"q","extra":1}]}"#;
        let finding = r#"{"outcome":"findings","summary":"s","findings":[{"file":"f","problem":"p","fix":"x","extra":1}]}"#;
        let resolution = r#"{"outcome":"done","summary":"s","resolutions":[{"resolution":"fixed","finding":1,"extra":1}]}"#;
        let call = r#"{"tool":"give_up","reason":"r","extra":1}"#;
        let verdicts = [(verdict, "sub_issues"), (question, "questions.0.extra")];
        for (json, field) in verdicts {
            let error = accept::<crate::report::Verdict>(&reply(json));
            assert!(
                error
                    .err()
                    .unwrap()
                    .contains(&format!("unknown field `{field}`"))
            );
        }
        let steps = [
            (finding, "findings.0.extra"),
            (resolution, "resolutions.0.extra"),
        ];
        for (json, field) in steps {
            let error = accept::<crate::report::Step>(&reply(json));
            assert!(
                error
                    .err()
                    .unwrap()
                    .contains(&format!("unknown field `{field}`"))
            );
        }
        let error = accept::<crate::report::LeadCall>(&reply(call))
            .err()
            .unwrap();
        assert!(error.contains("unknown field `extra`"));
        assert!(error.contains("expected one of `tool`, `reason`"));
    }

    #[test]
    fn names_the_valid_fields_of_a_rejected_report() {
        let verdict = r#"{"state":"not_planned","kind":"bug","summary":"s","sub_issues":[]}"#;
        let error = accept::<crate::report::Verdict>(&reply(verdict))
            .err()
            .unwrap();
        assert!(error.contains("unknown field `sub_issues`, expected one of `"));
        assert!(error.contains("`state`"));
        assert!(error.contains("`summary`"));
    }

    #[test]
    fn accepts_valid_reports() {
        let verdict = r#"{"state":"not_planned","kind":"bug","summary":"s"}"#;
        assert!(accept::<crate::report::Verdict>(&reply(verdict)).is_ok());
        let step = r#"{"outcome":"done","summary":"s","findings":[{"file":"f","problem":"p","fix":"x"}],"resolutions":[{"resolution":"fixed","finding":1}]}"#;
        assert!(accept::<crate::report::Step>(&reply(step)).is_ok());
        let call = r#"{"tool":"give_up","reason":"r"}"#;
        assert!(accept::<crate::report::LeadCall>(&reply(call)).is_ok());
    }

    #[test]
    fn fills_placeholders_once() {
        assert_eq!(
            render(
                "#{{n}}: {{t}}",
                &[("n", "12"), ("t", "uses ${{ secrets.X }}")]
            ),
            "#12: uses ${{ secrets.X }}"
        );
    }
}
