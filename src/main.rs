fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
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
fn counts_words() {
    assert_eq!(word_count("one two three"), 3);
}