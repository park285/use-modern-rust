//! 매니페스트의 몇 가지 키만 읽는다. 해석하지 못한 값은 추측하지 않고 오류로 돌려준다.

pub struct Entry {
    pub line: usize,
    pub keys: Vec<String>,
    /// 테이블 머리글이면 `None`이다.
    pub value: Option<String>,
}

pub fn entries(contents: &str) -> Result<Vec<Entry>, String> {
    let mut entries = Vec::new();
    let mut section = Some(Vec::new());
    for (line, text) in statements(contents)? {
        let unsupported = || format!("{line}: unsupported TOML: {text}");
        if text.starts_with("[[") {
            section = None;
        } else if let Some(header) = text.strip_prefix('[') {
            let header = header.strip_suffix(']').ok_or_else(unsupported)?;
            let keys = key_path(header).ok_or_else(unsupported)?;
            section = Some(keys.clone());
            entries.push(Entry {
                line,
                keys,
                value: None,
            });
        } else if let Some(section) = &section {
            let equals = find_unquoted(&text, '=').ok_or_else(unsupported)?;
            let mut keys = section.clone();
            keys.extend(key_path(&text[..equals]).ok_or_else(unsupported)?);
            entries.push(Entry {
                line,
                keys,
                value: Some(text[equals + 1..].trim().to_owned()),
            });
        }
    }
    Ok(entries)
}

/// 주석을 제거하고, 여러 줄에 걸친 문자열과 배열을 한 문장으로 묶는다.
fn statements(contents: &str) -> Result<Vec<(usize, String)>, String> {
    let mut statements = Vec::new();
    let mut text = String::new();
    let mut start = 1;
    let mut line = 1;
    let mut depth = 0_usize;
    let mut rest = contents;
    while let Some(character) = rest.chars().next() {
        let mut length = character.len_utf8();
        match character {
            '#' => {
                rest = &rest[rest.find('\n').unwrap_or(rest.len())..];
                continue;
            }
            '"' | '\'' => {
                length = string_length(rest)
                    .ok_or_else(|| format!("{line}: unterminated TOML string"))?;
            }
            '[' | '{' => depth += 1,
            ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if character == '\n' && depth == 0 {
            push_statement(&mut statements, start, &mut text);
            start = line + 1;
        } else {
            text.push_str(&rest[..length]);
        }
        line += rest[..length].matches('\n').count();
        rest = &rest[length..];
    }
    if depth != 0 {
        return Err(format!("{start}: unterminated TOML value"));
    }
    push_statement(&mut statements, start, &mut text);
    Ok(statements)
}

fn push_statement(statements: &mut Vec<(usize, String)>, line: usize, text: &mut String) {
    if !text.trim().is_empty() {
        statements.push((line, text.trim().to_owned()));
    }
    text.clear();
}

/// `input`의 맨 앞에 있는 문자열의 길이를 따옴표까지 포함해 구한다.
fn string_length(input: &str) -> Option<usize> {
    let quote = input.chars().next()?;
    let triple = [quote; 3].iter().collect::<String>();
    let is_multiline = input.starts_with(&triple);
    let mut index = if is_multiline { 3 } else { 1 };
    loop {
        let rest = &input[index..];
        let character = rest.chars().next()?;
        if character == quote && (!is_multiline || rest.starts_with(&triple)) {
            let quotes = rest.chars().take_while(|next| *next == quote).count();
            return Some(index + if is_multiline { quotes.min(5) } else { 1 });
        }
        if character == '\n' && !is_multiline {
            return None;
        }
        index += character.len_utf8();
        if character == '\\' && quote == '"' {
            index += rest[1..].chars().next()?.len_utf8();
        }
    }
}

fn find_unquoted(text: &str, wanted: char) -> Option<usize> {
    let mut index = 0;
    while let Some(character) = text[index..].chars().next() {
        if character == wanted {
            return Some(index);
        }
        index += match character {
            '"' | '\'' => string_length(&text[index..])?,
            _ => character.len_utf8(),
        };
    }
    None
}

fn split_unquoted(mut text: &str, separator: char) -> Vec<&str> {
    let mut parts = Vec::new();
    while let Some(index) = find_unquoted(text, separator) {
        parts.push(text[..index].trim());
        text = &text[index + separator.len_utf8()..];
    }
    parts.push(text.trim());
    parts
}

fn key_path(text: &str) -> Option<Vec<String>> {
    split_unquoted(text, '.')
        .into_iter()
        .map(|key| {
            let is_bare = !key.is_empty()
                && key
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'));
            if is_bare {
                Some(key.to_owned())
            } else {
                string(key)
            }
        })
        .collect()
}

/// 한 줄 문자열을 읽는다. `\"`와 `\\` 외의 이스케이프가 있거나 여러 줄 문자열이면 `None`이다.
pub fn string(value: &str) -> Option<String> {
    let quote = value
        .chars()
        .next()
        .filter(|first| matches!(first, '"' | '\''))?;
    if string_length(value)? != value.len()
        || value.starts_with(&[quote; 3].iter().collect::<String>())
    {
        return None;
    }
    let inner = value.strip_prefix(quote)?.strip_suffix(quote)?;
    if quote == '\'' {
        return Some(inner.to_owned());
    }
    let mut text = String::new();
    let mut characters = inner.chars();
    while let Some(character) = characters.next() {
        text.push(match character {
            '\\' => characters
                .next()
                .filter(|next| matches!(next, '"' | '\\'))?,
            _ => character,
        });
    }
    Some(text)
}

pub fn string_array(value: &str) -> Option<Vec<String>> {
    let items = value.strip_prefix('[')?.strip_suffix(']')?;
    split_unquoted(items, ',')
        .into_iter()
        .filter(|item| !item.is_empty())
        .map(string)
        .collect()
}

pub fn is_workspace_table(value: &str) -> bool {
    value.split_whitespace().collect::<String>() == "{workspace=true}"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_end_of_every_string_form() {
        for (input, length) in [
            (r#""" tail"#, 2),
            (r#""a\"b" tail"#, 6),
            (r#"'a\' tail"#, 4),
            ("\"\"\"a\n\"b\"\"\"\" tail", 11),
            ("'''a\n''' tail", 8),
        ] {
            assert_eq!(string_length(input), Some(length), "{input:?}");
        }
        assert_eq!(string_length("\"a\nb\""), None);
    }

    #[test]
    fn decodes_only_the_escapes_it_knows() {
        let decoded = string(r#""cfg(os = \"a\\b\")""#);
        assert_eq!(decoded.as_deref(), Some(r#"cfg(os = "a\b")"#));
        for value in [r#""\u0041""#, r#""""a""""#, r#""a" "b""#, "a"] {
            assert_eq!(string(value), None, "{value}");
        }
    }

    #[test]
    fn joins_multiline_values_and_reports_the_first_line() {
        let contents = "a = 1 # x\nb = [ # y\n  \"#1\",\n  'c,d',\n]\n[[t]]\nskipped = 1\n[u.\"v.w\"]\nx = 2\n";
        let entries = entries(contents).expect("supported TOML");
        let found: Vec<_> = entries
            .iter()
            .map(|entry| (entry.line, entry.keys.join("/"), entry.value.is_some()))
            .collect();
        assert_eq!(
            found,
            [
                (1, "a".to_owned(), true),
                (2, "b".to_owned(), true),
                (8, "u/v.w".to_owned(), false),
                (9, "u/v.w/x".to_owned(), true),
            ]
        );
        let array = entries[1].value.as_deref().and_then(string_array);
        assert_eq!(array, Some(vec!["#1".to_owned(), "c,d".to_owned()]));
    }
}
