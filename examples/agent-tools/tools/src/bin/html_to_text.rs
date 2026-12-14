//! html_to_text: reduce an HTML page the agent fetched to readable text.
//! Drops tags, comments and the contents of script and style elements,
//! decodes the common entities and collapses whitespace.
use std::process::ExitCode;

fn main() -> ExitCode {
    isolyn_example_agent_tools::run(html_to_text)
}

fn html_to_text(html: &str) -> Result<String, String> {
    let lower = html.to_ascii_lowercase();
    let mut text = String::with_capacity(html.len() / 2);
    let mut i = 0;
    while i < html.len() {
        let rest = &lower[i..];
        if rest.starts_with("<!--") {
            i += rest.find("-->").map_or(rest.len(), |end| end + 3);
        } else if let Some(element) = ["script", "style"]
            .into_iter()
            .find(|name| rest.starts_with(&format!("<{name}")))
        {
            let close = format!("</{element}");
            i += rest.find(&close).map_or(rest.len(), |end| {
                end + rest[end..].find('>').map_or(rest.len() - end, |gt| gt + 1)
            });
            text.push(' ');
        } else if rest.starts_with('<') {
            i += rest.find('>').map_or(rest.len(), |end| end + 1);
            text.push(' ');
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            text.push_str(&decode_entities(&html[i..i + end]));
            i += end;
        }
    }
    let words: Vec<&str> = text.split_whitespace().collect();
    if words.is_empty() {
        return Err("the page has no text content".to_owned());
    }
    Ok(words.join(" ") + "\n")
}

fn decode_entities(text: &str) -> String {
    text.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}
