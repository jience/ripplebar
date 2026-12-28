//! The GNOME preferences process and the GTK drawing thread use the same catalogue.
use std::{cell::Cell, collections::HashMap, sync::OnceLock};

const TABLE: &str = include_str!("../extension/strings.tsv");
thread_local! {static COLUMN: Cell<usize> = const {Cell::new(0)};}
pub fn select(language: &str) {
    let index = TABLE
        .lines()
        .next()
        .unwrap()
        .split('\t')
        .position(|s| s == language)
        .unwrap_or(0);
    COLUMN.set(index);
}
pub fn tr(key: &'static str) -> &'static str {
    static MAP: OnceLock<HashMap<&str, Vec<&str>>> = OnceLock::new();
    let index = COLUMN.get();
    if index == 0 {
        return key;
    }
    let map = MAP.get_or_init(|| {
        TABLE
            .lines()
            .skip(1)
            .map(|row| {
                let words: Vec<_> = row.split('\t').collect();
                (words[0], words)
            })
            .collect()
    });
    map.get(key)
        .and_then(|row| row.get(index))
        .copied()
        .unwrap_or(key)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_locales_and_fallback() {
        let mut seen = std::collections::HashSet::new();
        for row in TABLE.lines() {
            let fields: Vec<_> = row.split('\t').collect();
            assert!(
                seen.insert(fields[0]) && fields.len() == 5 && fields.iter().all(|s| !s.is_empty()),
                "{row}"
            );
        }
        for lang in ["en", "ja", "ko", "zh-TW"] {
            select(lang);
            assert_ne!(tr("设置"), "设置");
        }
        select("unknown");
        assert_eq!(tr("文件暂存"), "文件暂存");
    }
}
