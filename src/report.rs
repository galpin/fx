use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Triager,
    Proposer,
    Builder,
    Verifier,
    Reviewer,
    Lead,
    Scribe,
    #[serde(rename = "init-checks")]
    InitChecks,
    #[serde(rename = "init-verify-skill")]
    InitVerifySkill,
    Explorer,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Triage,
    #[serde(alias = "shape")]
    Propose,
    Build,
    Fix,
    Verify,
    Review,
    Lead,
    Message,
    Init,
    Explore,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Done,
    Findings,
    Stuck,
    Interrupted,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Bug,
    Feature,
    Performance,
    Docs,
    Chore,
    Question,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Bug,
        Kind::Feature,
        Kind::Performance,
        Kind::Docs,
        Kind::Chore,
        Kind::Question,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Bug => "bug",
            Kind::Feature => "enhancement",
            Kind::Performance => "performance",
            Kind::Docs => "documentation",
            Kind::Chore => "chore",
            Kind::Question => "question",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Triage {
    Ready,
    NeedsInfo,
    Explore,
    NotPlanned,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Spec {
    Yes,
    No,
}

impl Spec {
    pub fn name(self) -> &'static str {
        match self {
            Spec::Yes => "yes",
            Spec::No => "no",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Human {
    None,
    Merge,
    Full,
}

impl Human {
    pub fn name(self) -> &'static str {
        match self {
            Human::None => "none",
            Human::Merge => "merge",
            Human::Full => "full",
        }
    }
}

// A bot's report must carry the whole decision: both values and a reason for each.
pub fn decided(
    spec: Option<Spec>,
    spec_reason: &str,
    human: Option<Human>,
    human_reason: &str,
) -> Result<(), String> {
    if spec.is_none() || human.is_none() {
        return Err("`spec` and `human` are required".into());
    }
    if spec_reason.trim().is_empty() || human_reason.trim().is_empty() {
        return Err("`spec_reason` and `human_reason` must not be blank".into());
    }
    Ok(())
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Verdict {
    pub state: Triage,
    pub kind: Kind,
    pub summary: String,
    #[serde(default)]
    pub questions: Vec<Question>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub reason: String,
    #[serde(default)]
    pub duplicate_of: Option<u64>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub spec: Option<Spec>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub spec_reason: String,
    #[serde(default)]
    pub human: Option<Human>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub human_reason: String,
}

fn null_as_empty<'de, D: serde::Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<String>::deserialize(d)?.unwrap_or_default())
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Question {
    pub question: String,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub recommended: Option<String>,
}

// Bots leave `id` out; factory numbers findings across the change.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Finding {
    #[serde(default)]
    pub id: u32,
    pub file: String,
    pub problem: String,
    pub fix: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "resolution", rename_all = "snake_case")]
pub enum Resolution {
    Fixed { finding: u32 },
    Waived { finding: u32, reason: String },
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(tag = "tool", rename_all = "snake_case")]
pub enum LeadCall {
    RunStep { goal: String },
    WaiveFinding { finding: u32, reason: String },
    AskYou { question: Question },
    GiveUp { reason: String },
}

// The proposer's report.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Propose {
    #[serde(default)]
    pub proposal: String,
    pub summary: String,
    #[serde(default = "standard")]
    pub tier: crate::settings::Tier,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub explore: String,
}

fn standard() -> crate::settings::Tier {
    crate::settings::Tier::Standard
}

// What a builder, fixer or verifier reports.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Step {
    pub outcome: Outcome,
    pub summary: String,
    #[serde(default)]
    pub findings: Vec<Finding>,
    #[serde(default)]
    pub resolutions: Vec<Resolution>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Review {
    pub summary: String,
    #[serde(default)]
    pub findings: Vec<Finding>,
    #[serde(default)]
    pub spec: Option<Spec>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub spec_reason: String,
    #[serde(default)]
    pub human: Option<Human>,
    #[serde(default, deserialize_with = "null_as_empty")]
    pub human_reason: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub message: String,
}

// The verifier's proposal for a repository: how to set a worktree up and how to check it.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
pub struct Checks {
    #[serde(default)]
    pub setup: String,
    pub checks: Vec<Found>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Found {
    pub name: String,
    pub command: String,
    pub found: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_lead_call_and_a_resolution_as_bots_write_them() {
        let call: LeadCall =
            serde_json::from_str(r#"{"tool":"waive_finding","finding":2,"reason":"style only"}"#)
                .unwrap();
        assert_eq!(
            call,
            LeadCall::WaiveFinding {
                finding: 2,
                reason: "style only".into()
            }
        );
        let fixed: Resolution =
            serde_json::from_str(r#"{"resolution":"fixed","finding":1}"#).unwrap();
        assert_eq!(fixed, Resolution::Fixed { finding: 1 });
    }

    #[test]
    fn a_verdict_logged_before_titles_still_loads() {
        let old =
            r#"{"state":"ready","kind":"bug","summary":"s","body":"<!-- fx:issue v1 bug -->"}"#;
        let verdict: Verdict = serde_json::from_str(old).unwrap();
        assert_eq!(verdict.title, None);
    }

    #[test]
    fn a_verdict_reads_a_null_reason_as_an_empty_one() {
        let null_reason = r#"{"state":"ready","kind":"bug","summary":"s","reason":null}"#;
        let verdict: Verdict = serde_json::from_str(null_reason).unwrap();
        assert!(verdict.reason.is_empty());
    }

    #[test]
    fn a_decision_needs_both_values_and_both_reasons() {
        assert!(decided(Some(Spec::No), "copy", Some(Human::None), "tiny").is_ok());
        assert!(decided(None, "copy", Some(Human::None), "tiny").is_err());
        assert!(decided(Some(Spec::No), "copy", Some(Human::None), " ").is_err());
    }

    #[test]
    fn human_orders_none_merge_full() {
        assert!(Human::None < Human::Merge && Human::Merge < Human::Full);
    }

    #[test]
    fn a_verdict_reads_a_title_when_it_carries_one() {
        let retitled =
            r#"{"state":"ready","kind":"bug","summary":"s","title":"Retry sends twice"}"#;
        let verdict: Verdict = serde_json::from_str(retitled).unwrap();
        assert_eq!(verdict.title.as_deref(), Some("Retry sends twice"));
    }
}
