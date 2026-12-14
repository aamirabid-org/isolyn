//! word_count: counts lines, words and characters of a document.
use std::io::Read;

fn main() {
    let mut text = String::new();
    if std::io::stdin().read_to_string(&mut text).is_err() {
        eprintln!("input is not UTF-8");
        std::process::exit(1);
    }
    println!(
        "{{\"lines\":{},\"words\":{},\"chars\":{}}}",
        text.lines().count(),
        text.split_whitespace().count(),
        text.chars().count()
    );
}
