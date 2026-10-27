const TITLE_MAX: usize = 72;

pub fn split(idea: &str) -> Option<(String, String)> {
    let idea = idea.trim();
    if idea.is_empty() {
        return None;
    }
    let (first, rest) = idea.split_once('\n').unwrap_or((idea, ""));
    let first = first.trim();
    let cut = cut(first);
    let (title, tail) = first.split_at(cut);
    let body = format!("{}\n{rest}", tail.trim_start());
    Some((title.trim_end().to_string(), body.trim().to_string()))
}

fn cut(line: &str) -> usize {
    let Some((end, _)) = line.char_indices().nth(TITLE_MAX) else {
        return line.len();
    };
    if line[end..].starts_with(' ') {
        return end;
    }
    line[..end].rfind(' ').unwrap_or(end)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(title: &str, body: &str) -> Option<(String, String)> {
        Some((title.to_string(), body.to_string()))
    }

    #[test]
    fn one_line_has_no_body() {
        assert_eq!(split("copy branch name"), pair("copy branch name", ""));
    }

    #[test]
    fn the_rest_of_several_lines_is_the_body() {
        assert_eq!(
            split("title\n\nmore\ndetail\n"),
            pair("title", "more\ndetail")
        );
    }

    #[test]
    fn a_long_line_is_cut_at_a_word() {
        let line = format!("{} tail words", "word ".repeat(15).trim_end());
        let (title, body) = split(&line).unwrap();
        assert!(
            title.chars().count() <= 72 && title.ends_with("word"),
            "{title}"
        );
        assert_eq!(format!("{title} {body}"), line);
    }

    #[test]
    fn a_long_line_with_no_space_is_cut_at_the_limit() {
        let line = "x".repeat(100);
        assert_eq!(split(&line), pair(&"x".repeat(72), &"x".repeat(28)));
    }

    #[test]
    fn blank_is_refused() {
        assert_eq!(split(" \n "), None);
    }
}
