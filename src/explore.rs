use crate::{bot, parent};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Deserialize, Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum List {
    Next,
    Later,
}

#[derive(Deserialize, Serialize, Clone, Debug)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    AddIssue {
        list: List,
        title: String,
        #[serde(default)]
        summary: String,
        note: Option<String>,
        position: Option<usize>,
    },
    RemoveIssue {
        id: String,
    },
    MoveIssue {
        id: String,
        list: List,
        position: Option<usize>,
    },
    EditIssue {
        id: String,
        title: Option<String>,
        summary: Option<String>,
        note: Option<String>,
    },
    SetOutline {
        outcome: String,
        #[serde(default)]
        decided: Vec<String>,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Actions {
    actions: Vec<Action>,
}

// A draft in Next, or a line in Later, which has no summary.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Item {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    pub note: Option<String>,
}

#[derive(Default, Debug)]
pub struct Breakdown {
    pub outcome: String,
    pub decided: Vec<String>,
    pub next: Vec<Item>,
    pub later: Vec<Item>,
    drafts: u32,
    lines: u32,
}

// What a reply's actions did: each applied action as shown, and why each other was refused.
#[derive(Default, Debug)]
pub struct Applied {
    pub actions: Vec<Value>,
    pub refused: Vec<String>,
}

impl Breakdown {
    pub fn new(later: &[parent::Later]) -> Self {
        let mut breakdown = Breakdown::default();
        for line in later {
            let id = breakdown.id(List::Later);
            breakdown.later.push(Item {
                id,
                title: line.title.clone(),
                summary: None,
                note: line.note.clone(),
            });
        }
        breakdown
    }

    // Applies the actions in the reply's json block in order. Err when the block is missing or
    // does not parse, and then nothing is applied.
    pub fn apply(&mut self, reply: &str) -> Result<Applied, String> {
        let (_, block) = bot::json_block(reply)?;
        let Actions { actions } = serde_json::from_str(&block).map_err(|e| e.to_string())?;
        let mut applied = Applied::default();
        for action in &actions {
            match self.act(action) {
                Ok(shown) => applied.actions.push(shown),
                Err(reason) => applied.refused.push(reason),
            }
        }
        Ok(applied)
    }

    fn act(&mut self, action: &Action) -> Result<Value, String> {
        let mut shown = serde_json::to_value(action).expect("an action serialises");
        match action {
            Action::AddIssue {
                list,
                title,
                summary,
                note,
                position,
            } => {
                let item = Item {
                    id: self.id(*list),
                    title: title.clone(),
                    summary: (*list == List::Next).then(|| summary.clone()),
                    note: note.clone(),
                };
                shown["id"] = json!(item.id);
                self.insert(*list, item, *position);
            }
            Action::RemoveIssue { id } => {
                self.take(id)?;
            }
            Action::MoveIssue { id, list, position } => {
                let (from, mut item) = self.take(id)?;
                if from != *list {
                    item.id = self.id(*list);
                    item.summary = (*list == List::Next).then(String::new);
                    shown["as"] = json!(item.id);
                }
                self.insert(*list, item, *position);
            }
            Action::EditIssue {
                id,
                title,
                summary,
                note,
            } => {
                check(id)?;
                let item = self
                    .next
                    .iter_mut()
                    .chain(&mut self.later)
                    .find(|i| i.id == *id)
                    .ok_or_else(|| missing(id))?;
                if let Some(title) = title {
                    item.title = title.clone();
                }
                if let (Some(old), Some(new)) = (&mut item.summary, summary) {
                    *old = new.clone();
                }
                if note.is_some() {
                    item.note = note.clone();
                }
            }
            Action::SetOutline { outcome, decided } => {
                self.outcome = outcome.clone();
                self.decided = decided.clone();
            }
        }
        Ok(shown)
    }

    // Drafts and Later lines number apart, and a number is never given out twice.
    fn id(&mut self, list: List) -> String {
        match list {
            List::Next => {
                self.drafts += 1;
                format!("d{}", self.drafts)
            }
            List::Later => {
                self.lines += 1;
                format!("l{}", self.lines)
            }
        }
    }

    fn list(&mut self, list: List) -> &mut Vec<Item> {
        match list {
            List::Next => &mut self.next,
            List::Later => &mut self.later,
        }
    }

    fn insert(&mut self, list: List, item: Item, position: Option<usize>) {
        let items = self.list(list);
        let at = position.map_or(items.len(), |p| p.min(items.len()));
        items.insert(at, item);
    }

    fn take(&mut self, id: &str) -> Result<(List, Item), String> {
        check(id)?;
        for list in [List::Next, List::Later] {
            let items = self.list(list);
            if let Some(at) = items.iter().position(|i| i.id == id) {
                return Ok((list, items.remove(at)));
            }
        }
        Err(missing(id))
    }
}

// What an item's state allows. Drafts and Later lines allow everything.
fn check(id: &str) -> Result<(), String> {
    if id.starts_with('#') {
        return Err(format!(
            "{id} is filed, and filed sub-issues cannot be changed yet"
        ));
    }
    Ok(())
}

fn missing(id: &str) -> String {
    format!("there is no {id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(actions: Value) -> String {
        format!("Here.\n```json\n{}\n```\n", json!({ "actions": actions }))
    }

    fn add(list: &str, title: &str) -> Value {
        json!({ "tool": "add_issue", "list": list, "title": title, "summary": "s" })
    }

    fn ids(items: &[Item]) -> Vec<&str> {
        items.iter().map(|i| i.id.as_str()).collect()
    }

    #[test]
    fn actions_apply_in_order() {
        let mut breakdown = Breakdown::default();
        let applied = breakdown
            .apply(&reply(json!([
                add("next", "One"),
                { "tool": "move_issue", "id": "d1", "list": "later", "position": 0 },
            ])))
            .unwrap();
        assert!(breakdown.next.is_empty());
        assert_eq!(ids(&breakdown.later), ["l1"]);
        assert_eq!(breakdown.later[0].title, "One");
        assert_eq!(breakdown.later[0].summary, None);
        assert_eq!(applied.actions[0]["id"], "d1");
        assert_eq!(applied.actions[1]["as"], "l1");
    }

    #[test]
    fn a_draft_id_is_never_reused() {
        let mut breakdown = Breakdown::default();
        breakdown
            .apply(&reply(json!([
                add("next", "One"),
                { "tool": "remove_issue", "id": "d1" },
                add("next", "Two"),
            ])))
            .unwrap();
        assert_eq!(ids(&breakdown.next), ["d2"]);
    }

    #[test]
    fn later_lines_from_the_body_are_numbered_first() {
        let mut breakdown = Breakdown::new(&[parent::Later {
            title: "Old".into(),
            note: None,
        }]);
        breakdown
            .apply(&reply(json!([add("later", "New")])))
            .unwrap();
        assert_eq!(ids(&breakdown.later), ["l1", "l2"]);
    }

    #[test]
    fn a_position_places_the_item_and_one_past_the_end_appends() {
        let mut breakdown = Breakdown::default();
        breakdown
            .apply(&reply(json!([
                add("next", "A"),
                add("next", "B"),
                { "tool": "add_issue", "list": "next", "title": "C", "position": 0 },
                { "tool": "move_issue", "id": "d1", "list": "next", "position": 9 },
            ])))
            .unwrap();
        assert_eq!(ids(&breakdown.next), ["d3", "d2", "d1"]);
        assert_eq!(breakdown.next[0].summary.as_deref(), Some(""));
    }

    #[test]
    fn a_later_line_moved_to_next_becomes_a_draft() {
        let mut breakdown = Breakdown::default();
        breakdown
            .apply(&reply(json!([
                add("later", "A"),
                { "tool": "move_issue", "id": "l1", "list": "next" },
                { "tool": "edit_issue", "id": "d1", "summary": "now", "note": "first" },
            ])))
            .unwrap();
        assert!(breakdown.later.is_empty());
        let draft = &breakdown.next[0];
        assert_eq!(
            (
                draft.id.as_str(),
                draft.summary.as_deref(),
                draft.note.as_deref()
            ),
            ("d1", Some("now"), Some("first"))
        );
    }

    #[test]
    fn an_unknown_or_filed_item_is_refused_and_the_rest_apply() {
        let mut breakdown = Breakdown::default();
        let applied = breakdown
            .apply(&reply(json!([
                { "tool": "remove_issue", "id": "d9" },
                { "tool": "edit_issue", "id": "#147", "title": "x" },
                add("next", "One"),
                { "tool": "set_outline", "outcome": "Done", "decided": ["a"] },
            ])))
            .unwrap();
        assert_eq!(
            applied.refused,
            [
                "there is no d9",
                "#147 is filed, and filed sub-issues cannot be changed yet"
            ]
        );
        assert_eq!(ids(&breakdown.next), ["d1"]);
        assert_eq!(
            (breakdown.outcome.as_str(), breakdown.decided.len()),
            ("Done", 1)
        );
    }

    #[test]
    fn a_missing_or_malformed_block_applies_nothing() {
        let mut breakdown = Breakdown::default();
        assert_eq!(
            breakdown.apply("No block.").unwrap_err(),
            "no fenced json block"
        );
        let unknown = reply(json!([add("next", "One"), { "tool": "file_issue" }]));
        assert!(breakdown.apply(&unknown).is_err());
        assert!(breakdown.apply("```json\n{\"actions\": [\n```").is_err());
        assert!(breakdown.next.is_empty());
    }
}
