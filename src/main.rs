// shortcut: the MVP lands command by command, so some helpers wait for their caller; remove once
// `fx init` lands.
#![allow(dead_code)]

mod gh;
mod git;
mod issues;
mod log;
mod out;
mod project;
mod settings;
mod triage;

use anyhow::Result;
use clap::{Parser, Subcommand};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "fx",
    version,
    about = "Turns GitHub issues into reviewed, shippable changes"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Set factory up in this repository
    Init,
    /// Your issues and where each stands
    Issues,
    /// Is the issue clear enough to work on?
    Triage { issue: u64 },
    /// Design the issue, then build, review and merge it
    Shape {
        issue: u64,
        /// Build without stopping for approval; your first stop is the merge
        #[arg(long)]
        skip_approval: bool,
    },
    /// Carry the issue's change on from where it stands
    Build {
        issue: u64,
        /// Build now, skipping triage, the proposal and approval
        #[arg(long)]
        yolo: bool,
    },
    /// Land the issue's change as one commit
    Merge { issue: u64 },
    /// Throw the issue's change away
    Drop { issue: u64 },
    /// Each setting and where it comes from
    Settings,
}

pub struct Ctx {
    pub project: project::Project,
    pub settings: settings::Settings,
    pub layers: Vec<settings::Layer>,
    pub log: log::Log,
    pub gh: gh::Gh,
}

impl Ctx {
    fn load() -> Result<Self> {
        let project = project::Project::find()?;
        let loaded = settings::load(&project.home, &project.root, &project.repo)?;
        Ok(Ctx {
            log: log::Log::new(&project.home, &project.repo),
            gh: gh::Gh {
                repo: project.repo.clone(),
            },
            settings: loaded.settings,
            layers: loaded.layers,
            project,
        })
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    out::catch_interrupts();
    match run(cli.command) {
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
        Command::Issues => issues::list(&ctx),
        Command::Settings => {
            settings::show(&ctx.layers);
            Ok(())
        }
        _ => anyhow::bail!("not built yet"),
    }
}
