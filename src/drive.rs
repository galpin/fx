use crate::bot::{self, Ended, Job, Report};
use crate::change::{self, Change, Next};
use crate::gate;
use crate::gh::{self, Issue, Phase};
use crate::git::{self, git};
use crate::log::{self, ESTIMATE_METHOD, Estimate, Event, Log};
use crate::report::{self as reports, Kind, LeadCall, Outcome, Role, Stage, Triage};
use crate::settings::{Checkpoints, Tier};
use crate::{Ctx, merge, out, parent, roles, triage};
use anyhow::{Context, Result, bail};
use std::collections::HashMap;
use std::process::Command;

pub(crate) const CHECK_OUTPUT: usize = 4000;
const INVALID: &str = "`openspec validate --strict` fails on the proposal:";

impl Report for reports::Propose {
    fn check(&self) -> Result<(), String> {
        match (
            self.proposal.trim().is_empty(),
            self.explore.trim().is_empty(),
        ) {
            (true, true) => Err("`proposal` is required unless you set `explore`".into()),
            (false, false) => Err("set `proposal` or `explore`, not both".into()),
            _ => Ok(()),
        }
    }

    fn ended(&self) -> Ended {
        Ended::plain(Outcome::Done, self.summary.clone())
    }
}

impl Report for reports::Step {
    fn check(&self) -> Result<(), String> {
        match self.outcome {
            Outcome::Interrupted => Err("`outcome` must be done, findings or stuck".into()),
            Outcome::Findings if self.findings.is_empty() => {
                Err("`findings` is empty, so the outcome is done".into())
            }
            _ => Ok(()),
        }
    }

    fn ended(&self) -> Ended {
        Ended {
            outcome: self.outcome,
            summary: self.summary.clone(),
            findings: self.findings.clone(),
            resolutions: self.resolutions.clone(),
            head: String::new(),
        }
    }
}

impl Report for reports::Review {
    fn check(&self) -> Result<(), String> {
        reports::decided(self.spec, &self.spec_reason, self.human, &self.human_reason)
    }

    fn ended(&self) -> Ended {
        Ended {
            outcome: if self.findings.is_empty() {
                Outcome::Done
            } else {
                Outcome::Findings
            },
            summary: self.summary.clone(),
            findings: self.findings.clone(),
            resolutions: Vec::new(),
            head: String::new(),
        }
    }
}

impl Report for LeadCall {
    fn check(&self) -> Result<(), String> {
        if let LeadCall::AskYou { question } = self
            && let Some(r) = &question.recommended
            && !question.options.contains(r)
        {
            return Err(format!("recommended `{r}` is not one of its options"));
        }
        Ok(())
    }

    fn ended(&self) -> Ended {
        Ended::plain(Outcome::Done, describe(self))
    }
}

impl Report for reports::Message {
    fn check(&self) -> Result<(), String> {
        conventional(&self.message)
    }

    fn ended(&self) -> Ended {
        Ended::plain(
            Outcome::Done,
            self.message.lines().next().unwrap_or_default(),
        )
    }
}

// Checks a Conventional Commit header: `type(scope)!: subject`, under 72 characters.
pub fn conventional(message: &str) -> Result<(), String> {
    const TYPES: [&str; 11] = [
        "feat", "fix", "perf", "docs", "chore", "refactor", "test", "build", "ci", "style",
        "revert",
    ];
    let header = message.lines().next().unwrap_or_default();
    let Some((head, subject)) = header.split_once(": ") else {
        return Err(format!("`{header}` is not `type(scope): subject`"));
    };
    let kind = head.trim_end_matches('!');
    let kind = match kind.split_once('(') {
        Some((kind, scope)) if scope.ends_with(')') && scope.len() > 1 => kind,
        Some(_) => return Err(format!("`{head}` has a malformed scope")),
        None => kind,
    };
    if !TYPES.contains(&kind) {
        return Err(format!("`{kind}` is not one of {}", TYPES.join(", ")));
    }
    if subject.trim().is_empty() {
        return Err("the subject is empty".into());
    }
    if header.chars().count() > 72 {
        return Err("the header is longer than 72 characters".into());
    }
    Ok(())
}

fn describe(call: &LeadCall) -> String {
    match call {
        LeadCall::RunStep { goal } => format!("run a step: {goal}"),
        LeadCall::WaiveFinding { finding, reason } => format!("waive finding {finding}: {reason}"),
        LeadCall::AskYou { question } => format!("ask you: {}", question.question),
        LeadCall::GiveUp { reason } => format!("give up: {reason}"),
    }
}

// What the flags on this command answer yes to, so a prompt it reaches needs no terminal.
#[derive(Clone, Copy, Default)]
pub struct Answers {
    pub approve: bool,
    pub merge: bool,
}

pub fn go(
    ctx: &Ctx,
    number: u64,
    skip_approval: bool,
    approve: bool,
    yolo: bool,
    ask: bool,
) -> Result<()> {
    let answers = Answers {
        approve,
        merge: false,
    };
    let live = log::live(&ctx.log.events(number)?);
    if live && yolo {
        bail!("#{number} already has a change; run `fx go {number}` to continue it");
    }
    if live {
        if out::can_ask()
            && let Some(Next::Failed { reason }) =
                current(ctx, &ctx.log.events(number)?).map(|c| c.next)
            && !ask_about_failure(ctx, number, &reason)?
        {
            return Ok(());
        }
        return drive(
            ctx,
            number,
            skip_approval,
            answers,
            ctx.project.lock(number)?,
        );
    }
    if yolo {
        let lock = ctx.project.lock(number)?;
        start(ctx, &ctx.gh.view(number)?, true)?;
        return drive(ctx, number, false, answers, lock);
    }
    let issue = ctx.gh.view(number)?;
    let fresh = verdict(ctx, number)?.filter(|(_, basis)| *basis == triage::basis(&issue));
    let ready = fresh.is_some_and(|(v, _)| v.state == Triage::Ready);
    if !ready {
        let verdict = if ask {
            triage::settle(ctx, number)?
        } else {
            triage::triage(ctx, number)?
        };
        if verdict.state != Triage::Ready {
            return Ok(());
        }
    }
    let lock = ctx.project.lock(number)?;
    start(ctx, &ctx.gh.view(number)?, false)?;
    drive(ctx, number, skip_approval, answers, lock)
}

// Asks what to do with a failed change. True when it was resumed and should be driven.
fn ask_about_failure(ctx: &Ctx, number: u64, reason: &str) -> Result<bool> {
    out::failed(&format!("#{number} failed: {reason}"));
    match out::choose("What now?", &["resume with notes", "open", "drop", "later"]) {
        Some('r') => {
            let notes = out::ask("Notes for the lead:").unwrap_or_default();
            if notes.is_empty() {
                bail!("resuming #{number} needs notes on what to do differently");
            }
            decide(ctx, number, Decision::Resume(notes))?;
            Ok(true)
        }
        Some('o') => {
            println!("{}", ctx.project.worktree(number).display());
            Ok(false)
        }
        Some('d') => decide(ctx, number, Decision::Drop).map(|_| false),
        _ => Ok(false),
    }
}

pub fn diff(ctx: &Ctx, number: u64) -> Result<()> {
    let (base, worktree) = live_worktree(ctx, number, " to diff")?;
    let fork = git(&worktree, &["merge-base", &base, "HEAD"])?;
    git::show(&worktree, &["diff", &fork])
}

pub fn path(ctx: &Ctx, number: u64) -> Result<()> {
    let (_, worktree) = live_worktree(ctx, number, "")?;
    println!("{}", worktree.display());
    Ok(())
}

pub(crate) fn live_worktree(
    ctx: &Ctx,
    number: u64,
    purpose: &str,
) -> Result<(String, std::path::PathBuf)> {
    let events = ctx.log.events(number)?;
    let started = log::current(&events).first().filter(|_| log::live(&events));
    let Some(Event::Started { base, .. }) = started else {
        bail!("#{number} has no change{purpose}");
    };
    let worktree = ctx.project.worktree(number);
    if !worktree.is_dir() {
        bail!("#{number}'s worktree is missing; run `fx go {number}` to continue the change");
    }
    Ok((base.clone(), worktree))
}

pub fn merge(ctx: &Ctx, number: u64, yes: bool) -> Result<()> {
    let lock = ctx.project.lock(number)?;
    let events = ctx.log.events(number)?;
    match current(ctx, &events).map(|c| c.next) {
        Some(Next::Merge | Next::Merging) => {
            let answers = Answers {
                approve: false,
                merge: yes,
            };
            drive(ctx, number, false, answers, lock)
        }
        Some(Next::Gone) | None => bail!("#{number} has no change to merge"),
        Some(_) => bail!("#{number} is not ready to merge; run `fx go {number}` to continue it"),
    }
}

pub enum Decision {
    Approve,
    Revise(String),
    Resume(String),
    Drop,
    GoOn(String),
    Answer(String),
    Message(String),
    Merge,
}

impl Decision {
    pub fn name(&self) -> &'static str {
        match self {
            Decision::Approve => "approve",
            Decision::Revise(_) => "revise",
            Decision::Resume(_) => "resume",
            Decision::Drop => "drop",
            Decision::GoOn(_) => "go on",
            Decision::Answer(_) => "answer",
            Decision::Message(_) => "set the message of",
            Decision::Merge => "merge",
        }
    }
}

// The decision goes through the same recording as the prompt it stands in for.
pub fn decide(ctx: &Ctx, number: u64, decision: Decision) -> Result<()> {
    let lock = ctx.project.lock(number)?;
    let events = ctx.log.events(number)?;
    let Some(change) = current(ctx, &events).filter(|_| log::live(&events)) else {
        bail!("#{number} has no change");
    };
    if matches!(decision, Decision::Drop) {
        return drop_now(ctx, number, log::current(&events));
    }
    let issue = ctx.gh.view(number)?;
    let at = Steps {
        ctx,
        number,
        issue: &issue,
        change: &change,
        events: log::current(&events),
        answers: Answers::default(),
    };
    match (decision, &change.next) {
        (Decision::Approve, Next::Approve) => at.approve_now(),
        (Decision::Revise(notes), Next::Approve | Next::Checkpoint) => at.record_revision(notes),
        (Decision::Revise(notes), Next::Merge) => {
            at.record_revision(notes)?;
            at.mark_pull(false);
            Ok(())
        }
        (Decision::Resume(notes), Next::Failed { .. }) => at.record_resumed(notes),
        (Decision::GoOn(notes), Next::Checkpoint) => at.go_on(notes),
        (Decision::Answer(answer), Next::Ask { question }) => at.record_answer(question, answer),
        (Decision::Message(message), Next::Merge) => at.set_message(message).map(|_| ()),
        (Decision::Merge, Next::Merge | Next::Merging) => {
            let message = change
                .message
                .clone()
                .expect("a change ready to merge has its message");
            if at.land(&message)? {
                drive(ctx, number, false, Answers::default(), lock)?;
            }
            Ok(())
        }
        (decision, next) => {
            let (step, _, stop) = next.name();
            bail!(
                "cannot {} #{number}: it is at {}",
                decision.name(),
                stop.unwrap_or(step)
            )
        }
    }
}

pub fn drop(ctx: &Ctx, number: u64, yes: bool) -> Result<()> {
    let events = ctx.log.events(number)?;
    if !log::live(&events) {
        bail!("#{number} has no change to drop");
    }
    if !yes {
        if !out::can_ask() {
            out::waiting(&format!(
                "dropping #{number}'s change needs --yes without a terminal: fx drop {number} --yes"
            ));
            return Ok(());
        }
        if out::choose(&format!("Drop #{number}'s change?"), &["yes", "no"]) != Some('y') {
            return Ok(());
        }
    }
    let _lock = ctx.project.lock(number)?;
    drop_now(ctx, number, log::current(&events))
}

fn refuse_live(ctx: &Ctx, number: u64) -> Result<()> {
    if log::live(&ctx.log.events(number)?) {
        bail!("#{number} has a live change; drop it with `fx drop {number}`");
    }
    Ok(())
}

pub fn close(ctx: &Ctx, number: u64) -> Result<()> {
    refuse_live(ctx, number)?;
    if ctx.gh.view(number)?.phase() == Some(Phase::Queued) {
        ctx.gh.label(number, None, false, &[], &[])?;
    }
    ctx.gh.close(number)
}

pub fn confirm_close(ctx: &Ctx, number: u64) -> Result<()> {
    refuse_live(ctx, number)?;
    if !out::can_ask() {
        bail!("closing an issue needs you at a terminal to confirm");
    }
    if out::choose(&format!("Close #{number}?"), &["yes", "no"]) != Some('y') {
        return Ok(());
    }
    close(ctx, number)?;
    out::done(&format!("closed #{number} as not planned"));
    Ok(())
}

fn drop_now(ctx: &Ctx, number: u64, change: &[Event]) -> Result<()> {
    discard(ctx, number, change)?;
    ctx.gh
        .label(number, None, false, &[], &[])
        .or_else(|err| if gh::is_gone(&err) { Ok(()) } else { Err(err) })?;
    out::done(&format!("dropped #{number}'s change"));
    Ok(())
}

pub(crate) fn current(ctx: &Ctx, events: &[Event]) -> Option<Change> {
    let settings = &ctx.settings.settings;
    change::fold(
        log::current(events),
        settings.verify.is_some(),
        settings.checkpoints == Checkpoints::AfterBuild,
        settings.limits,
    )
}

fn discard(ctx: &Ctx, number: u64, change: &[Event]) -> Result<()> {
    if let Some(Event::Started { branch, .. }) = change.first() {
        remove_worktree(ctx, number, branch)?;
    }
    ctx.log.append(number, Event::Dropped)
}

pub(crate) fn remove_worktree(ctx: &Ctx, number: u64, branch: &str) -> Result<()> {
    let worktree = ctx.project.worktree(number);
    if worktree.exists() {
        git(
            &ctx.project.root,
            &["worktree", "remove", "--force", &worktree.to_string_lossy()],
        )?;
    }
    let _ = git(&ctx.project.root, &["branch", "-D", branch]);
    Ok(())
}

// The issue's latest verdict and its basis.
fn verdict(ctx: &Ctx, number: u64) -> Result<Option<(reports::Verdict, String)>> {
    Ok(ctx
        .log
        .events(number)?
        .into_iter()
        .rev()
        .find_map(|e| match e {
            Event::Triaged { verdict, basis } => Some((verdict, basis)),
            _ => None,
        }))
}

fn start(ctx: &Ctx, issue: &Issue, yolo: bool) -> Result<()> {
    let root = &ctx.project.root;
    let base = git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?;
    if base == "HEAD" {
        bail!("your checkout is not on a branch; check one out to build changes from");
    }
    let branch = format!("fx/{}-{}", issue.number, slug(&issue.title));
    let worktree = ctx.project.worktree(issue.number);
    remove_worktree(ctx, issue.number, &branch)?;
    let base_sha = git(root, &["rev-parse", &base])?;
    git(
        root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            &branch,
            &worktree.to_string_lossy(),
            &base_sha,
        ],
    )?;
    let setup = ctx.settings.settings.setup.trim();
    if !setup.is_empty() {
        out::step(&format!("setting up the worktree: {setup}"));
        let (ok, output) = shell(&worktree, setup)?;
        if !ok {
            remove_worktree(ctx, issue.number, &branch)?;
            bail!(
                "setup `{setup}` failed, so #{} was not started:\n{}",
                issue.number,
                tail(&output, CHECK_OUTPUT)
            );
        }
    }
    ctx.gh
        .label(issue.number, Some(Phase::Queued), false, &[], &[])?;
    ctx.log.append(
        issue.number,
        Event::Started {
            branch: branch.clone(),
            base,
            base_sha,
            yolo,
        },
    )?;
    out::detail(&format!("{branch} in {}", worktree.display()));
    Ok(())
}

fn drive(
    ctx: &Ctx,
    number: u64,
    skip_approval: bool,
    answers: Answers,
    _lock: std::fs::File,
) -> Result<()> {
    loop {
        if out::interrupted() {
            bail!("interrupted");
        }
        let events = ctx.log.events(number)?;
        let Some(change) = current(ctx, &events) else {
            bail!("#{number} has no change");
        };
        let issue = ctx.gh.view(number)?;
        let at = Steps {
            ctx,
            number,
            issue: &issue,
            change: &change,
            events: log::current(&events),
            answers,
        };
        let next = change.next.clone();
        let carry_on = match next.clone() {
            Next::Propose { notes } => at.propose(&notes)?,
            Next::Approve => at.approve(skip_approval)?,
            Next::Build => at.build(None, change.tier)?,
            Next::Step { goal, tier } => at.build(Some(&goal), tier)?,
            Next::Checks => at.checks()?,
            Next::Verify => at.verify()?,
            Next::Checkpoint => at.checkpoint()?,
            Next::Review => at.review()?,
            Next::Lead { trouble } => at.lead(&trouble)?,
            Next::Ask { question } => at.ask(&question)?,
            Next::Message => at.message()?,
            Next::Merge => at.merge()?,
            Next::Merging => at.land(
                change
                    .message
                    .as_deref()
                    .expect("a merging change has its message"),
            )?,
            Next::Failed { reason } => {
                ctx.gh
                    .label(issue.number, Some(Phase::Failed), false, &[], &[])?;
                bail!(
                    "#{number} failed: {reason}\nIts worktree is kept at {}; `fx drop {number}` throws it away.",
                    ctx.project.worktree(number).display()
                );
            }
            Next::Gone => false,
        };
        if !matches!(
            next,
            Next::Merge | Next::Merging | Next::Failed { .. } | Next::Gone
        ) {
            merge::publish(ctx, number, &issue.title)?;
        }
        if !carry_on {
            return Ok(());
        }
    }
}

// One step of a change. Each returns whether to carry on driving it.
pub(crate) struct Steps<'a> {
    pub(crate) ctx: &'a Ctx,
    pub(crate) number: u64,
    pub(crate) issue: &'a Issue,
    pub(crate) change: &'a Change,
    pub(crate) events: &'a [Event],
    pub(crate) answers: Answers,
}

impl Steps<'_> {
    pub(crate) fn worktree(&self) -> std::path::PathBuf {
        self.ctx.project.worktree(self.number)
    }

    pub(crate) fn label(&self, phase: Phase, needs_you: bool) -> Result<()> {
        self.ctx
            .gh
            .label(self.number, Some(phase), needs_you, &[], &[])
    }

    fn prompt(&self, role: Role, more: &[(&str, String)]) -> Result<String> {
        let (number, issue) = (
            self.number.to_string(),
            triage::issue_text_with_images(self.ctx, self.issue),
        );
        let skills = bot::skill_list(self.ctx, role)?;
        let design = match &self.change.proposal {
            Some(p) => format!(
                "The approved design is in `openspec/changes/{p}/`; a task it lists that the change misses is a finding."
            ),
            None => String::new(),
        };
        let mut values = vec![
            ("repo", self.ctx.project.repo.as_str()),
            ("number", number.as_str()),
            ("branch", self.change.branch.as_str()),
            ("base", self.change.base.as_str()),
            ("issue", issue.as_str()),
            ("skills", skills.as_str()),
            ("design", design.as_str()),
        ];
        values.extend(more.iter().map(|(k, v)| (*k, v.as_str())));
        Ok(bot::render(&roles::get(role).prompt, &values))
    }

    pub(crate) fn run<T: Report>(
        &self,
        role: Role,
        stage: Stage,
        tier: Tier,
        prompt: String,
    ) -> Result<Option<T>> {
        out::step(&format!(
            "{} #{} on {}",
            verb(stage),
            self.number,
            tier.name()
        ));
        let worktree = self.worktree();
        let commit = match stage {
            Stage::Propose => Some(format!("docs(openspec): propose #{}", self.number)),
            Stage::Build | Stage::Fix => {
                Some(format!("chore: work in progress on #{}", self.number))
            }
            _ => None,
        };
        let job = Job {
            issue: self.number,
            role,
            stage,
            tier,
            cwd: &worktree,
            prompt,
            commit,
        };
        match bot::run::<T>(self.ctx, job)? {
            Ok(report) => Ok(Some(report)),
            Err(stuck) => {
                out::failed(&stuck);
                Ok(None)
            }
        }
    }

    fn propose(&self, notes: &str) -> Result<bool> {
        let open = parent::open(&self.ctx.gh.sub_issues(self.number)?);
        if !open.is_empty() {
            return Err(parent::refusal(self.number, &open));
        }
        self.label(Phase::Proposing, false)?;
        let reproduce = match (
            self.ctx.settings.settings.verify.as_deref(),
            verdict(self.ctx, self.number)?.map(|(v, _)| v.kind),
        ) {
            (Some(skill), Some(Kind::Bug)) => format!(
                "This is a bug: reproduce it first with the project's verify skill, `{skill}`, and say in the proposal what you saw."
            ),
            _ => String::new(),
        };
        let revision = if notes.is_empty() {
            String::new()
        } else {
            format!(
                "\nThe person asked you to revise your earlier proposal, which is in the worktree. Edit it in place, under the same name:\n{notes}\n"
            )
        };
        let prompt = self.prompt(
            Role::Proposer,
            &[
                ("reproduce", reproduce),
                (
                    "notes",
                    verdict(self.ctx, self.number)?
                        .map(|(v, _)| v.notes)
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| "none".into()),
                ),
                ("revision", revision),
            ],
        )?;
        let tier = bot::tier(self.ctx, Role::Proposer);
        let Some(propose) =
            self.run::<reports::Propose>(Role::Proposer, Stage::Propose, tier, prompt)?
        else {
            return self.later("was not proposed, because the proposer got stuck");
        };
        if !propose.explore.trim().is_empty() {
            self.ctx
                .gh
                .comment(self.number, &triage::explore_comment(&propose.explore))?;
            discard(self.ctx, self.number, self.events)?;
            self.label(Phase::Parent, false)?;
            out::waiting(&format!(
                "#{} is too big for one change; explore it in fx ui",
                self.number
            ));
            return Ok(false);
        }
        let worktree = self.worktree();
        if worktree.join("openspec").is_dir() {
            let (ok, output) = shell(
                &worktree,
                &format!(
                    "openspec validate '{}' --strict",
                    propose.proposal.replace('\'', "")
                ),
            )?;
            if !ok {
                let output = tail(&output, CHECK_OUTPUT);
                let tries = self
                    .events
                    .iter()
                    .filter(|e| matches!(e, Event::Revised { notes } if notes.starts_with(INVALID)))
                    .count();
                if tries >= 2 {
                    return self.fail(&format!("the proposal still does not validate:\n{output}"));
                }
                out::waiting("the proposal does not validate; the proposer fixes it");
                self.ctx.log.append(
                    self.number,
                    Event::Revised {
                        notes: format!("{INVALID}\n{output}"),
                    },
                )?;
                return Ok(true);
            }
        }
        self.ctx.log.propose(
            self.number,
            Event::Proposed {
                proposal: propose.proposal.clone(),
                summary: propose.summary.clone(),
                tier: propose.tier,
                files: propose.files.clone(),
                estimate: Some(estimate(&self.ctx.log)?),
            },
        )?;
        Ok(true)
    }

    fn show_estimate(&self) {
        if let Some(line) = self.change.estimate.as_ref().map(estimate_line) {
            out::detail(&line);
        }
    }

    fn approve(&self, skip_approval: bool) -> Result<bool> {
        let change = self.change;
        if skip_approval {
            self.ctx
                .log
                .append(self.number, Event::Approved { automatic: true })?;
            out::done(&format!("proposed #{}: {}", self.number, change.summary));
            self.show_estimate();
            return Ok(true);
        }
        out::heading(&format!("#{} {}", self.number, self.issue.title));
        out::step(&change.summary);
        if let Some(proposal) = &change.proposal {
            out::detail(&format!(
                "proposal: {}",
                self.worktree()
                    .join("openspec/changes")
                    .join(proposal)
                    .display()
            ));
        }
        self.show_pull();
        self.show_estimate();
        for (other, files) in overlaps(self.ctx, self.number, &change.files)? {
            out::waiting(&format!("#{other} is also changing {}", files.join(", ")));
        }
        self.label(Phase::Proposed, true)?;
        let answer = if self.answers.approve {
            Some('y')
        } else {
            self.confirm("Approve?", &["yes", "revise", "drop", "later"])
        };
        match answer {
            Some('y') => self.approve_now().map(|_| true),
            Some('r') => self.revise(),
            Some('d') => self.drop_now().map(|_| false),
            _ => self.stop(&format!(
                "its proposal waits for your approval; `fx go {0} --approve` approves it",
                self.number
            )),
        }
    }

    pub(crate) fn revise(&self) -> Result<bool> {
        let Some(notes) = out::ask("What should change?").filter(|n| !n.is_empty()) else {
            return self.later("it waits for you");
        };
        self.record_revision(notes).map(|_| true)
    }

    fn approve_now(&self) -> Result<()> {
        self.ctx
            .log
            .append(self.number, Event::Approved { automatic: false })?;
        self.ctx.gh.assign_me(self.number)
    }

    fn record_revision(&self, notes: String) -> Result<()> {
        self.ctx.log.append(self.number, Event::Revised { notes })
    }

    fn record_resumed(&self, notes: String) -> Result<()> {
        self.ctx.log.append(self.number, Event::Resumed { notes })
    }

    fn drop_now(&self) -> Result<()> {
        drop_now(self.ctx, self.number, self.events)
    }

    fn go_on(&self, notes: String) -> Result<()> {
        self.ctx.log.append(self.number, Event::WentOn { notes })?;
        self.label(Phase::Building, false)
    }

    fn record_answer(&self, question: &reports::Question, answer: String) -> Result<()> {
        self.ctx.log.append(
            self.number,
            Event::Answered {
                question: question.question.clone(),
                answer,
            },
        )?;
        self.label(Phase::Building, false)
    }

    // Keeps a Conventional Commit message as the change's; returns it for the merge loop.
    pub(crate) fn set_message(&self, message: String) -> Result<String> {
        conventional(&message)
            .map_err(|why| anyhow::anyhow!("not a Conventional Commit: {why}"))?;
        self.ctx.log.append(
            self.number,
            Event::Messaged {
                message: message.clone(),
            },
        )?;
        Ok(message)
    }

    pub(crate) fn later(&self, why: &str) -> Result<bool> {
        self.stop(&format!("{why}; `fx go {}` picks it up", self.number))
    }

    pub(crate) fn stop(&self, text: &str) -> Result<bool> {
        out::waiting(&format!("#{} {text}", self.number));
        Ok(false)
    }

    pub(crate) fn fail(&self, reason: &str) -> Result<bool> {
        self.ctx.log.append(
            self.number,
            Event::Failed {
                reason: reason.to_string(),
            },
        )?;
        Ok(true)
    }

    pub(crate) fn build(&self, goal: Option<&str>, tier: Tier) -> Result<bool> {
        self.label(Phase::Building, false)?;
        let task = match (goal, &self.change.proposal) {
            (Some(goal), _) => format!("Your task:\n\n{goal}"),
            (None, Some(proposal)) => format!(
                "Build the approved proposal in `openspec/changes/{proposal}/`: read it, then work through its `tasks.md` in order, ticking each task off as you finish it."
            ),
            (None, None) => {
                "Make the change the issue asks for, as small as it can be. There is no proposal."
                    .into()
            }
        };
        let notes = if self.change.notes.is_empty() {
            String::new()
        } else {
            format!(
                "\nWhat the person has said along the way:\n{}\n",
                self.change.notes.join("\n")
            )
        };
        let checks: Vec<String> = self
            .ctx
            .settings
            .settings
            .checks()
            .iter()
            .map(|(_, command)| format!("`{command}`"))
            .collect();
        let checks = if checks.is_empty() {
            "there are none".into()
        } else {
            checks.join(", ")
        };
        let prompt = self.prompt(
            Role::Builder,
            &[("task", task), ("notes", notes), ("checks", checks)],
        )?;
        let stage = if goal.is_some() {
            Stage::Fix
        } else {
            Stage::Build
        };
        self.run::<reports::Step>(Role::Builder, stage, tier, prompt)?;
        Ok(true)
    }

    fn checks(&self) -> Result<bool> {
        let event = self.run_checks()?;
        self.ctx.log.append(self.number, event)?;
        Ok(true)
    }

    // Runs the checks in order, stopping at the first failure. The whole output goes to the
    // checks transcript; the event keeps its tail.
    pub(crate) fn run_checks(&self) -> Result<Event> {
        let worktree = self.worktree();
        let transcript = self.ctx.project.transcript(self.number, "checks")?;
        for (name, command) in self.ctx.settings.settings.checks() {
            let (ok, text) = shell(&worktree, command)?;
            append_transcript(&transcript, command, &text)?;
            if out::interrupted() {
                bail!("interrupted");
            }
            if !ok {
                out::failed(&format!("check {name}: `{command}`"));
                return Ok(Event::Checked {
                    failed: Some(name.to_string()),
                    output: tail(&text, CHECK_OUTPUT),
                });
            }
            out::done(&format!("check {name}"));
        }
        Ok(Event::Checked {
            failed: None,
            output: String::new(),
        })
    }

    fn verify(&self) -> Result<bool> {
        let prompt = self.prompt(Role::Verifier, &[])?;
        let tier = bot::tier(self.ctx, Role::Verifier);
        self.run::<reports::Step>(Role::Verifier, Stage::Verify, tier, prompt)?;
        Ok(true)
    }

    fn checkpoint(&self) -> Result<bool> {
        self.label(Phase::Building, true)?;
        out::heading(&format!("#{} is built and its checks pass", self.number));
        out::detail(&format!("look at it in {}", self.worktree().display()));
        self.show_pull();
        match self.confirm("Go on?", &["yes", "revise", "later"]) {
            Some('y') => {
                let notes =
                    out::ask("Notes for the steps to come (enter for none):").unwrap_or_default();
                self.go_on(notes).map(|_| true)
            }
            Some('r') => self.revise(),
            _ => self.later("it waits at its checkpoint"),
        }
    }

    fn review(&self) -> Result<bool> {
        let prompt = self.prompt(Role::Reviewer, &[])?;
        let tier = bot::tier(self.ctx, Role::Reviewer);
        if let Some(review) =
            self.run::<reports::Review>(Role::Reviewer, Stage::Review, tier, prompt)?
        {
            match review.findings.len() {
                0 => out::done("review found nothing to change"),
                n => out::waiting(&format!("review found {n} thing(s) to change")),
            }
            self.judge(&review)?;
        }
        Ok(true)
    }

    // Records the decision for the log and the issue only; no step reads it.
    fn judge(&self, review: &reports::Review) -> Result<()> {
        if let Err(e) = self.record_judgement(review) {
            out::failed(&format!(
                "could not record the decision on #{}: {e:#}",
                self.number
            ));
        }
        Ok(())
    }

    fn record_judgement(&self, review: &reports::Review) -> Result<()> {
        let range = format!("{}...HEAD", self.change.base);
        let numstat = git(&self.worktree(), &["diff", "--numstat", &range])?;
        let floors = gate::floors(&numstat, self.ctx.settings.settings.limits);
        let prior = log::triaged(&self.ctx.log.events(self.number)?);
        let Some(decision) = gate::settle(prior.as_ref(), review, floors) else {
            return Ok(());
        };
        let comment = triage::judged_comment(&decision);
        self.ctx
            .log
            .append(self.number, Event::Judged { decision })?;
        if let Err(e) = self.ctx.gh.comment(self.number, &comment) {
            out::failed(&format!("could not comment on #{}: {e:#}", self.number));
        }
        Ok(())
    }

    fn lead(&self, trouble: &str) -> Result<bool> {
        let lead_steps = self.ctx.settings.settings.limits.lead_steps;
        let tools = self.change.tools(lead_steps);
        let findings: String = self
            .change
            .open_findings()
            .iter()
            .map(|f| format!("- {}: {}: {}\n", f.id, f.file, f.problem))
            .collect();
        let prompt = self.prompt(
            Role::Lead,
            &[
                ("trouble", trouble.to_string()),
                ("history", history(self.events)),
                (
                    "findings",
                    if findings.is_empty() {
                        "none\n".into()
                    } else {
                        findings
                    },
                ),
                ("tools", tools.iter().map(|t| format!("- {t}\n")).collect()),
                (
                    "left",
                    lead_steps.saturating_sub(self.change.calls).to_string(),
                ),
            ],
        )?;
        let tier = bot::tier(self.ctx, Role::Lead);
        let Some(call) = self.run::<LeadCall>(Role::Lead, Stage::Lead, tier, prompt)? else {
            return self.later("is waiting, because the lead got stuck");
        };
        let over = matches!(
            call,
            LeadCall::RunStep { .. } | LeadCall::WaiveFinding { .. }
        );
        let call = if over && self.change.calls >= lead_steps {
            LeadCall::GiveUp {
                reason: format!("the lead has used its {lead_steps} calls"),
            }
        } else {
            call
        };
        out::detail(&format!("lead: {}", describe(&call)));
        self.ctx.log.append(self.number, Event::Led { call })?;
        Ok(true)
    }

    fn ask(&self, question: &reports::Question) -> Result<bool> {
        self.label(Phase::Building, true)?;
        self.show_pull();
        out::heading(&question.question);
        for (i, option) in question.options.iter().enumerate() {
            let mark = if question.recommended.as_ref() == Some(option) {
                " (recommended)"
            } else {
                ""
            };
            out::step(&format!("{}. {option}{mark}", i + 1));
        }
        let Some(answer) = out::ask("Your answer, by number or in your own words:") else {
            return self.later("the lead's question waits for you");
        };
        let answer = match answer
            .parse::<usize>()
            .ok()
            .and_then(|n| question.options.get(n.wrapping_sub(1)))
        {
            Some(option) => option.clone(),
            None if answer.is_empty() => question
                .recommended
                .clone()
                .or_else(|| question.options.first().cloned())
                .unwrap_or_default(),
            None => answer,
        };
        self.record_answer(question, answer).map(|_| true)
    }

    fn message(&self) -> Result<bool> {
        let kind = verdict(self.ctx, self.number)?.map_or(Kind::Chore, |(v, _)| v.kind);
        let kind = commit_type(kind);
        let prompt = self.prompt(Role::Scribe, &[("type", kind.into())])?;
        let tier = bot::tier(self.ctx, Role::Scribe);
        let written = self.run::<reports::Message>(Role::Scribe, Stage::Message, tier, prompt)?;
        // A stuck scribe shouldn't cost finished work; the issue's title will do, and the person can
        // edit it at the merge.
        let message = written.map_or_else(
            || {
                let subject: String = self.issue.title.to_lowercase().chars().take(60).collect();
                format!("{kind}: {subject}")
            },
            |m| m.message.trim().to_string(),
        );
        self.ctx
            .log
            .append(self.number, Event::Messaged { message })?;
        Ok(true)
    }
}

fn verb(stage: Stage) -> &'static str {
    match stage {
        Stage::Triage => "triaging",
        Stage::Propose => "proposing",
        Stage::Build => "building",
        Stage::Fix => "fixing",
        Stage::Verify => "verifying",
        Stage::Review => "reviewing",
        Stage::Lead => "leading",
        Stage::Message => "writing the message for",
        Stage::Init => "setting up",
        Stage::Explore => "exploring",
    }
}

fn commit_type(kind: Kind) -> &'static str {
    match kind {
        Kind::Bug => "fix",
        Kind::Feature => "feat",
        Kind::Performance => "perf",
        Kind::Docs => "docs",
        Kind::Chore | Kind::Question => "chore",
    }
}

fn history(events: &[Event]) -> String {
    let mut stages = HashMap::new();
    let mut lines = String::new();
    for event in events {
        let line = match event {
            Event::AttemptStarted { attempt, stage, .. } => {
                stages.insert(*attempt, *stage);
                continue;
            }
            Event::AttemptEnded {
                attempt,
                outcome,
                summary,
                ..
            } => {
                format!(
                    "{:?} {:?}: {summary}",
                    stages.get(attempt).copied().unwrap_or(Stage::Build),
                    outcome
                )
            }
            Event::Checked { failed: None, .. } => "checks passed".into(),
            Event::Checked {
                failed: Some(check),
                ..
            } => format!("check `{check}` failed"),
            Event::Led { call } => format!("lead: {}", describe(call)),
            Event::Answered { question, answer } => {
                format!("the person was asked {question} and answered {answer}")
            }
            Event::Revised { notes } => format!("the person asked for a revision: {notes}"),
            Event::Resumed { notes } => format!("the person resumed the change: {notes}"),
            _ => continue,
        };
        lines.push_str(&format!("- {line}\n"));
    }
    lines
}

pub(crate) fn spent(ctx: &Ctx, number: u64) -> Result<f64> {
    Ok(ctx
        .log
        .costs()?
        .iter()
        .filter(|c| c.issue == number)
        .map(|c| c.usd)
        .sum())
}

// Half to one and a half times the median cost of the project's last ten merged changes, once five
// have merged.
fn estimate(log: &Log) -> Result<Estimate> {
    let method = ESTIMATE_METHOD.to_string();
    let merged: Vec<u64> = log
        .records()?
        .iter()
        .filter(|r| matches!(r.event, Event::Merged { .. }))
        .map(|r| r.issue)
        .collect();
    if merged.len() < 5 {
        return Ok(Estimate::Unavailable { method });
    }
    let costs = log.costs()?;
    let mut totals: Vec<f64> = merged
        .iter()
        .rev()
        .take(10)
        .map(|issue| {
            costs
                .iter()
                .filter(|c| c.issue == *issue)
                .map(|c| c.usd)
                .sum()
        })
        .collect();
    totals.sort_by(f64::total_cmp);
    let median = totals[totals.len() / 2];
    Ok(Estimate::Range {
        low: median * 0.5,
        high: median * 1.5,
        method,
    })
}

fn estimate_line(estimate: &Estimate) -> String {
    match estimate {
        Estimate::Range { low, high, .. } => format!("estimate ${low:.2} to ${high:.2}"),
        Estimate::Unavailable { .. } => {
            "no estimate yet: it needs five merged changes in this project".into()
        }
    }
}

// The other live changes that touch any of `files`, with the files they share.
fn overlaps(ctx: &Ctx, number: u64, files: &[String]) -> Result<Vec<(u64, Vec<String>)>> {
    let mut by_issue: HashMap<u64, Vec<Event>> = HashMap::new();
    for record in ctx.log.records()? {
        by_issue.entry(record.issue).or_default().push(record.event);
    }
    let mut found = Vec::new();
    for (issue, events) in by_issue {
        if issue == number || !log::live(&events) {
            continue;
        }
        let Some(Event::Started { branch, base, .. }) = log::current(&events).first() else {
            continue;
        };
        let changed = git(
            &ctx.project.root,
            &["diff", "--name-only", &format!("{base}...{branch}")],
        )
        .unwrap_or_default();
        let shared: Vec<String> = changed
            .lines()
            .filter(|f| files.iter().any(|mine| mine == f))
            .map(String::from)
            .collect();
        if !shared.is_empty() {
            found.push((issue, shared));
        }
    }
    found.sort();
    Ok(found)
}

pub fn commit(dir: &std::path::Path, message: &str) -> Result<()> {
    commit_paths(dir, message, &[])
}

// Commits what changed under `paths`, or everywhere when there are none.
pub fn commit_paths(dir: &std::path::Path, message: &str, paths: &[&str]) -> Result<()> {
    git(dir, &[&["add", "-A", "--"], paths].concat())?;
    if git(dir, &["diff", "--cached", "--quiet"]).is_err() {
        git(dir, &["commit", "-q", "--no-verify", "-m", message])?;
    }
    Ok(())
}

pub(crate) fn append_transcript(path: &std::path::Path, command: &str, text: &str) -> Result<()> {
    let mut file = std::fs::File::options()
        .create(true)
        .append(true)
        .open(path)?;
    std::io::Write::write_all(&mut file, format!("$ {command}\n{text}\n").as_bytes())?;
    Ok(())
}

pub fn shell(dir: &std::path::Path, command: &str) -> Result<(bool, String)> {
    let out = Command::new("sh")
        .arg("-c")
        .arg(command)
        .current_dir(dir)
        .output()
        .with_context(|| format!("running `{command}`"))?;
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    Ok((out.status.success(), text))
}

pub fn tail(text: &str, most: usize) -> String {
    let start = text.len().saturating_sub(most);
    let start = (start..text.len())
        .find(|i| text.is_char_boundary(*i))
        .unwrap_or(text.len());
    text[start..].to_string()
}

fn slug(title: &str) -> String {
    let words: Vec<String> = title
        .to_lowercase()
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .take(5)
        .map(String::from)
        .collect();
    words.join("-")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_conventional_commit_headers() {
        assert!(conventional("fix(delivery): send each reminder once\n\nWhy.").is_ok());
        assert!(conventional("feat!: drop the old API").is_ok());
        assert!(conventional("Fix the bug").is_err());
        assert!(conventional("fixes: the bug").is_err());
        assert!(conventional("fix(): x").is_err());
        assert!(conventional(&format!("fix: {}", "x".repeat(80))).is_err());
    }

    fn merge_with_cost(log: &Log, issue: u64, usd: f64) {
        log.append(issue, Event::Merged { commit: "c".into() })
            .unwrap();
        let cost = log::Cost {
            at: 0,
            project: "o/a".into(),
            issue,
            attempt: 1,
            stage: Stage::Build,
            role: Role::Builder,
            agent: "a".into(),
            model: "m".into(),
            tier: Tier::Standard,
            usd,
            secs: 1,
            outcome: Outcome::Done,
            fx: String::new(),
            tokens: None,
            model_id: None,
        };
        log.end_attempt(
            Event::Checked {
                failed: None,
                output: String::new(),
            },
            cost,
        )
        .unwrap();
    }

    fn log_in(name: &str) -> (std::path::PathBuf, Log) {
        let home = std::env::temp_dir().join(format!("fx-drive-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&home).unwrap();
        let log = Log::new(&home, "o/a");
        (home, log)
    }

    #[test]
    fn records_a_range_from_the_median_of_merged_costs() {
        let (home, log) = log_in("range");
        for issue in 1..=5 {
            merge_with_cost(&log, issue, 2.0);
        }
        let method = ESTIMATE_METHOD.to_string();
        let recorded = estimate(&log).unwrap();
        assert_eq!(
            recorded,
            Estimate::Range {
                low: 1.0,
                high: 3.0,
                method: method.clone()
            }
        );
        for issue in 6..=15 {
            merge_with_cost(&log, issue, 4.0);
        }
        assert_ne!(estimate(&log).unwrap(), recorded);
        assert_eq!(estimate_line(&recorded), "estimate $1.00 to $3.00");
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn records_that_there_was_no_estimate_yet() {
        let (home, log) = log_in("none");
        for issue in 1..=4 {
            merge_with_cost(&log, issue, 2.0);
        }
        let recorded = estimate(&log).unwrap();
        assert_eq!(
            recorded,
            Estimate::Unavailable {
                method: ESTIMATE_METHOD.into()
            }
        );
        assert!(estimate_line(&recorded).starts_with("no estimate yet"));
        std::fs::remove_dir_all(home).unwrap();
    }

    #[test]
    fn slugs_titles_and_cuts_output_on_a_character() {
        assert_eq!(
            slug("Reminders send TWICE after a retry!"),
            "reminders-send-twice-after-a"
        );
        assert_eq!(tail("ab€cd", 3), "cd");
    }
}
