//! Badges: how a session's tag is drawn. The `@cts_tag_styles` tmux option names a file with one
//! `tag<TAB>fg<TAB>bg<TAB>label` per line, the colors as tmux colors (see [`theme::color`]); further
//! columns are ignored. The tag `*` styles every tag without a line of its own, and its label goes
//! before the tag in capitals.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use ratatui::style::{Color, Modifier, Style};

use super::theme;
use crate::text::visible;

pub const OPTION: &str = "@cts_tag_styles";
const FALLBACK: &str = "*";

/// The text and colors a tag is drawn with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Badge {
    pub label: String,
    pub fg: Option<Color>,
    pub bg: Option<Color>,
}

impl Badge {
    /// Bold, in the badge's colors where it names them.
    pub fn style(&self) -> Style {
        let style = Style::new().add_modifier(Modifier::BOLD);
        let style = self.fg.map_or(style, |fg| style.fg(fg));
        self.bg.map_or(style, |bg| style.bg(bg))
    }
}

/// The badge of each tag.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Badges(HashMap<String, Badge>);

impl Badges {
    pub fn parse(text: &str) -> Self {
        Self(text.lines().filter_map(line).collect())
    }

    /// The badges in the file at `path`; none when it cannot be read.
    pub fn read(path: &Path) -> Self {
        fs::read_to_string(path)
            .map(|text| Self::parse(&text))
            .unwrap_or_default()
    }

    /// The badge for `tag`: its own, or else the fallback's with the tag in capitals.
    pub fn of(&self, tag: &str) -> Option<Badge> {
        self.0.get(tag).cloned().or_else(|| {
            let fallback = self.0.get(FALLBACK)?;
            let label = format!("{} {}", fallback.label, tag.to_uppercase());
            Some(Badge {
                label: label.trim().to_owned(),
                ..fallback.clone()
            })
        })
    }
}

fn line(line: &str) -> Option<(String, Badge)> {
    let mut columns = line.split('\t');
    let tag = columns
        .next()
        .filter(|t| !t.is_empty() && !t.starts_with('#'))?;
    let fg = columns.next().and_then(theme::color);
    let bg = columns.next().and_then(theme::color);
    // The label's own spacing is kept: an emoji drawn wider than its cell needs a second space.
    let label = visible(columns.next().unwrap_or_default())
        .trim()
        .to_owned();
    let label = if label.is_empty() && tag != FALLBACK {
        tag.to_owned()
    } else {
        label
    };
    Some((tag.to_owned(), Badge { label, fg, bg }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "# tag\tfg\tbg\tlabel\nfallout\t#ffd700\t#142d6e\t☢ FALLOUT\tVAULT-TEC\ndoom\tred\n*\t#e6e6e6\t#3c3c3c\t🎮\n";

    #[test]
    fn a_tag_gets_its_own_label_and_colors() {
        let badge = Badges::parse(FILE).of("fallout");
        assert_eq!(
            badge,
            Some(Badge {
                label: "☢ FALLOUT".to_owned(),
                fg: Some(Color::Rgb(255, 215, 0)),
                bg: Some(Color::Rgb(20, 45, 110)),
            })
        );
    }

    #[test]
    fn a_label_keeps_its_spacing() {
        let badge = Badges::parse("horde\tred\tblue\t ⚔  HORDE \n").of("horde");
        assert_eq!(badge.map(|b| b.label), Some("⚔  HORDE".to_owned()));
    }

    #[test]
    fn a_line_without_a_label_shows_the_tag() {
        let badge = Badges::parse(FILE).of("doom");
        assert_eq!(badge.as_ref().map(|b| b.label.as_str()), Some("doom"));
        assert_eq!(badge.and_then(|b| b.bg), None);
    }

    #[test]
    fn other_tags_get_the_fallback_or_nothing() {
        let badge = Badges::parse(FILE).of("quake");
        assert_eq!(badge.as_ref().map(|b| b.label.as_str()), Some("🎮 QUAKE"));
        assert_eq!(badge.and_then(|b| b.fg), Some(Color::Rgb(230, 230, 230)));
        assert_eq!(Badges::parse("doom\tred\n").of("quake"), None);
    }
}
