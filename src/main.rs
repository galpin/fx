mod acp;
mod api;
mod bot;
mod change;
mod costs;
mod drive;
mod gh;
mod git;
mod idea;
mod init;
mod issues;
mod log;
mod merge;
mod out;
mod project;
mod report;
mod roles;
mod settings;
mod shell;
mod show;
mod skills;
mod triage;
mod ui;

use anyhow::{Context, Result, anyhow, bail};
use clap::{ArgGroup, Parser, Subcommand};
use std::collections::HashSet;
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "fx",
    version,
    about = "Turns GitHub issues into reviewed, shippable changes. Bare `fx` lists issues"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Set factory up in this repository
    Init,
    /// List open issues and where each stands. `--closed` lists the closed ones instead
    Issues {
        /// List closed issues, newest first
        #[arg(long)]
        closed: bool,
    },
    /// Print an issue's details and comments, e.g. `fx show 12`
    Show { issue: u64 },
    /// Check each issue is clear enough to work on, e.g. `fx triage 1 2 3`
    #[command(group(ArgGroup::new("target").required(true).args(["issues", "all"])))]
    Triage {
        issues: Vec<u64>,
        /// Triage every open issue that `fx issues` shows as not triaged
        #[arg(long)]
        all: bool,
    },
    /// File each idea as an issue and triage it, e.g. `fx add "copy branch name button"`
    Add {
        #[arg(required = true)]
        ideas: Vec<String>,
    },
    /// Start or continue each issue's change until it needs you, e.g. `fx go 1 2 3`
    Go {
        #[arg(required = true)]
        issues: Vec<u64>,
        /// Don't stop for approval; your first stop is the merge
        #[arg(long, conflicts_with = "yolo")]
        skip_approval: bool,
        /// Start now, skipping triage, the proposal and approval
        #[arg(long)]
        yolo: bool,
    },
    /// Show the git diff of the issue's change so far
    Diff { issue: u64 },
    /// Print the path of the issue's change worktree, e.g. `cd (fx path 12)`
    Path { issue: u64 },
    /// Show what bots spent on each attempt in this project, newest last
    Costs,
    /// Land the issue's change as one commit
    Merge { issue: u64 },
    /// Throw the issue's change away
    Drop { issue: u64 },
    /// Close the issue on GitHub as not planned
    Remove { issue: u64 },
    /// Open the issue on GitHub in your browser
    Open { issue: u64 },
    /// Show each setting and the file it comes from
    Settings,
    /// List the roles in the order they run, or print one role's definition, e.g. `fx roles builder`
    Roles { role: Option<String> },
    /// Serve the web UI on this machine and open it in your browser
    Ui {
        /// Listen on this port instead of a free one
        #[arg(long, default_value_t = 0)]
        port: u16,
        /// Print the address without opening a browser
        #[arg(long)]
        no_open: bool,
    },
}

pub struct Ctx {
    pub project: project::Project,
    pub settings: settings::Loaded,
    pub log: log::Log,
    pub gh: gh::Gh,
}

impl Ctx {
    fn load() -> Result<Self> {
        let project = project::Project::find()?;
        let loaded = settings::load(&project)?;
        Ok(Ctx {
            log: log::Log::new(&project.home, &project.repo),
            gh: gh::Gh {
                repo: project.repo.clone(),
            },
            settings: loaded,
            project,
        })
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    out::catch_interrupts();
    match run(cli.command.unwrap_or(Command::Issues { closed: false })) {
        Ok(()) if out::interrupted() => ExitCode::from(130),
        Ok(()) => ExitCode::SUCCESS,
        Err(_) if out::interrupted() => ExitCode::from(130),
        Err(e) => {
            out::failed(&format!("{e:#}"));
            ExitCode::FAILURE
        }
    }
}

fn run(command: Command) -> Result<()> {
    let ctx = Ctx::load()?;
    match command {
        Command::Init => init::init(&ctx),
        Command::Issues { closed } => issues::list(&ctx, closed),
        Command::Show { issue } => show::show(&ctx, issue),
        Command::Triage { issues, all: false } => triage_all(&ctx, issues, true),
        Command::Triage { all: true, .. } => {
            let issues = issues::untriaged(&ctx)?;
            if issues.is_empty() {
                out::step("Nothing to triage");
                return Ok(());
            }
            out::step(&format!("Triaging {} issues", issues.len()));
            triage_all(&ctx, issues, false)
        }
        Command::Add { ideas } => add_all(&ctx, &ideas),
        Command::Go {
            issues,
            skip_approval,
            yolo,
        } => go_all(&ctx, issues, skip_approval, yolo),
        Command::Diff { issue } => drive::diff(&ctx, issue),
        Command::Path { issue } => drive::path(&ctx, issue),
        Command::Costs => costs::show(&ctx),
        Command::Merge { issue } => drive::merge(&ctx, issue),
        Command::Drop { issue } => drive::drop(&ctx, issue),
        Command::Remove { issue } => drive::confirm_remove(&ctx, issue),
        Command::Open { issue } => ctx.gh.browse(issue),
        Command::Settings => {
            settings::show(&ctx.settings);
            Ok(())
        }
        Command::Roles { role } => roles::show(&ctx, role.as_deref()),
        Command::Ui { port, no_open } => ui::serve(ctx, port, no_open),
    }
}

fn go_all(ctx: &Ctx, mut issues: Vec<u64>, skip_approval: bool, yolo: bool) -> Result<()> {
    let mut seen = HashSet::new();
    issues.retain(|issue| seen.insert(*issue));
    if let [issue] = issues[..] {
        return drive::go(ctx, issue, skip_approval, yolo);
    }
    let results: Vec<(u64, Result<()>)> = std::thread::scope(|scope| {
        let threads: Vec<_> = issues
            .iter()
            .map(|&issue| {
                let thread = scope.spawn(move || {
                    out::with_issue(issue, || drive::go(ctx, issue, skip_approval, yolo))
                });
                (issue, thread)
            })
            .collect();
        threads
            .into_iter()
            .map(|(issue, thread)| {
                let result = thread
                    .join()
                    .unwrap_or_else(|_| Err(anyhow!("the driver panicked")));
                (issue, result)
            })
            .collect()
    });
    fold(results, out::interrupted())
}

fn fold(results: Vec<(u64, Result<()>)>, interrupted: bool) -> Result<()> {
    let total = results.len();
    let mut failed = 0;
    for (issue, result) in results {
        if let Err(e) = result
            && !interrupted
        {
            out::failed(&format!("#{issue}: {e:#}"));
            failed += 1;
        }
    }
    if interrupted {
        bail!("interrupted");
    }
    if failed > 0 {
        bail!("{failed} of {total} issues failed");
    }
    Ok(())
}

fn triage_all(ctx: &Ctx, mut issues: Vec<u64>, may_offer_propose: bool) -> Result<()> {
    let mut seen = HashSet::new();
    issues.retain(|issue| seen.insert(*issue));
    let single = issues.len() == 1;
    let offer_propose = may_offer_propose && single;
    let mut failed = 0;
    for &issue in &issues {
        if out::interrupted() {
            break;
        }
        match triage_one(ctx, issue, offer_propose) {
            Ok(()) => {}
            Err(e) if single || out::interrupted() => return Err(e),
            Err(e) => {
                out::failed(&format!("#{issue}: {e:#}"));
                failed += 1;
            }
        }
    }
    if failed > 0 {
        bail!("{failed} of {} issues could not be triaged", issues.len());
    }
    Ok(())
}

fn add_all(ctx: &Ctx, ideas: &[String]) -> Result<()> {
    let mut failed = 0;
    let single = ideas.len() == 1;
    for idea in ideas {
        if out::interrupted() {
            bail!("interrupted");
        }
        if let Err(e) = add_one(ctx, idea, single) {
            out::failed(&format!("{e:#}"));
            failed += 1;
        }
    }
    if failed > 0 {
        bail!("{failed} of {} ideas could not be added", ideas.len());
    }
    Ok(())
}

fn add_one(ctx: &Ctx, idea: &str, single: bool) -> Result<()> {
    let (title, body) = idea::split(idea).ok_or_else(|| anyhow!("an idea can't be blank"))?;
    let number = ctx
        .gh
        .create_issue(&title, &body)
        .with_context(|| format!("could not file \"{title}\""))?;
    out::step(&format!("added #{number}"));
    triage_answering(ctx, number, single).with_context(|| format!("#{number}"))?;
    Ok(())
}

fn triage_one(ctx: &Ctx, issue: u64, offer_propose: bool) -> Result<()> {
    let verdict = triage_answering(ctx, issue, offer_propose)?;
    if offer_propose
        && verdict.state == report::Triage::Ready
        && out::choose("Start it now?", &["yes", "no"]) == Some('y')
    {
        return drive::go(ctx, issue, false, false);
    }
    Ok(())
}

// Asks the questions only when `answer` is set and a person is at the terminal.
fn triage_answering(ctx: &Ctx, issue: u64, answer: bool) -> Result<report::Verdict> {
    let mut verdict = triage::triage(ctx, issue)?;
    while answer && !out::unattended() && verdict.state == report::Triage::NeedsInfo {
        let Some(answers) = answer_questions(&verdict.questions) else {
            break;
        };
        ctx.gh.comment(issue, &answers)?;
        verdict = triage::triage(ctx, issue)?;
    }
    Ok(verdict)
}

// One answer per question; None as soon as the person chooses later.
fn answer_questions(questions: &[report::Question]) -> Option<String> {
    let answers = questions
        .iter()
        .map(|q| {
            if q.options.is_empty() {
                Some(out::ask(&format!("{} (blank for later)", q.question))?)
                    .filter(|a| !a.is_empty())
            } else {
                let at = out::pick(&q.question, &q.options, q.recommended.as_deref())?;
                Some(q.options[at].clone())
            }
        })
        .collect::<Option<Vec<_>>>()?;
    Some(triage::answers_comment(questions, &answers))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fold_succeeds_when_every_change_does() {
        assert!(fold(vec![(1, Ok(())), (2, Ok(()))], false).is_ok());
    }

    #[test]
    fn fold_counts_failures() {
        let results = vec![(1, Ok(())), (2, Err(anyhow!("boom")))];
        let err = fold(results, false).unwrap_err();
        assert_eq!(err.to_string(), "1 of 2 issues failed");
    }

    #[test]
    fn fold_reports_an_interrupt_over_failures() {
        let results = vec![(1, Ok(())), (2, Err(anyhow!("stopped")))];
        let err = fold(results, true).unwrap_err();
        assert_eq!(err.to_string(), "interrupted");
    }
}
