use crate::log::Decision;
use crate::report::{Human, Review};
use crate::settings::Limits;

const FLOOR_FILES: [&str; 2] = ["Cargo.toml", "package.json"];

// The floors a diff sets, from `git diff --numstat`: one reason per path or limit that holds `human` at merge or above.
pub fn floors(numstat: &str, limits: Limits) -> Vec<String> {
    let mut floors = Vec::new();
    let (mut files, mut lines) = (0u64, 0u64);
    for row in numstat.lines() {
        let mut cols = row.splitn(3, '\t');
        let (Some(added), Some(removed), Some(path)) = (cols.next(), cols.next(), cols.next())
        else {
            continue;
        };
        files += 1;
        lines += added.parse().unwrap_or(0u64) + removed.parse().unwrap_or(0u64);
        if floor_path(path) {
            floors.push(path.to_string());
        }
    }
    if files > u64::from(limits.files) {
        floors.push(format!("{files} files changed, over {}", limits.files));
    }
    if lines > u64::from(limits.lines) {
        floors.push(format!("{lines} lines changed, over {}", limits.lines));
    }
    floors
}

fn floor_path(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with("openspec/specs/")
        || path.starts_with(".github/")
        || FLOOR_FILES.contains(&name)
        || path.to_lowercase().contains("auth")
}

// The reviewer's decision, with `human` raised to the prior and the floors, never lowered.
pub fn settle(prior: Option<&Decision>, review: &Review, floors: Vec<String>) -> Option<Decision> {
    let (spec, human) = (review.spec?, review.human?);
    let floor = if floors.is_empty() {
        Human::None
    } else {
        Human::Merge
    };
    let human = human.max(floor).max(prior.map_or(Human::None, |p| p.human));
    Some(Decision {
        spec,
        spec_reason: review.spec_reason.clone(),
        human,
        human_reason: review.human_reason.clone(),
        floors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::Spec;

    const LIMITS: Limits = Limits {
        fixes: 2,
        lead_steps: 6,
        files: 3,
        lines: 100,
    };

    fn row(path: &str) -> String {
        format!("1\t1\t{path}\n")
    }

    #[test]
    fn a_small_change_to_ordinary_files_has_no_floor() {
        assert!(floors(&(row("src/ui.rs") + &row("README.md")), LIMITS).is_empty());
    }

    #[test]
    fn each_floor_path_is_named() {
        for path in [
            "openspec/specs/triage/spec.md",
            ".github/workflows/ci.yml",
            "Cargo.toml",
            "ui/package.json",
            "crates/x/Cargo.toml",
            "src/auth.rs",
            "src/Authorize.rs",
        ] {
            assert_eq!(floors(&row(path), LIMITS), [path], "{path}");
        }
    }

    #[test]
    fn near_misses_are_not_floors() {
        for path in [
            "openspec/changes/x/spec.md",
            "src/github.rs",
            "Cargo.lock",
            "docs/package.jsonc",
        ] {
            assert!(floors(&row(path), LIMITS).is_empty(), "{path}");
        }
    }

    #[test]
    fn the_file_limit_is_exceeded_not_met() {
        let at = ["a", "b", "c"].map(row).concat();
        assert!(floors(&at, LIMITS).is_empty());
        let over = at + &row("d");
        assert_eq!(floors(&over, LIMITS), ["4 files changed, over 3"]);
    }

    #[test]
    fn the_line_limit_counts_added_plus_removed_and_binary_files_as_none() {
        assert!(floors("60\t40\ta\n-\t-\tb.png\n", LIMITS).is_empty());
        assert_eq!(
            floors("60\t41\ta\n", LIMITS),
            ["101 lines changed, over 100"]
        );
    }

    fn review(human: Human) -> Review {
        Review {
            summary: "s".into(),
            findings: Vec::new(),
            spec: Some(Spec::No),
            spec_reason: "copy".into(),
            human: Some(human),
            human_reason: "small".into(),
        }
    }

    fn prior(human: Human) -> Decision {
        Decision {
            spec: Spec::No,
            spec_reason: "t".into(),
            human,
            human_reason: "t".into(),
            floors: Vec::new(),
        }
    }

    #[test]
    fn a_floor_holds_human_at_merge_whatever_the_bot_says() {
        let settled = settle(None, &review(Human::None), vec!["Cargo.toml".into()]).unwrap();
        assert_eq!(settled.human, Human::Merge);
        assert_eq!(settled.floors, ["Cargo.toml"]);
    }

    #[test]
    fn a_lower_reviewer_value_is_ignored_and_a_higher_one_recorded() {
        let full = prior(Human::Full);
        assert_eq!(
            settle(Some(&full), &review(Human::None), Vec::new())
                .unwrap()
                .human,
            Human::Full
        );
        let none = prior(Human::None);
        assert_eq!(
            settle(Some(&none), &review(Human::Merge), Vec::new())
                .unwrap()
                .human,
            Human::Merge
        );
        assert_eq!(
            settle(None, &review(Human::None), Vec::new())
                .unwrap()
                .human,
            Human::None
        );
    }

    #[test]
    fn the_reasons_and_spec_are_the_reviewers() {
        let settled = settle(Some(&prior(Human::Full)), &review(Human::None), Vec::new()).unwrap();
        assert_eq!(settled.spec_reason, "copy");
        assert_eq!(settled.human_reason, "small");
    }
}
