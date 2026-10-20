use crate::gh::Issue;

// Ends every comment factory writes, so a verdict's basis can leave them out.
pub const SIGNED: &str = "<!-- fx -->";

// What a verdict stands on: the body and what people said. factory's own comments don't count.
pub fn basis(issue: &Issue) -> String {
    let said: String = issue
        .comments
        .iter()
        .filter(|c| !c.body.trim_end().ends_with(SIGNED))
        .map(|c| {
            format!(
                "\n\n@{}: {}",
                c.author.login,
                c.body.replace("\r\n", "\n").trim()
            )
        })
        .collect();
    format!("{}{said}", issue.body.replace("\r\n", "\n").trim())
}
