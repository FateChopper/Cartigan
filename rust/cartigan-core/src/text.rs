//! String helpers that keep the length and trimming rules of saved R370 libraries.

/// Length in UTF-16 units, which is how existing limits are defined.
pub(crate) fn len16(value: &str) -> usize {
    value.chars().map(char::len_utf16).sum()
}

/// Trims control characters and spaces, but not other Unicode white space.
pub(crate) fn trim(value: &str) -> &str {
    value.trim_matches(|c| c <= ' ')
}

/// The longest prefix of at most `limit` UTF-16 units that doesn't split a character.
pub(crate) fn truncate16(value: &str, limit: usize) -> &str {
    let mut used = 0;
    for (index, c) in value.char_indices() {
        used += c.len_utf16();
        if used > limit {
            return &value[..index];
        }
    }
    value
}

/// Removes the extension from the last path segment.
pub(crate) fn stem(path: &str) -> &str {
    match path.rfind('.') {
        Some(dot) if path.rfind('/').is_none_or(|slash| dot > slash) => &path[..dot],
        _ => path,
    }
}

/// Folds case and drops everything up to the innermost `ROMs/` folder.
pub(crate) fn library_relative(path: &str) -> String {
    let lower = path.to_lowercase();
    match format!("/{lower}").rfind("/roms/") {
        Some(at) => lower[at + 5..].to_owned(),
        None => lower,
    }
}
