use anstream::{eprintln, print, println};
use anstyle::{AnsiColor, Style};
use serde_json::Value;
use std::cell::Cell;
use std::env;
use std::io::{self, BufRead, IsTerminal, Write};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

const DIM: Style = Style::new().dimmed();
const BOLD: Style = Style::new().bold();
const DONE: Style = AnsiColor::Green.on_default();
const WAITING: Style = AnsiColor::Yellow.on_default();
const FAILED: Style = AnsiColor::Red.on_default();

static INTERRUPTS: AtomicUsize = AtomicUsize::new(0);
static NEVER_ASK: AtomicBool = AtomicBool::new(false);
static PROMPT: Mutex<()> = Mutex::new(());

thread_local! {
    static ISSUE: Cell<Option<u64>> = const { Cell::new(None) };
}

// Labels everything this thread prints, and its prompts, with the issue it works on.
pub fn with_issue<T>(number: u64, f: impl FnOnce() -> T) -> T {
    let before = ISSUE.with(|issue| issue.replace(Some(number)));
    let result = f();
    ISSUE.with(|issue| issue.set(before));
    result
}

fn tag(text: &str) -> String {
    match ISSUE.with(Cell::get) {
        Some(n) => text
            .lines()
            .map(|line| format!("#{n} {line}"))
            .collect::<Vec<_>>()
            .join("\n"),
        None => text.to_string(),
    }
}

// The first Ctrl-C asks whatever runs to stop; the second leaves at once.
pub fn catch_interrupts() {
    let _ = ctrlc::set_handler(|| {
        if INTERRUPTS.fetch_add(1, Ordering::SeqCst) > 0 {
            std::process::exit(130);
        }
        eprintln!("\n{DIM}stopping; press Ctrl-C again to quit now{DIM:#}");
    });
}

pub fn interrupted() -> bool {
    INTERRUPTS.load(Ordering::SeqCst) > 0
}

pub fn step(text: &str) {
    println!("{}", tag(&format!("  {text}")));
}

pub fn detail(text: &str) {
    println!("{}", tag(&format!("  {DIM}{text}{DIM:#}")));
}

pub fn done(text: &str) {
    println!("{}", tag(&format!("{DONE}✓{DONE:#} {text}")));
}

pub fn waiting(text: &str) {
    println!("{}", tag(&format!("{WAITING}●{WAITING:#} {text}")));
}

pub fn failed(text: &str) {
    eprintln!("{}", tag(&format!("{FAILED}✗{FAILED:#} {text}")));
}

pub fn heading(text: &str) {
    println!("{}", tag(&format!("{BOLD}{text}{BOLD:#}")));
}

pub fn json(value: &impl serde::Serialize) -> anyhow::Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

pub fn line(text: &str) {
    println!("{text}");
}

pub fn state(open: bool) -> String {
    if open {
        format!("{DONE}open{DONE:#}")
    } else {
        format!("{DIM}closed{DIM:#}")
    }
}

pub fn setting(key: &str, value: &Value, from: &str, overrides: bool) {
    let note = if overrides {
        format!(" {WAITING}overrides the repository{WAITING:#}")
    } else {
        String::new()
    };
    println!("{BOLD}{key}{BOLD:#} {value}");
    println!("  {DIM}{from}{DIM:#}{note}");
}

fn padded(cells: &[String], widths: &[usize]) -> String {
    let mut line = String::new();
    for (text, width) in cells.iter().zip(widths) {
        let shown: String = text.chars().take(*width).collect();
        line.push_str(&format!("{shown:<width$}  "));
    }
    line
}

pub fn total(cells: &[String], widths: &[usize]) {
    println!("{BOLD}{}{BOLD:#}", padded(cells, widths));
}

pub fn row(cells: &[String], widths: &[usize], status: &str, waiting: bool) {
    let line = padded(cells, widths);
    if waiting {
        println!("{line}{WAITING}{status}{WAITING:#}");
    } else {
        println!("{line}{DIM}{status}{DIM:#}");
    }
}

// With FACTORY_YES set, every prompt takes its first choice: yes, or the recommended option.
pub fn unattended() -> bool {
    env::var_os("FACTORY_YES").is_some()
}

pub fn never_ask() {
    NEVER_ASK.store(true, Ordering::SeqCst);
}

pub fn can_ask() -> bool {
    !NEVER_ASK.load(Ordering::SeqCst) && (unattended() || io::stdin().is_terminal())
}

fn tag_question(question: &str) -> String {
    match ISSUE.with(Cell::get) {
        Some(n) => format!("#{n} {question}"),
        None => question.to_string(),
    }
}

// Runs f while no other change can prompt, so it owns the terminal.
pub fn exclusive<T>(f: impl FnOnce() -> T) -> T {
    let _turn = PROMPT.lock().unwrap_or_else(|e| e.into_inner());
    f()
}

// Asks until the person picks a choice by its first letter. None when nobody can be asked or input
// ends.
pub fn choose(question: &str, choices: &[&str]) -> Option<char> {
    if !can_ask() {
        return None;
    }
    if unattended() {
        return choices.first()?.chars().next();
    }
    let _turn = PROMPT.lock().unwrap_or_else(|e| e.into_inner());
    if interrupted() {
        return None;
    }
    let question = tag_question(question);
    let shown: Vec<String> = choices
        .iter()
        .map(|c| {
            let (first, rest) = c.split_at(1);
            format!("[{first}]{rest}")
        })
        .collect();
    loop {
        print!("{WAITING}?{WAITING:#} {question} {} ", shown.join(" / "));
        let answer = read_line()?;
        let key = answer.trim().chars().next().map(|c| c.to_ascii_lowercase());
        if let Some(key) = key.filter(|k| choices.iter().any(|c| c.starts_with(*k))) {
            return Some(key);
        }
    }
}

#[derive(Debug, PartialEq)]
enum Reply {
    Option(usize),
    Later,
    Invalid,
}

fn parse_reply(input: &str, options: usize) -> Reply {
    let input = input.trim().to_ascii_lowercase();
    if !input.is_empty() && "later".starts_with(&input) {
        return Reply::Later;
    }
    match input.parse::<usize>() {
        Ok(n) if (1..=options).contains(&n) => Reply::Option(n - 1),
        _ => Reply::Invalid,
    }
}

// Asks until the person picks an option by its number; the index of the option. None when they
// choose later, input ends or nobody can be asked.
pub fn pick(question: &str, options: &[String], recommended: Option<&str>) -> Option<usize> {
    if !can_ask() {
        return None;
    }
    if unattended() {
        return Some(
            options
                .iter()
                .position(|o| Some(o.as_str()) == recommended)
                .unwrap_or(0),
        );
    }
    let _turn = PROMPT.lock().unwrap_or_else(|e| e.into_inner());
    if interrupted() {
        return None;
    }
    println!("{WAITING}?{WAITING:#} {}", tag_question(question));
    for (i, option) in options.iter().enumerate() {
        let mark = if Some(option.as_str()) == recommended {
            " (recommended)"
        } else {
            ""
        };
        println!("  {}. {option}{mark}", i + 1);
    }
    loop {
        print!("  number, or [l]ater: ");
        match parse_reply(&read_line()?, options.len()) {
            Reply::Option(i) => return Some(i),
            Reply::Later => return None,
            Reply::Invalid => {}
        }
    }
}

// One line of free text; None when nobody can be asked.
pub fn ask(question: &str) -> Option<String> {
    if !can_ask() {
        return None;
    }
    if unattended() {
        return Some(String::new());
    }
    let _turn = PROMPT.lock().unwrap_or_else(|e| e.into_inner());
    if interrupted() {
        return None;
    }
    print!("{WAITING}?{WAITING:#} {} ", tag_question(question));
    read_line()
}

fn read_line() -> Option<String> {
    let _ = io::stdout().flush();
    let mut line = String::new();
    match io::stdin().lock().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlabelled_text_is_unchanged() {
        assert_eq!(tag("  a\n  b"), "  a\n  b");
        assert_eq!(tag_question("Go on?"), "Go on?");
    }

    #[test]
    fn never_ask_turns_every_prompt_into_later() {
        never_ask();
        assert!(!can_ask());
        assert_eq!(choose("Go on?", &["yes", "later"]), None);
        assert_eq!(ask("Notes?"), None);
        assert_eq!(pick("Which?", &["a".into()], None), None);
    }

    #[test]
    fn replies_are_numbers_or_later() {
        assert_eq!(parse_reply(" 2 ", 3), Reply::Option(1));
        assert_eq!(parse_reply("3", 3), Reply::Option(2));
        assert_eq!(parse_reply("l", 3), Reply::Later);
        assert_eq!(parse_reply("Later", 3), Reply::Later);
        for bad in ["", "0", "4", "-1", "x", "laters"] {
            assert_eq!(parse_reply(bad, 3), Reply::Invalid, "{bad}");
        }
    }

    #[test]
    fn every_line_gets_the_label() {
        with_issue(2, || {
            assert_eq!(tag("  a\n  b"), "#2   a\n#2   b");
            assert_eq!(tag_question("Go on?"), "#2 Go on?");
        });
    }
}
