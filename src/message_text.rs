//! Localization at the presentation boundary for messages originating in Rust.
//! Template arguments are copied verbatim, including file names and user input.
use crate::MessageText;
use slint::{ComponentHandle, Global, SharedString};
use std::{collections::HashMap, sync::LazyLock};

type Entry = [String; 4];

struct Pattern {
    entry: usize,
    parts: Vec<String>,
}

struct Catalog {
    entries: Vec<Entry>,
    exact: HashMap<String, usize>,
    by_prefix: HashMap<String, Vec<Pattern>>,
    prefix_lengths: Vec<usize>,
}

impl Catalog {
    fn load() -> Self {
        let entries: Vec<Entry> =
            serde_json::from_str(include_str!("../translations/runtime.json"))
                .expect("valid bundled message catalog");
        let mut exact = HashMap::new();
        let mut by_prefix: HashMap<String, Vec<Pattern>> = HashMap::new();
        for (entry, row) in entries.iter().enumerate() {
            let mut parts = Vec::new();
            let mut remaining = row[0].as_str();
            while let Some((before, after)) = remaining.split_once(&format!("{{{}}}", parts.len()))
            {
                parts.push(before.to_owned());
                remaining = after;
            }
            if parts.is_empty() {
                exact.insert(row[0].clone(), entry);
            } else {
                parts.push(remaining.to_owned());
                by_prefix
                    .entry(parts[0].clone())
                    .or_default()
                    .push(Pattern { entry, parts });
            }
        }
        for patterns in by_prefix.values_mut() {
            patterns.sort_by_key(|pattern| {
                std::cmp::Reverse(pattern.parts.iter().map(String::len).sum::<usize>())
            });
        }
        let mut prefix_lengths: Vec<_> = by_prefix.keys().map(String::len).collect();
        prefix_lengths.sort_unstable_by(|a, b| b.cmp(a));
        prefix_lengths.dedup();
        Self {
            prefix_lengths,
            entries,
            exact,
            by_prefix,
        }
    }

    fn translate(&self, value: &str, language: usize) -> Option<String> {
        if let Some(&index) = self.exact.get(value) {
            return Some(self.entries[index][language].clone());
        }
        // Try the most specific literal prefix first. Only UI-owned messages enter here.
        for &end in &self.prefix_lengths {
            let Some(patterns) = value
                .get(..end)
                .and_then(|prefix| self.by_prefix.get(prefix))
            else {
                continue;
            };
            for pattern in patterns {
                if let Some(args) = pattern.arguments(&value[end..]) {
                    return Some(substitute(&self.entries[pattern.entry][language], &args));
                }
            }
        }
        None
    }
}

impl Pattern {
    fn arguments<'a>(&self, tail: &'a str) -> Option<Vec<&'a str>> {
        let (suffix, middle) = self.parts[1..].split_last()?;
        let mut tail = tail.strip_suffix(suffix)?;
        let mut values = Vec::with_capacity(middle.len() + 1);
        for separator in middle {
            if separator.is_empty() {
                return None;
            }
            let (arg, rest) = tail.split_once(separator)?;
            values.push(arg);
            tail = rest;
        }
        values.push(tail);
        Some(values)
    }
}

fn substitute(mut template: &str, args: &[&str]) -> String {
    let mut output = String::new();
    while let Some((literal, rest)) = template.split_once('{') {
        output.push_str(literal);
        let Some((number, after)) = rest.split_once('}') else {
            break;
        };
        if let Some(value) = number.parse::<usize>().ok().and_then(|n| args.get(n)) {
            output.push_str(value);
        }
        template = after;
    }
    output.push_str(template);
    output
}

static MESSAGES: LazyLock<Catalog> = LazyLock::new(Catalog::load);

/// Translate an app-owned caption passed to a native dialog.
pub fn native(source: &str) -> String {
    localized(source, crate::language::current())
}

fn localized(source: &str, language: crate::language::Language) -> String {
    MESSAGES
        .translate(source, language as usize + 1)
        .unwrap_or_else(|| source.to_owned())
}

/// Render the captions around verbatim metadata in the three supported languages.
/// Slint chooses the current version reactively, even in an already open panel.
pub fn detail(format: impl Fn(&dyn Fn(&str) -> String) -> String) -> crate::LocalizedDetail {
    use crate::language::Language;
    let render = |language| format(&|caption| localized(caption, language)).into();
    crate::LocalizedDetail {
        de: render(Language::German),
        es: render(Language::Spanish),
        en: render(Language::English),
    }
}

/// Connect a top-level Slint window's message bindings to the offline catalog.
pub fn wire<T: ComponentHandle>(view: &T)
where
    for<'a> MessageText<'a>: Global<'a, T>,
{
    view.global::<MessageText>().on_lookup(|source, language| {
        let column = match language.as_str() {
            "de" => 1,
            "es" => 2,
            "en" => 3,
            _ => return source,
        };
        MESSAGES
            .translate(&source, column)
            .map(SharedString::from)
            .unwrap_or(source)
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_catalog_substitutes_arguments_without_translating_their_contents() {
        assert_eq!(
            substitute("{1}: {0}", &["Take {1}.wav", "X"]),
            "X: Take {1}.wav"
        );
        let catalog = &*MESSAGES;
        for column in 1..=3 {
            let message = catalog
                .translate("Library final save failed: Demo {1}.wav", column)
                .unwrap();
            assert!(message.contains("Demo {1}.wav"));
            assert!(catalog.translate("UnlistedArtist456", column).is_none());
        }
    }
}
