// A fake GitHub CLI for factory's tests and evals. It answers the gh commands factory runs from
// the JSON store FAKE_GH_STORE names ({"issues": [{"number", "title", "body", "comments", "labels",
// "assignees"}], "labels": [], "pulls": []}), and appends each command to <store>.calls. A pull
// request merges by squashing its branch onto the base of the bare repository FAKE_GH_ORIGIN names;
// FAKE_GH_REFUSE_MERGE makes GitHub refuse the merge, FAKE_GH_LEAVE_OPEN leaves it open,
// FAKE_GH_FLAKY_MERGE=<n> makes the first n merge requests fail with a transient refusal, and
// FAKE_GH_STUCK_MERGE makes every merge request fail with it; FAKE_GH_MERGE_ERROR replaces that
// refusal's message. FAKE_GH_DOWN makes every command fail as if GitHub could not be reached.
// FAKE_GH_STATES is a comma list of mergeStateStatus values, one per read of a
// pull request with `pr view`, the last repeating.
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::Path;
use std::process::Command;
use std::{env, fs, process};

fn fail(message: &str) -> ! {
    eprintln!("{message}");
    process::exit(1);
}

fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    let at = args.iter().position(|a| a == name)?;
    args.get(at + 1).map(String::as_str)
}

fn load(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
}

// Writers hold an OS lock on the store, which the OS releases however the process ends.
fn update(path: &Path, change: impl FnOnce(&mut Value)) {
    let lock = fs::File::open(path).unwrap();
    lock.lock().unwrap();
    let mut store = load(path);
    change(&mut store);
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_string_pretty(&store).unwrap()).unwrap();
    fs::rename(tmp, path).unwrap();
}

// As gh shapes them: labels as objects, and a comment stored as plain text as one factory posted.
fn pick(issue: &Value, fields: &str) -> Value {
    let field = |f: &str| match (f, &issue[f]) {
        ("comments", Value::Array(comments)) => json!(
            comments
                .iter()
                .map(|c| match c {
                    Value::String(body) =>
                        json!({ "author": { "login": "factory" }, "body": body }),
                    other => other.clone(),
                })
                .collect::<Vec<_>>()
        ),
        ("labels", Value::Array(labels)) => json!(
            labels
                .iter()
                .map(|l| json!({ "name": l }))
                .collect::<Vec<_>>()
        ),
        ("comments" | "labels", _) => json!([]),
        ("body", Value::Null) => json!(""),
        ("author", Value::Null) => json!({ "login": "reporter" }),
        ("createdAt", Value::Null) => json!("2026-10-20T09:00:00Z"),
        ("url", _) => json!(format!(
            "https://github.com/test/app/issues/{}",
            issue["number"]
        )),
        (_, value) => value.clone(),
    };
    Value::Object(
        fields
            .split(',')
            .map(|f| (f.to_string(), field(f)))
            .collect(),
    )
}

// A stored issue's numeric id is 1000 more than its number unless the store gives one.
fn id_of(issue: &Value) -> u64 {
    issue["id"]
        .as_u64()
        .unwrap_or_else(|| issue["number"].as_u64().unwrap() + 1000)
}

// As the REST API shapes an issue.
fn rest(issue: &Value) -> Value {
    let closed = issue["state"] == "closed";
    let mut shaped = pick(issue, "number,title,body,createdAt,labels");
    shaped["id"] = json!(id_of(issue));
    shaped["html_url"] = pick(issue, "url")["url"].clone();
    shaped["user"] = pick(issue, "author")["author"].clone();
    shaped["state"] = json!(if closed { "closed" } else { "open" });
    shaped["closed_at"] = json!(closed.then_some("2026-10-20T10:00:00Z"));
    shaped["created_at"] = shaped["createdAt"].take();
    shaped
}

fn git(args: &[&str]) -> String {
    let origin = env::var("FAKE_GH_ORIGIN").unwrap_or_else(|_| fail("FAKE_GH_ORIGIN is not set"));
    let out = Command::new("git")
        .arg("-C")
        .arg(origin)
        .args(args)
        .output()
        .unwrap();
    if !out.status.success() {
        fail(&String::from_utf8_lossy(&out.stderr));
    }
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn squash(pull: &Value, subject: &str, body: &str) -> String {
    let (branch, base) = (
        pull["head"].as_str().unwrap(),
        pull["base"].as_str().unwrap(),
    );
    let tip = git(&["rev-parse", base]);
    if Command::new("git")
        .arg("-C")
        .arg(env::var("FAKE_GH_ORIGIN").unwrap())
        .args(["merge-base", "--is-ancestor", &tip, branch])
        .status()
        .unwrap()
        .code()
        != Some(0)
    {
        fail("Pull request is not mergeable: the branch is out of date with the base");
    }
    let tree = git(&["rev-parse", &format!("{branch}^{{tree}}")]);
    let message = format!("{subject}\n\n{body}");
    let commit = git(&["commit-tree", &tree, "-p", &tip, "-m", &message]);
    git(&["update-ref", &format!("refs/heads/{base}"), &commit, &tip]);
    commit
}

fn list(value: &mut Value, key: &str) -> Vec<String> {
    let items = value[key].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

fn pull(pull: &Value, status: &str) -> Value {
    let mergeable = match status {
        "UNKNOWN" => "UNKNOWN",
        "DIRTY" => "CONFLICTING",
        _ => "MERGEABLE",
    };
    json!({
        "number": pull["number"], "state": pull["state"], "url": pull["url"],
        "isDraft": pull["isDraft"], "mergeCommit": pull["mergeCommit"],
        "mergeable": mergeable, "mergeStateStatus": status
    })
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if env::var_os("FAKE_GH_DOWN").is_some() {
        fail("dial tcp: lookup api.github.com: connection refused");
    }
    let store = env::var("FAKE_GH_STORE").unwrap_or_else(|_| fail("FAKE_GH_STORE is not set"));
    let store = Path::new(&store);
    let mut calls = fs::File::options()
        .create(true)
        .append(true)
        .open(store.with_extension("calls"))
        .unwrap();
    calls
        .write_all(format!("{}\n", args.join(" ")).as_bytes())
        .unwrap();

    let number = |at: usize| -> u64 {
        args.get(at)
            .and_then(|n| n.parse().ok())
            .unwrap_or_else(|| fail("no issue number"))
    };
    let find = |store: &Value, n: u64| -> usize {
        store["issues"]
            .as_array()
            .and_then(|issues| issues.iter().position(|i| i["number"] == n))
            .unwrap_or_else(|| {
                fail(&format!(
                    "GraphQL: Could not resolve to an Issue with the number of {n}. (repository.issue)"
                ))
            })
    };
    let stdin = || {
        let mut text = String::new();
        std::io::stdin().read_to_string(&mut text).unwrap();
        text
    };
    match (
        args.first().map(String::as_str),
        args.get(1).map(String::as_str),
    ) {
        (Some("auth"), Some("token")) => println!("fake-token"),
        (Some("auth"), Some("status")) => {
            if env::var_os("FAKE_GH_SIGNED_OUT").is_some() {
                fail("You are not logged into any GitHub hosts.");
            }
        }
        (Some("issue"), Some("list")) => {
            let fields = flag(&args, "--json").unwrap_or("number,title");
            let state = flag(&args, "--state");
            let issues: Vec<Value> = load(store)["issues"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|i| {
                    state == Some("all") || (i["state"] == "closed") == (state == Some("closed"))
                })
                .map(|i| pick(i, fields))
                .collect();
            println!("{}", json!(issues));
        }
        (Some("issue"), Some("view")) => {
            let store = load(store);
            let at = find(&store, number(2));
            let fields = flag(&args, "--json").unwrap_or("number");
            println!("{}", pick(&store["issues"][at], fields));
        }
        (Some("issue"), Some("comment")) => {
            let n = number(2);
            let text = stdin();
            update(store, |store| {
                let at = find(store, n);
                let issue = &mut store["issues"][at];
                let mut comments = issue["comments"].as_array().cloned().unwrap_or_default();
                comments.push(json!(text));
                issue["comments"] = json!(comments);
            });
        }
        (Some("issue"), Some("create")) => {
            let title = flag(&args, "--title").unwrap_or_else(|| fail("no title"));
            if title.contains("[fail]") {
                fail("could not create the issue");
            }
            let body = (flag(&args, "--body-file") == Some("-"))
                .then(stdin)
                .unwrap_or_default();
            update(store, |store| {
                let issues = store["issues"].as_array_mut().unwrap();
                let n = issues
                    .iter()
                    .filter_map(|i| i["number"].as_u64())
                    .max()
                    .unwrap_or(0)
                    + 1;
                issues.push(json!({ "number": n, "title": title, "body": body }));
                println!("https://github.com/test/app/issues/{n}");
            });
        }
        (Some("issue"), Some("close")) => {
            let n = number(2);
            update(store, |store| {
                let at = find(store, n);
                store["issues"][at]["state"] = json!("closed");
            });
        }
        (Some("issue"), Some("edit")) => {
            let n = number(2);
            let body = (flag(&args, "--body-file") == Some("-")).then(stdin);
            if body.as_deref().is_some_and(|b| b.contains("[fail-body]")) {
                fail("could not edit the body");
            }
            let split = |name: &str| -> Vec<String> {
                flag(&args, name)
                    .map(|v| v.split(',').map(String::from).collect())
                    .unwrap_or_default()
            };
            let (add, remove) = (split("--add-label"), split("--remove-label"));
            let assignee = flag(&args, "--add-assignee").map(String::from);
            let title = flag(&args, "--title").map(String::from);
            update(store, |store| {
                let known = list(store, "labels");
                if let Some(missing) = add.iter().find(|l| !known.contains(l)) {
                    fail(&format!("could not add label: '{missing}' not found"));
                }
                let at = find(store, n);
                let issue = &mut store["issues"][at];
                if let Some(body) = body {
                    issue["body"] = json!(body);
                }
                if let Some(title) = title {
                    issue["title"] = json!(title);
                }
                let mut labels = list(issue, "labels");
                labels.retain(|l| !remove.contains(l));
                labels.extend(
                    add.iter()
                        .filter(|l| !labels.contains(l))
                        .cloned()
                        .collect::<Vec<_>>(),
                );
                issue["labels"] = json!(labels);
                if let Some(who) = assignee {
                    issue["assignees"] = json!([who]);
                }
            });
        }
        (Some("api"), Some(path)) => {
            let path = path.split('?').next().unwrap_or(path);
            let parts: Vec<&str> = path.split('/').collect();
            let posting = flag(&args, "--method") == Some("POST");
            match (&parts[3..], posting) {
                (["issues", n, "sub_issues"], false) => {
                    let store = load(store);
                    let children = store["issues"][find(&store, n.parse().unwrap())]["sub_issues"]
                        .as_array()
                        .cloned()
                        .unwrap_or_default();
                    let children: Vec<Value> = children
                        .iter()
                        .map(|c| rest(&store["issues"][find(&store, c.as_u64().unwrap())]))
                        .collect();
                    println!("{}", json!(children));
                }
                (["issues", n, "sub_issues"], true) => {
                    let (n, id) = (n.parse().unwrap(), flag(&args, "-F"));
                    let id: u64 = id
                        .and_then(|f| f.strip_prefix("sub_issue_id="))
                        .and_then(|id| id.parse().ok())
                        .unwrap_or_else(|| fail("no sub_issue_id"));
                    update(store, |store| {
                        let child = store["issues"]
                            .as_array()
                            .and_then(|i| i.iter().find(|i| id_of(i) == id))
                            .map(|i| i["number"].clone())
                            .unwrap_or_else(|| fail("Not Found"));
                        let at = find(store, n);
                        let issue = &mut store["issues"][at];
                        let mut children =
                            issue["sub_issues"].as_array().cloned().unwrap_or_default();
                        children.push(child);
                        issue["sub_issues"] = json!(children);
                    });
                }
                (["issues", n], false) => {
                    let store = load(store);
                    println!(
                        "{}",
                        rest(&store["issues"][find(&store, n.parse().unwrap())])
                    );
                }
                _ => fail(&format!("fake gh: unknown api {}", args.join(" "))),
            }
        }
        (Some("repo"), Some("view")) => println!("{}", json!({ "name": "app" })),
        (Some("label"), Some("list")) => {
            let labels: Vec<Value> = list(&mut load(store), "labels")
                .into_iter()
                .map(|name| json!({ "name": name }))
                .collect();
            println!("{}", json!(labels));
        }
        (Some("label"), Some("create")) => {
            let name = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| fail("no label name"));
            let force = args.iter().any(|a| a == "--force");
            update(store, |store| {
                let mut labels = list(store, "labels");
                if !labels.iter().any(|l| l.eq_ignore_ascii_case(&name)) {
                    labels.push(name);
                } else if !force {
                    fail(&format!("label with name \"{name}\" already exists"));
                }
                store["labels"] = json!(labels);
            });
        }
        (Some("label"), Some("edit")) => {
            let old = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| fail("no label name"));
            let new = flag(&args, "--name")
                .map(String::from)
                .unwrap_or_else(|| fail("no new label name"));
            update(store, |store| {
                let mut labels = list(store, "labels");
                if !labels.contains(&old) {
                    fail(&format!("label \"{old}\" not found"));
                }
                if labels.iter().any(|l| l.eq_ignore_ascii_case(&new)) {
                    fail(&format!("label with name \"{new}\" already exists"));
                }
                let rename = |labels: &mut Vec<String>| {
                    for l in labels.iter_mut().filter(|l| **l == old) {
                        l.clone_from(&new);
                    }
                };
                rename(&mut labels);
                store["labels"] = json!(labels);
                for issue in store["issues"].as_array_mut().into_iter().flatten() {
                    let mut labels = list(issue, "labels");
                    rename(&mut labels);
                    issue["labels"] = json!(labels);
                }
            });
        }
        (Some("pr"), _) if env::var_os("FAKE_GH_PR_FAILS").is_some() => {
            fail("To get started with GitHub CLI, please run:  gh auth login");
        }
        (Some("pr"), Some("list")) => {
            let head = flag(&args, "--head").unwrap_or_default();
            let pulls: Vec<Value> = load(store)["pulls"]
                .as_array()
                .cloned()
                .unwrap_or_default()
                .into_iter()
                .filter(|p| p["head"] == head)
                .rev()
                .map(|p| pull(&p, "CLEAN"))
                .collect();
            println!("{}", json!(pulls));
        }
        (Some("pr"), Some("create")) => {
            let (head, base) = (flag(&args, "--head"), flag(&args, "--base"));
            let (head, base) = head
                .zip(base)
                .unwrap_or_else(|| fail("no --head or --base"));
            let (title, body) = (flag(&args, "--title").unwrap_or_default(), stdin());
            let draft = args.iter().any(|a| a == "--draft");
            let mut url = String::new();
            update(store, |store| {
                let mut pulls = store["pulls"].as_array().cloned().unwrap_or_default();
                let n = pulls.len() + 1;
                url = format!("https://github.com/test/app/pull/{n}");
                pulls.push(json!({
                    "number": n, "state": "OPEN", "url": url, "head": head, "base": base,
                    "isDraft": draft, "title": title, "body": body
                }));
                store["pulls"] = json!(pulls);
            });
            println!("{url}");
        }
        (Some("pr"), Some("view")) if args.iter().any(|a| a == "--web") => {}
        (Some("pr"), Some("view")) => {
            let n = number(2);
            let found = load(store)["pulls"]
                .as_array()
                .and_then(|p| p.iter().find(|p| p["number"] == n).cloned())
                .unwrap_or_else(|| fail(&format!("no pull request {n}")));
            let reads = fs::read_to_string(store.with_extension("calls"))
                .unwrap()
                .lines()
                .filter(|line| line.starts_with("pr view") && !line.ends_with("--web"))
                .count();
            let states = env::var("FAKE_GH_STATES").unwrap_or_default();
            let states: Vec<&str> = states.split(',').filter(|s| !s.is_empty()).collect();
            let status = states
                .get(reads.saturating_sub(1))
                .or(states.last())
                .copied()
                .unwrap_or("CLEAN");
            println!("{}", pull(&found, status));
        }
        (Some("pr"), Some("ready")) => {
            let n = number(2);
            update(store, |store| {
                let pulls = store["pulls"].as_array_mut().unwrap();
                let found = pulls
                    .iter_mut()
                    .find(|p| p["number"] == n)
                    .unwrap_or_else(|| fail(&format!("no pull request {n}")));
                found["isDraft"] = json!(args.iter().any(|a| a == "--undo"));
            });
        }
        (Some("pr"), Some("merge")) => {
            let n = number(2);
            if env::var_os("FAKE_GH_REFUSE_MERGE").is_some() {
                fail("Pull request is not mergeable: the base branch policy prohibits the merge.");
            }
            let merges = fs::read_to_string(store.with_extension("calls"))
                .unwrap()
                .lines()
                .filter(|line| line.starts_with("pr merge"))
                .count();
            let flaky = env::var("FAKE_GH_FLAKY_MERGE")
                .ok()
                .and_then(|n| n.parse::<usize>().ok())
                .is_some_and(|n| merges <= n);
            if flaky || env::var_os("FAKE_GH_STUCK_MERGE").is_some() {
                fail(
                    &env::var("FAKE_GH_MERGE_ERROR").unwrap_or(
                        "GraphQL: Pull Request is not mergeable (mergePullRequest)".into(),
                    ),
                );
            }
            if env::var_os("FAKE_GH_LEAVE_OPEN").is_some() {
                return;
            }
            let (subject, body) = (
                flag(&args, "--subject").unwrap_or_default(),
                flag(&args, "--body").unwrap_or_default(),
            );
            update(store, |store| {
                let pulls = store["pulls"].as_array_mut().unwrap();
                let found = pulls
                    .iter_mut()
                    .find(|p| p["number"] == n)
                    .unwrap_or_else(|| fail(&format!("no pull request {n}")));
                if found["isDraft"] == true {
                    fail("Pull request is still a draft");
                }
                let commit = squash(found, subject, body);
                found["state"] = json!("MERGED");
                found["mergeCommit"] = json!({ "oid": commit });
            });
        }
        _ => fail(&format!("fake gh: unknown command {}", args.join(" "))),
    }
}
