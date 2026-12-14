//! glob_grep: print the lines of a document that match a glob pattern.
//! Input: the pattern on the first line, the document after it.
//! `*` matches any run of characters and `?` any single character.
//!
//! The matcher backtracks naively, as many hand-written matchers do. A
//! pattern with many stars against a long line that almost matches takes
//! time that grows like a binomial coefficient, so a hostile pattern keeps
//! the tool busy for hours. Isolyn's deadline is what stops it.
use std::process::ExitCode;

fn main() -> ExitCode {
    isolyn_example_agent_tools::run(glob_grep)
}

fn glob_grep(input: &str) -> Result<String, String> {
    let (pattern, document) = input
        .split_once('\n')
        .ok_or("expected a pattern line followed by the document")?;
    let pattern: Vec<char> = pattern.chars().collect();
    if pattern.is_empty() {
        return Err("the pattern is empty".to_owned());
    }
    let mut out = String::new();
    let mut matches = 0;
    for (number, line) in document.lines().enumerate() {
        let line: Vec<char> = line.chars().collect();
        if matches_at(&pattern, &line) {
            matches += 1;
            out.push_str(&format!(
                "{}: {}\n",
                number + 1,
                line.iter().collect::<String>()
            ));
        }
    }
    out.push_str(&format!("{matches} matching lines\n"));
    Ok(out)
}

fn matches_at(pattern: &[char], text: &[char]) -> bool {
    match pattern.split_first() {
        None => text.is_empty(),
        Some(('*', rest)) => (0..=text.len()).any(|skip| matches_at(rest, &text[skip..])),
        Some((&p, rest)) => text
            .split_first()
            .is_some_and(|(&c, tail)| (p == '?' || p == c) && matches_at(rest, tail)),
    }
}
