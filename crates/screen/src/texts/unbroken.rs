/// `text` with an unbreakable space between two words when `belong_together` says so.
pub fn unbroken(text: &str, belong_together: impl Fn(&str, &str) -> bool) -> String {
    let mut result = String::with_capacity(text.len());
    let mut words = text.split(' ').peekable();
    while let Some(word) = words.next() {
        result.push_str(word);
        if let Some(next) = words.peek() {
            result.push(if belong_together(word, next) {
                '\u{a0}'
            } else {
                ' '
            });
        }
    }
    result
}

/// Whether `word` ends with a number and `next` is one of `units`, before a mark or not.
pub fn is_quantity(word: &str, next: &str, units: &[&str]) -> bool {
    let next = next.trim_end_matches(['.', ',', '!', '?', ':', ';']);
    word.ends_with(|letter: char| letter.is_ascii_digit()) && units.contains(&next)
}
