fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

fn char_count(text: &str) -> usize {
    text.chars().filter(|c|!c.is_whitespace()).count()
}

fn main() {
    let text = "dev containers make setup easy";
    println!("Words: {}", word_count(text));
}

#[cfg(test)]
mod tests {
    use super::*;
}

#[test]
fn counts_chars() {
    assert_eq!(char_count("a b c"), 3);
}
fn counts_words() {
    assert_eq!(word_count("one two three"), 3);
}