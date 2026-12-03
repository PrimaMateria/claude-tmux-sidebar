//! Tags: a word per session from a file of the user's own, shown next to the session's name. The
//! `@cts_tags` tmux option names the file, with one `session_id<TAB>tag` per line; further columns are
//! ignored, and a session's last line counts.

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use super::Record;
use super::live::Claude;
use crate::text::printable;

pub const OPTION: &str = "@cts_tags";

/// The tag of each session in `text`.
pub fn parse(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let id = columns.next().filter(|id| !id.is_empty())?;
            let tag = printable(columns.next()?);
            (!tag.is_empty()).then(|| (id.to_owned(), tag))
        })
        .collect()
}

/// The tags in the file at `path`; none when it cannot be read.
pub fn read(path: &Path) -> HashMap<String, String> {
    fs::read_to_string(path)
        .map(|text| parse(&text))
        .unwrap_or_default()
}

/// `claude` with its tag, when it has one.
pub fn apply<S: std::hash::BuildHasher>(
    claude: Claude,
    tags: &HashMap<String, String, S>,
) -> Claude {
    let tag = tags
        .get(&claude.record.session_id)
        .cloned()
        .unwrap_or_default();
    Claude {
        record: Record {
            tag,
            ..claude.record
        },
        ..claude
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_last_tag_of_each_session() {
        let tags = parse("a\tdoom\tx.wav\nb\tdune2\n\nc\na\tdiablo\n");
        assert_eq!(tags.get("a").map(String::as_str), Some("diablo"));
        assert_eq!(tags.get("b").map(String::as_str), Some("dune2"));
        assert_eq!(tags.len(), 2);
    }
}
