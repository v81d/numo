pub fn truncate(text: &str, max_chars: usize) -> String {
    let mut chars = text.chars();
    let truncated: String = chars.by_ref().take(max_chars).collect();

    if chars.next().is_some() {
        format!("{truncated}…")
    } else {
        truncated
    }
}

/// Return the correct word inflection based on a count.
pub fn inflect<'a, T: PartialEq + From<u8>>(
    count: T,
    singular: &'a str,
    plural: &'a str,
) -> &'a str {
    if count == T::from(1) {
        singular
    } else {
        plural
    }
}
