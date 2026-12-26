//! Help: short topics on how RustDo works, built into the app from help/<code>.md.
//!
//! Each `## ` heading starts a topic; lines under it are paragraphs, `- ` lines are bullet
//! points, and `[[sharing-guide]]` is a button that opens "How syncing and sharing work".

const EN: &str = include_str!("../help/en.md");
const TRANSLATIONS: [(&str, &str); 3] = [
    ("de", include_str!("../help/de.md")),
    ("es", include_str!("../help/es.md")),
    ("fr", include_str!("../help/fr.md")),
];

#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Text(String),
    Item(String),
    /// The button to the full sharing and sync guide.
    SharingGuide,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Topic {
    pub title: String,
    pub blocks: Vec<Block>,
}

impl Topic {
    /// Whether every word of `query` is in the topic (any case).
    pub fn matches(&self, query: &str) -> bool {
        let text = std::iter::once(self.title.as_str())
            .chain(self.blocks.iter().filter_map(|b| match b {
                Block::Text(t) | Block::Item(t) => Some(t.as_str()),
                Block::SharingGuide => None,
            }))
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        query.split_whitespace().all(|w| text.contains(&w.to_lowercase()))
    }
}

pub fn parse(text: &str) -> Vec<Topic> {
    let mut out: Vec<Topic> = Vec::new();
    for line in text.lines().map(str::trim) {
        if let Some(title) = line.strip_prefix("## ") {
            out.push(Topic { title: title.trim().to_string(), blocks: Vec::new() });
            continue;
        }
        let Some(topic) = out.last_mut() else { continue };
        if line.is_empty() {
            continue;
        }
        topic.blocks.push(if line == "[[sharing-guide]]" {
            Block::SharingGuide
        } else if let Some(item) = line.strip_prefix("- ") {
            Block::Item(item.trim().to_string())
        } else {
            Block::Text(line.to_string())
        });
    }
    out
}

/// The topics in the app's language (English where there's no translation).
pub fn topics() -> Vec<Topic> {
    let code = crate::i18n::code();
    let text = TRANSLATIONS.iter().find(|(c, _)| *c == code).map_or(EN, |(_, t)| *t);
    parse(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_language_has_the_same_topics() {
        let en = parse(EN);
        assert!(en.len() >= 10);
        for (code, text) in std::iter::once(("en", EN)).chain(TRANSLATIONS) {
            let topics = parse(text);
            assert_eq!(topics.len(), en.len(), "{code}: same number of topics as English");
            for (t, e) in topics.iter().zip(&en) {
                assert!(!t.blocks.is_empty(), "{code}: {} has text", t.title);
                let guide = |t: &Topic| t.blocks.contains(&Block::SharingGuide);
                assert_eq!(guide(t), guide(e), "{code}: {} has the sharing guide button where English does", t.title);
            }
        }
    }

    #[test]
    fn search_finds_topics_by_their_words() {
        let topics = parse(EN);
        let found: Vec<&str> = topics.iter().filter(|t| t.matches("take TURNS")).map(|t| t.title.as_str()).collect();
        assert_eq!(found, ["Chores lists"]);
        assert!(topics.iter().all(|t| t.matches("")));
        assert!(!topics.iter().any(|t| t.matches("zzzz")));
    }
}
