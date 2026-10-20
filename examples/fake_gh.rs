// A fake GitHub CLI for factory's tests and evals. It answers the gh commands factory runs from
// the JSON store FAKE_GH_STORE names ({"issues": [{"number", "title", "body", "comments", "labels",
// "assignees"}], "labels": []}), and appends each command to <store>.calls.
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::Path;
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
        (_, value) => value.clone(),
    };
    Value::Object(
        fields
            .split(',')
            .map(|f| (f.to_string(), field(f)))
            .collect(),
    )
}

fn list(value: &mut Value, key: &str) -> Vec<String> {
    let items = value[key].as_array().cloned().unwrap_or_default();
    items
        .iter()
        .filter_map(|v| v.as_str().map(String::from))
        .collect()
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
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
            .unwrap_or_else(|| fail(&format!("no issue {n}")))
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
        (Some("auth"), Some("status")) => {
            if env::var_os("FAKE_GH_SIGNED_OUT").is_some() {
                fail("You are not logged into any GitHub hosts.");
            }
        }
        (Some("issue"), Some("list")) => {
            let fields = flag(&args, "--json").unwrap_or("number,title");
            let issues: Vec<Value> = load(store)["issues"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|i| i["state"] != "closed")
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
        (Some("issue"), Some("edit")) => {
            let n = number(2);
            let body = (flag(&args, "--body-file") == Some("-")).then(stdin);
            let split = |name: &str| -> Vec<String> {
                flag(&args, name)
                    .map(|v| v.split(',').map(String::from).collect())
                    .unwrap_or_default()
            };
            let (add, remove) = (split("--add-label"), split("--remove-label"));
            let assignee = flag(&args, "--add-assignee").map(String::from);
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
        _ => fail(&format!("fake gh: unknown command {}", args.join(" "))),
    }
}
