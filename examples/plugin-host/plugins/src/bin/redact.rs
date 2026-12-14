//! redact: replaces e-mail addresses and runs of 12 or more digits (card or
//! account numbers, spaces and dashes allowed) with [redacted].
use std::io::Read;

fn main() {
    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        eprintln!("input is not UTF-8");
        std::process::exit(1);
    }
    let mut out = String::with_capacity(text.len());
    for (i, token) in text.split(' ').enumerate() {
        if i > 0 {
            out.push(' ');
        }
        let digits = token.chars().filter(char::is_ascii_digit).count();
        let numeric = token.chars().all(|c| c.is_ascii_digit() || c == '-');
        let email = token
            .split_once('@')
            .is_some_and(|(user, domain)| !user.is_empty() && domain.contains('.'));
        if email || (numeric && digits >= 12) {
            let end = token.trim_end_matches(['.', ',', ';', '\n']);
            out.push_str("[redacted]");
            out.push_str(&token[end.len()..]);
        } else {
            out.push_str(token);
        }
    }
    print!("{out}");
}
