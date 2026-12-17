//! Every public enum, and every public struct with public fields, says
//! whether it may grow: `#[non_exhaustive]`, or a `// Exhaustive: <why>`
//! comment for one closed by nature. A variant or field added after a
//! release breaks every downstream exhaustive `match` or struct literal.

/// The items of `source` that say neither, by line and name.
fn unmarked(source: &str) -> Vec<(usize, String)> {
    let lines: Vec<&str> = source.lines().collect();
    let mut found = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let Some(name) = declared(line, &lines[index + 1..]) else {
            continue;
        };
        let marked = lines[..index]
            .iter()
            .rev()
            .map(|line| line.trim())
            .take_while(|line| line.starts_with('#') || line.starts_with("//"))
            .any(|line| line == "#[non_exhaustive]" || line.starts_with("// Exhaustive: "));
        if !marked {
            found.push((index + 1, name));
        }
    }
    found
}

/// The name of the public enum `line` opens, unless it is uninhabited, or
/// of the public struct, if a field in `rest` is public.
fn declared(line: &str, rest: &[&str]) -> Option<String> {
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];
    let (kind, after) = trimmed
        .strip_prefix("pub enum ")
        .map(|after| ("enum", after))
        .or_else(|| {
            trimmed
                .strip_prefix("pub struct ")
                .map(|after| ("struct", after))
        })?;
    let name: String = after
        .chars()
        .take_while(|c| c.is_alphanumeric() || *c == '_')
        .collect();
    if !trimmed.trim_end().ends_with('{') {
        return None;
    }
    let close = format!("{indent}}}");
    let field = format!("{indent}    pub ");
    let public_field = rest
        .iter()
        .take_while(|line| **line != close)
        .filter_map(|line| line.strip_prefix(field.as_str()))
        .any(|field| {
            field
                .split_once(':')
                .is_some_and(|(name, _)| !name.contains(' '))
        });
    (kind == "enum" || public_field).then_some(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::rust_files;
    use std::fs;

    #[test]
    fn an_enum_or_a_struct_with_public_fields_must_say() {
        let source = "\
pub enum Open {
    A,
}
pub struct Fields {
    pub a: u8,
}
pub struct Private {
    a: u8,
}
pub enum Uninhabited {}
";
        let names: Vec<_> = unmarked(source).into_iter().map(|(_, name)| name).collect();
        assert_eq!(names, ["Open", "Fields"]);
    }

    #[test]
    fn non_exhaustive_or_a_reason_says() {
        let source = "\
/// Docs.
#[derive(Clone)]
#[non_exhaustive]
pub enum Grows {
    A,
}
#[derive(Clone)]
// Exhaustive: on or off.
pub enum Closed {
    On,
    Off,
}
";
        assert_eq!(unmarked(source), []);
    }

    #[test]
    fn the_library_says_for_every_type() {
        let root = crate::process::workspace_root();
        let mut files = Vec::new();
        rust_files(&root.join("src"), &mut files).unwrap();
        files.sort();
        let report: Vec<String> = files
            .iter()
            .flat_map(|file| {
                let source = fs::read_to_string(file).unwrap();
                unmarked(&source)
                    .into_iter()
                    .map(move |(line, name)| format!("{}:{line}: {name}", file.display()))
            })
            .collect();
        assert!(
            report.is_empty(),
            "mark each `#[non_exhaustive]`, or say `// Exhaustive: <why>` if it is closed by nature:\n{}",
            report.join("\n")
        );
    }
}
