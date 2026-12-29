//! Working-state items from one session's trail (data-model.md "Working-state item").
//!
//! Constraints and options come from feature 003's corroborated decision detector and from a
//! keyword pass for the sentences it does not take (002 FR-003).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;

/// Longest stored sentence, in characters, marker included.
const MAX_SENTENCE: usize = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Constraint,
    /// A decision; older snapshots also stored it as `option` or `rejected`.
    #[serde(alias = "option", alias = "rejected")]
    Chosen,
    Reverted,
    File,
    Next,
}

impl Kind {
    /// The stored name, as serialized.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Constraint => "constraint",
            Self::Chosen => "chosen",
            Self::Reverted => "reverted",
            Self::File => "file",
            Self::Next => "next",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Source {
    Prompt,
    Reply,
    Edit,
    /// A side agent's note, delivered as a prompt (constitution VI exception).
    Notice,
    /// Text the user pasted into a prompt, which they passed on rather than wrote
    /// (constitution VI, 1.11.0).
    Pasted,
    /// The user's answer to an `AskUserQuestion` call (constitution VI exception).
    Answer,
    /// A promoted constraint of the folder's `DECISIONS.md` (002 FR-003).
    Ledger,
}

/// The first non-empty line of a prompt, which is where Claude Code marks text the user did not
/// type and where the next task is read.
fn head(text: &str) -> Option<&str> {
    text.lines().map(str::trim).find(|l| !l.is_empty())
}

/// Who wrote the text of a prompt Claude Code delivered (constitution VI).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Author {
    /// The user, in their own words: captured as it stands, and it may be the next task.
    User,
    /// Another Claude session or a side agent: everything it states is proposed, it is left out
    /// of the snapshot, and it is never the next task.
    Agent,
}

/// What one prompt payload offers: the text to read, who wrote it, and the text the user
/// pasted into it, which they passed on rather than wrote (003 FR-004, 2026-12-29).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// The user's own words, or an agent's text whole; empty when a prompt is nothing but a
    /// paste.
    pub text: String,
    pub author: Author,
    /// The pasted text of every paste the prompt holds, in order; empty when it holds none.
    pub pasted: String,
}

impl Prompt {
    /// The user's words as they arrived, with the text they pasted taken apart from them.
    fn user(text: &str) -> Self {
        let (own, pasted) = split_pastes(text);
        Self {
            text: own,
            author: Author::User,
            pasted,
        }
    }

    /// The user's words and their pasted text as a recorded entry already holds them apart.
    fn split(text: impl Into<String>, pasted: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            author: Author::User,
            pasted: pasted.into(),
        }
    }

    fn agent(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            author: Author::Agent,
            pasted: String::new(),
        }
    }

    /// Whether the prompt is an agent's, so nothing it states is in force.
    #[must_use]
    pub const fn by_agent(&self) -> bool {
        matches!(self.author, Author::Agent)
    }
}

/// What may be read from a prompt, by the kind its first non-empty line gives it (constitution
/// VI, 1.9.0; 003 FR-001). `None` means nothing at all may be captured from it.
///
/// The one place both the ledger and the working state decide this, so NOW.md, the snapshot and
/// DECISIONS.md read every prompt alike. The trail stores each prompt whole, as before.
#[must_use]
pub fn read_prompt(text: &str) -> Option<Prompt> {
    // A system reminder opens the prompt; the prompt's kind is what stands below it.
    let body = without_reminders(text);
    let head = head(body)?;
    if head == "Here is a note offered by a side agent:" {
        return Some(Prompt::agent(body));
    }
    if !head.starts_with('<') {
        return Some(Prompt::user(body));
    }
    match tag_name(head) {
        // A notification or a subagent's report can carry a subagent's or a command's output
        // (constitution VI).
        Some("task-notification" | "agent-message") => None,
        // A coordinator session's relay: of the cited messages, the note and the server's lines
        // around them, only the note was written by that session.
        Some("relay") => element_body(body, "note").map(Prompt::agent),
        // Another session's message: the element's body is the message.
        Some("cross-session-message") => {
            element_body(body, "cross-session-message").map(Prompt::agent)
        }
        // A mention: the bodies of the messages the user themselves sent are their own words.
        Some("wake") => mention_words(body),
        // Anything else, a pasted `<project>` document included, is the prompt as the user sent
        // it, with the text they pasted into it taken apart from their own words.
        _ => Some(Prompt::user(body)),
    }
}

/// The user's own words in a mention and the text they pasted into them, or `None` when it
/// carries neither (003 FR-004, 2026-12-29). Each message is split on its own, so one
/// message's paste never reaches into another's.
fn mention_words(body: &str) -> Option<Prompt> {
    let (mut words, mut pasted) = (Vec::new(), String::new());
    for message in principal_messages(body) {
        let (own, paste) = split_message(message.body.trim());
        words.push(own);
        pasted.push_str(&paste);
    }
    let mut own = words.join("\n");
    if own.trim().is_empty() {
        own.clear();
    }
    (!own.is_empty() || !pasted.trim().is_empty()).then(|| Prompt::split(own, pasted))
}

const REMINDER: &str = "system-reminder";

/// The element Claude Code wraps text the user pasted into a prompt in.
const PASTED: &str = "pasted_content";

/// Splits text into the user's own words and the text they pasted (003 FR-004, 2026-12-29).
///
/// A paste opens with a `<pasted_content …>` tag that starts a line, spaces or tabs before it
/// allowed, or stands where the paste before it closed; it ends at the first closing tag
/// carrying the same `id`, and an opening tag with no `id` ends at the first
/// `</pasted_content>` with none. Both tags stand on one line: one whose `>` does not come
/// before the line end is text, not a tag. A closing tag with another `id`, and another opening
/// tag, are part of the pasted text. A paste that never closes runs to the end of the prompt.
/// A tag after other text on its line is text the user typed, and no tag is part of either
/// text. The user's own words are empty when the prompt is nothing but pastes.
///
/// Every secret the unsplit text holds is masked in both parts, a secret that crosses the edge
/// of a paste included: the text is redacted whole and each part is taken from the redacted
/// text, so neither part can hold in the clear what the other hides (constitution VI).
///
/// One pass forward: each byte of the scan is looked at a bounded number of times, so a prompt
/// of thousands of tags that never close, never match or never end costs no more than its
/// length. The redaction and the parts cost what they cost: a prompt holding thousands of
/// masked secrets in thousands of pastes pays for each mask, as any stored text does.
fn split_pastes(text: &str) -> (String, String) {
    let scan = scan_pastes(text);
    if !scan.found {
        // Nothing was pasted: the prompt stands as it arrived.
        return (text.to_string(), String::new());
    }
    let (redacted, map) = crate::redact::redact_mapped(text);
    let at = |pos: usize, up: bool| map.to_redacted(pos, up);
    (
        parts(&redacted.text, &scan.own, &at, false),
        parts(&redacted.text, &scan.pasted, &at, true),
    )
}

/// What one scan of a text found: the ranges of the user's own words, the ranges of the text
/// they pasted, and whether a paste opened at all (an empty paste leaves no pasted text but is
/// still a paste, which a cut text may not be split on).
#[derive(Default)]
struct Pastes {
    own: Vec<(usize, usize)>,
    pasted: Vec<(usize, usize)>,
    found: bool,
}

fn scan_pastes(text: &str) -> Pastes {
    let open_tag = format!("<{PASTED}");
    let mut out = Pastes::default();
    // `kept` is where the user's words carry on; `line_start` holds the line `at` stands on and
    // `last_other` the last byte before it that is neither a space nor a tab, both tracked
    // forward, so no part of the text is walked twice. `after_close` is where the paste before
    // this one ended.
    let (mut kept, mut at, mut line_start, mut scanned) = (0, 0, 0, 0);
    let (mut last_other, mut after_close) = (None, None);
    while let Some(rel) = text[at..].find(&open_tag) {
        let start = at + rel;
        at = start + open_tag.len();
        let walked = &text[scanned..start];
        if let Some(n) = walked.rfind('\n') {
            line_start = scanned + n + 1;
        }
        if let Some(n) = walked.rfind(|c: char| c != ' ' && c != '\t') {
            last_other = Some(scanned + n);
        }
        scanned = start;
        let only_space = |from: usize| last_other.is_none_or(|i| i < from);
        // A paste opens at the start of its line, or where the paste before it closed: the two
        // tags may stand on one line (003 Clarifications, Session 2026-12-29).
        let opens = only_space(line_start) || after_close.is_some_and(only_space);
        if !is_tag_start(text, start, PASTED) || !opens {
            continue;
        }
        // An opening tag stands on one line, as a closing tag does: one whose `>` never comes
        // before the line end is text, and the rest of that line holds no `>`, so the scan
        // carries on at the next line and stays linear (2026-12-29).
        let body_start = match tag_end_on_line(text, start) {
            Ok(end) => end,
            Err(line) => {
                at = line;
                continue;
            }
        };
        let id = attribute(&text[start..body_start], "id");
        out.own.push((kept, start));
        let (body_end, next) = paste_end(text, body_start, id);
        out.pasted.push((body_start, body_end));
        kept = next;
        at = next;
        after_close = Some(next);
        out.found = true;
    }
    out.own.push((kept, text.len()));
    out
}

/// Where the paste whose body starts at `from` ends: the body's end and where the user's words
/// carry on. The closing tag must carry the same `id` as the opening one; one with another `id`
/// is pasted text. With no such tag the paste runs to the end of the prompt.
fn paste_end(text: &str, from: usize, id: Option<&str>) -> (usize, usize) {
    let close = format!("</{PASTED}");
    let mut at = from;
    while let Some(rel) = text[at..].find(&close) {
        let start = at + rel;
        at = start + close.len();
        let next = text[at..].chars().next();
        if !matches!(next, Some(c) if c == '>' || c.is_whitespace()) {
            continue;
        }
        match tag_end_on_line(text, start) {
            Ok(end) => {
                at = end;
                if attribute(&text[start..end], "id") == id {
                    return (start, end);
                }
            }
            // A closing tag whose `>` never comes on its line is pasted text, an unfinished
            // quote in it included; the rest of that line holds no `>`, so the search carries
            // on at the next line and the scan stays linear (2026-12-29).
            Err(line) => at = line,
        }
    }
    (text.len(), text.len())
}

/// Where the tag at `start` ends, one past its `>`, in `Ok`; in `Err` the end of its line, when
/// no `>` comes before that. One scan to whichever comes first.
fn tag_end_on_line(text: &str, start: usize) -> Result<usize, usize> {
    match text[start..].find(['>', '\n']) {
        Some(i) if text.as_bytes()[start + i] == b'>' => Ok(start + i + 1),
        Some(i) => Err(start + i),
        None => Err(text.len()),
    }
}

/// `text` with the complete `<system-reminder …>` blocks that open it removed, with any
/// whitespace between them.
///
/// Recorded 2026-12-28 from the prompts of one week: a reminder stands only at the start of a
/// prompt, closed by `</system-reminder>` and followed by the user's text. A block ends at the
/// first `</system-reminder` followed by whitespace or `>`, up to that tag's `>`, so a closing
/// tag carrying attributes ends it too. A leading block that never closes leaves nothing to
/// read. A reminder tag below the user's own first line is text the user typed and stays.
fn without_reminders(text: &str) -> &str {
    let mut rest = text;
    loop {
        let trimmed = rest.trim_start();
        if tag_name(trimmed) != Some(REMINDER) {
            return rest;
        }
        let Some(end) = reminder_block_end(trimmed) else {
            return ""; // an unclosed reminder: nothing of this prompt may be read
        };
        rest = &trimmed[end..];
    }
}

/// Where the reminder block opening `text` ends, one past the `>` of its closing tag: the first
/// `</system-reminder` followed by whitespace or `>`. One pass forward, so a prompt of tags that
/// never close costs no more than its length.
fn reminder_block_end(text: &str) -> Option<usize> {
    let close = format!("</{REMINDER}");
    let mut at = 0;
    while let Some(rel) = text[at..].find(&close) {
        at += rel + close.len();
        let next = text[at..].chars().next();
        if matches!(next, Some(c) if c == '>' || c.is_whitespace()) {
            return text[at..].find('>').map(|i| at + i + 1);
        }
    }
    None
}

/// Whether `<name` at `at` is a whole opening tag's name, not the start of a longer one.
fn is_tag_start(text: &str, at: usize, name: &str) -> bool {
    let after = text[at + name.len() + 1..].chars().next();
    matches!(after, Some(c) if c == '>' || c == '/' || c.is_whitespace())
}

/// Where the tag opening at `at` ends, one past its `>`; a `>` inside a quoted attribute value
/// does not end it. A tag may span lines and has no length limit. `None` when its `>` never
/// comes; the caller then stops scanning, so one pass covers the text.
fn tag_end(text: &str, at: usize) -> Option<usize> {
    let mut quote = None;
    for (i, c) in text[at..].char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (None, '"' | '\'') => quote = Some(c),
            (None, '>') => return Some(at + i + 1),
            // Any other character, inside a quoted value or outside one, is part of the tag.
            _ => {}
        }
    }
    None
}

/// The element name an opening tag at the start of `text` names, such as `relay` for
/// `<relay from="…">` or `pasted_content` for `<pasted_content id="ab12">`; `None` when `text`
/// does not start with one.
fn tag_name(text: &str) -> Option<&str> {
    let rest = text.strip_prefix('<')?;
    let name = rest.split(['>', ' ', '\t', '\r', '\n', '/']).next()?;
    (!name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))
    .then_some(name)
}

/// The text from the first `<name …>` to the last `</name>`, or to the end when the prompt was
/// cut before the closing tag. `None` when the element is not there at all.
fn element_body<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let open = text.match_indices(&format!("<{name}")).find_map(|(i, _)| {
        let after = &text[i + name.len() + 1..];
        let next = after.chars().next()?;
        (next == '>' || next.is_whitespace() || next == '/').then_some(i)
    })?;
    let start = open + text[open..].find('>')? + 1;
    let end = text
        .rfind(&format!("</{name}>"))
        .filter(|e| *e >= start)
        .unwrap_or(text.len());
    Some(&text[start..end])
}

/// One `<message>` element of a mention: its opening tag and its body.
struct Message<'a> {
    tag: &'a str,
    body: &'a str,
}

/// The `<message>` elements of a mention, in order. The name must match exactly, so
/// `<messages>` and `<message-x>` are other elements; a self-closing `<message … />` has an
/// empty body; a `>` inside a quoted attribute value does not end the opening tag.
fn messages(text: &str) -> Vec<Message<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(rel) = text[at..].find("<message") {
        let start = at + rel;
        at = start + "<message".len();
        if !is_tag_start(text, start, "message") {
            continue;
        }
        // A tag whose `>` never comes ends the scan: nothing after it is an element, and one
        // pass over the text is all it costs.
        let Some(open_end) = tag_end(text, start) else {
            break;
        };
        let tag = &text[start..open_end];
        if tag.trim_end().ends_with("/>") {
            out.push(Message { tag, body: "" });
            at = open_end;
            continue;
        }
        let rest = &text[open_end..];
        let end = rest.find("</message>").unwrap_or(rest.len());
        out.push(Message {
            tag,
            body: &rest[..end],
        });
        at = open_end + end;
    }
    out
}

/// The `<message>` elements the user themselves sent (`trigger="true"`, `from="human"`,
/// `trust="principal"`), oldest first. Everything else in a mention was written by someone
/// other than the user.
fn principal_messages(text: &str) -> Vec<Message<'_>> {
    messages(text)
        .into_iter()
        .filter(|m| {
            attribute(m.tag, "trigger").is_some_and(|v| v == "true")
                && attribute(m.tag, "from").is_some_and(|v| v == "human")
                && attribute(m.tag, "trust").is_some_and(|v| v == "principal")
        })
        .collect()
}

/// One message of a mention, split into the user's own words and the text they pasted.
///
/// The paste is found on the decoded body before any redaction, so a mask can never swallow a
/// tag, and both parts are then taken from the body redacted and decoded as it is stored:
/// redacted while its entities are escaped and again once they are decoded, because each form
/// hides what the other shows (constitution VI; 003 FR-004, 2026-12-29).
fn split_message(body: &str) -> (String, String) {
    let plain = decode_marked(body);
    let (redacted, map) = crate::redact::redact_mapped(body);
    let stored = decode_marked(&redacted.text);
    let scan = scan_pastes(&plain.text);
    if !scan.found {
        return (stored.text, String::new());
    }
    // A position of the decoded body, through the escaped body and its redaction, to the
    // decoded redacted body that is stored.
    let at = |pos: usize, up: bool| stored.to_output(map.to_redacted(plain.to_input(pos), up));
    let own = parts(&stored.text, &scan.own, &at, false);
    let pasted = parts(&stored.text, &scan.pasted, &at, true);
    (own, pasted)
}

/// The parts of `text` the `ranges` name, each range carried over by `at`; `join` adds a line
/// break after each, as pasted bodies need. Whitespace alone is nothing.
fn parts(
    text: &str,
    ranges: &[(usize, usize)],
    at: &dyn Fn(usize, bool) -> usize,
    join: bool,
) -> String {
    let mut out = String::new();
    for (from, to) in ranges {
        out.push_str(&text[at(*from, false)..at(*to, true)]);
        if join {
            out.push('\n');
        }
    }
    if out.trim().is_empty() {
        out.clear();
    }
    out
}

/// Decoded text, with where each entity stood, so a position of one text can be found in the
/// other. Entities are sparse, so only their edges are kept.
struct Decoded {
    text: String,
    /// `(decoded, input)` at the start of each run that follows a decoded entity, oldest first.
    marks: Vec<(usize, usize)>,
}

impl Decoded {
    /// The position in the text this one was decoded from.
    fn to_input(&self, out: usize) -> usize {
        let i = self.marks.partition_point(|(o, _)| *o <= out);
        let (o, input) = self.marks[i - 1];
        input + (out - o)
    }

    /// The position in the decoded text for `input` in the text it came from. A position inside
    /// an entity maps to the character that entity became.
    fn to_output(&self, input: usize) -> usize {
        let i = self.marks.partition_point(|(_, n)| *n <= input);
        let (out, n) = self.marks[i - 1];
        out + (input - n)
    }
}

/// `text` with its [`ENTITIES`] decoded, and the marks that carry a position from one of the
/// two texts to the other.
fn decode_marked(text: &str) -> Decoded {
    let mut out = String::with_capacity(text.len());
    let mut marks = vec![(0, 0)];
    let mut rest = text;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let (taken, c) = ENTITIES
            .into_iter()
            .find(|(entity, _)| tail.starts_with(entity))
            .unwrap_or(("&", '&'));
        out.push(c);
        rest = &tail[taken.len()..];
        marks.push((out.len(), text.len() - rest.len()));
    }
    out.push_str(rest);
    Decoded { text: out, marks }
}

/// Pasted text with the ledger entries in it left out (003 FR-001, 2026-12-29).
///
/// A paste of a `DECISIONS.md` states nothing new: an entry is its heading
/// `## D-<number> · <status>` and the field lines the ledger writes below it, up to the first
/// line that is neither a field line nor blank. The text around the entries is read as any
/// pasted text is. The ids stand only in the headings, so without this the field lines would
/// read as sentences of their own.
#[must_use]
pub fn without_ledger_entries(text: &str) -> String {
    const FIELDS: [&str; 7] = [
        "- kind:",
        "- at:",
        "- by:",
        "- decision:",
        "- why:",
        "- scope:",
        "- supersedes:",
    ];
    let mut out = String::with_capacity(text.len());
    let mut in_entry = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if is_ledger_heading(trimmed) {
            in_entry = true;
            continue;
        }
        if in_entry {
            if trimmed.is_empty() || FIELDS.iter().any(|f| trimmed.starts_with(f)) {
                continue;
            }
            in_entry = false;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// Whether the line is a ledger entry's heading, `## D-<number> · <status>`.
fn is_ledger_heading(line: &str) -> bool {
    let Some(rest) = line.strip_prefix("## D-") else {
        return false;
    };
    let Some((id, status)) = rest.split_once(" · ") else {
        return false;
    };
    !id.is_empty()
        && id.chars().all(|c| c.is_ascii_digit())
        && matches!(status.trim(), "proposed" | "ratified" | "superseded")
}

/// The tags a message Claude Code delivered opens with; a prompt cut above 16 KiB that starts
/// with one of them cannot be split by author, so nothing is read from it (003 FR-004).
const DELIVERED: [&str; 6] = [
    "agent-message",
    "task-notification",
    "relay",
    "cross-session-message",
    "wake",
    REMINDER,
];

/// Whether a prompt's first non-empty line opens with a tag a delivered message uses.
#[must_use]
pub fn starts_with_delivered_tag(text: &str) -> bool {
    head(text)
        .and_then(tag_name)
        .is_some_and(|name| DELIVERED.contains(&name))
}

/// Whether the text holds a tag of a paste: an opening tag that opens one, wherever it stands,
/// or a closing tag at the start of a line.
///
/// A cut text holding one cannot be split, because the cut can have taken a tag away and left
/// pasted text standing as the user's words; nothing is read from such an entry of a build
/// before 2026-12-29 (003 FR-004, 2026-12-29). This build writes a `pasted` field for every
/// prompt that meets this, so an entry without one is always an earlier build's.
#[must_use]
pub fn holds_a_paste_tag(text: &str) -> bool {
    scan_pastes(text).found || closing_tag_opens_a_line(text)
}

/// Whether a `</pasted_content …>` tag stands at the start of a line, spaces and tabs allowed.
fn closing_tag_opens_a_line(text: &str) -> bool {
    let close = format!("</{PASTED}");
    text.lines().any(|l| {
        l.trim_start()
            .strip_prefix(close.as_str())
            .is_some_and(|rest| {
                rest.is_empty() || rest.starts_with(['>', ' ', '\t']) || rest.starts_with('\r')
            })
    })
}

/// A recorded prompt entry's `read` object: who wrote its text, the text itself and the text
/// the user pasted, each as the entry stores it.
#[derive(Debug, Clone, Copy, Default)]
pub struct Read<'a> {
    pub by: &'a str,
    pub text: Option<&'a str>,
    /// Whether the object's own `text` was cut.
    pub truncated: bool,
    /// `None` in an entry from a build before 2026-12-29, which held no such field.
    pub pasted: Option<&'a str>,
}

/// What may be read from a recorded prompt entry (003 FR-004).
///
/// `read` is the entry's `read` object when it has one: the author was decided on the whole
/// prompt as it arrived, before redaction and the cut, so it is taken as it stands. An entry
/// without the `pasted` field comes from a build before 2026-12-29; its text is split here, as
/// the stored prompt of an entry without a `read` object is. Nothing is read from such a text
/// when it was cut and opens with a delivered message's tag or holds a tag of a paste: the cut
/// can have removed a tag.
#[must_use]
pub fn recorded_prompt(read: Option<Read<'_>>, text: &str, truncated: bool) -> Option<Prompt> {
    let splittable = |text: &str, truncated: bool| {
        !truncated || !(starts_with_delivered_tag(text) || holds_a_paste_tag(text))
    };
    match read {
        Some(r) if r.by == "none" => None,
        Some(r) if r.by == "side agent" => Some(Prompt::agent(r.text.unwrap_or_default())),
        Some(r) => r.pasted.map_or_else(
            || {
                let own = r.text.unwrap_or_default();
                splittable(own, r.truncated).then(|| Prompt::user(own))
            },
            |pasted| Some(Prompt::split(r.text.unwrap_or_default(), pasted)),
        ),
        None => splittable(text, truncated)
            .then(|| read_prompt(text))
            .flatten(),
    }
}

/// What may be read from a typed `AskUserQuestion` answer.
///
/// The user's own words and the text they pasted, split as a prompt's are (003 FR-004,
/// 2026-12-29). Whether Claude Code wraps a paste there was not measured; the rules are the
/// ones measured in prompts. Nothing is read from an answer that was cut and holds a tag of a
/// paste, as of such a prompt.
#[must_use]
pub fn recorded_answer(text: &str, truncated: bool) -> Option<Prompt> {
    (!(truncated && holds_a_paste_tag(text))).then(|| Prompt::user(text))
}

/// The value of `name` in an opening tag's attributes, in single or double quotes.
fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.match_indices(name).find(|(i, _)| {
        let before = tag[..*i].chars().next_back();
        let after = tag[i + name.len()..].chars().next();
        before.is_none_or(char::is_whitespace) && after == Some('=')
    })?;
    let rest = &tag[at.0 + name.len() + 1..];
    let quote = rest.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let rest = &rest[quote.len_utf8()..];
    rest.find(quote).map(|end| &rest[..end])
}

/// The five XML entities Claude Code escapes in a message body; `&` last, so a decoded `&` is
/// never read as the start of another entity.
const ENTITIES: [(&str, char); 5] = [
    ("&lt;", '<'),
    ("&gt;", '>'),
    ("&#34;", '"'),
    ("&#39;", '\''),
    ("&amp;", '&'),
];

/// `items` with the ledger's `promoted` constraints after its own constraints; one whose text a
/// constraint already holds, with or without a leading marker, is not repeated (002 FR-003).
///
/// A next task taken from pasted text is weighed against the promoted constraints too: the
/// sentence it comes from may have been promoted, and the block would otherwise show it twice
/// (002 FR-006, 2026-12-29).
#[must_use]
pub fn with_promoted(mut items: Vec<Item>, promoted: Vec<Item>) -> Vec<Item> {
    let own = |i: &Item| i.kind == Kind::Constraint;
    let mut held: HashSet<String> = items
        .iter()
        .filter(|i| own(i))
        .map(|i| crate::ledger::unmarked(&i.text).to_string())
        .collect();
    let new: Vec<Item> = promoted
        .into_iter()
        .filter(|p| held.insert(p.text.clone()))
        .collect();
    // Both texts lose their list or quote marker first: a pasted rule may carry one where the
    // promoted entry does not (002 FR-006, 2026-12-29). `same_task` is unchanged, so every
    // other caller weighs the texts as before.
    items.retain(|i| {
        i.kind != Kind::Next
            || i.source != Source::Pasted
            || !new.iter().any(|p| {
                same_task(
                    crate::ledger::unmarked(&p.text),
                    crate::ledger::unmarked(&i.text),
                )
            })
    });
    let at = items.iter().rposition(own).map_or(0, |i| i + 1);
    items.splice(at..at, new);
    items
}

/// One working-state item: its text, where it came from and when.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    pub kind: Kind,
    pub text: String,
    pub source: Source,
    pub ts: String,
    /// For an option, the reason its sentence states ("because" or "since"), when it states one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// An option the user picked in a question; older snapshots have no mark.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub picked: bool,
}

impl Item {
    fn new(kind: Kind, text: String, source: Source, ts: &str) -> Self {
        Self {
            kind,
            text,
            source,
            ts: ts.to_string(),
            reason: None,
            picked: false,
        }
    }

    /// A constraint the assistant stated, or a constraint or an option from a side agent's note
    /// or from pasted text: proposed in the ledger and not shown after compaction (003 FR-003).
    #[must_use]
    pub fn hidden(&self) -> bool {
        match self.source {
            Source::Notice | Source::Pasted => self.is_decision(),
            Source::Reply => self.kind == Kind::Constraint,
            _ => false,
        }
    }

    /// An option or a constraint, the items the compactor is asked to keep.
    #[must_use]
    pub const fn is_decision(&self) -> bool {
        matches!(self.kind, Kind::Constraint | Kind::Chosen)
    }
}

/// The trail entries of `session` in `dir`, oldest first; invalid lines are skipped.
#[must_use]
pub fn session_entries(dir: &Path, session: &str) -> Vec<Value> {
    crate::show::session(dir, session)
        .map(|s| s.read().0.into_iter().map(|(_, v)| v).collect())
        .unwrap_or_default()
}

/// The folder's most recent session other than `exclude`.
///
/// Among sessions whose first entry's `cwd_key` equals `cwd_key`, the one whose newest trail file
/// was modified last. Reads only the first line of each candidate's oldest file (research.md R7).
/// The key, not the stored `cwd`, so two folders stored redacted alike never share state.
#[must_use]
pub fn previous_session(dir: &Path, cwd_key: &str, exclude: &str) -> Option<String> {
    let mut ids: Vec<String> = std::fs::read_dir(dir)
        .ok()?
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|n| {
            Path::new(n)
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("jsonl"))
        })
        .filter_map(|n| n.split('.').next().map(str::to_string))
        .filter(|id| id != exclude && crate::session::is_valid(id))
        .collect();
    ids.sort();
    ids.dedup();
    ids.into_iter()
        .filter_map(|id| {
            let files = crate::show::session(dir, &id)?.files;
            let first = first_line(files.first()?)?;
            let v: Value = serde_json::from_str(&first).ok()?;
            if v["cwd_key"].as_str()? != cwd_key {
                return None;
            }
            let modified = std::fs::metadata(files.last()?).ok()?.modified().ok()?;
            Some((modified, id))
        })
        .max()
        .map(|(_, id)| id)
}

fn first_line(path: &Path) -> Option<String> {
    use std::io::BufRead;
    let mut line = String::new();
    std::io::BufReader::new(std::fs::File::open(path).ok()?)
        .read_line(&mut line)
        .ok()?;
    Some(line)
}

/// Builds the working state from one session's entries (oldest first), in brief order:
/// constraints, options, reverted edits, in-flight files, next task; newest first within each.
#[must_use]
pub fn from_entries(entries: &[Value]) -> Vec<Item> {
    // One group per prompt or reply, so a message's sentences keep their order when the groups
    // are put newest first.
    let mut sentences: Vec<Vec<Item>> = Vec::new();
    // In-flight files by edited-file index, newest last.
    let mut files: Vec<(usize, Item)> = Vec::new();
    let mut reverted: Vec<Item> = Vec::new();
    let mut edited: Vec<EditedFile> = Vec::new();
    let trivial = trivial_lines();
    // The latest prompt or answer the next task may come from, with its source.
    let mut latest_prompt: Option<(String, String, Source)> = None;
    let mut latest_reply: Option<(String, String)> = None;

    for e in entries {
        let ts = e["ts"].as_str().unwrap_or_default();
        match e["event"].as_str().unwrap_or_default() {
            "prompt" => {
                let stored = &e["prompt"];
                let read = e.get("read").filter(|r| r.is_object()).map(|r| Read {
                    by: r["by"].as_str().unwrap_or("none"),
                    text: r["text"].as_str(),
                    truncated: r["truncated"].as_bool().unwrap_or(false),
                    pasted: r["pasted"]["text"].as_str(),
                });
                let Some(prompt) = recorded_prompt(
                    read,
                    stored["text"].as_str().unwrap_or_default(),
                    stored["truncated"].as_bool().unwrap_or(false),
                ) else {
                    continue;
                };
                let notice = prompt.by_agent();
                let source = if notice {
                    Source::Notice
                } else {
                    Source::Prompt
                };
                sentences.push(keyword_items(&prompt.text, source, ts));
                // What the user pasted is text they passed on: its rules and options are
                // proposed and left out of the snapshot (002 FR-003, 2026-12-29).
                let pasted = without_ledger_entries(&prompt.pasted);
                if !pasted.trim().is_empty() {
                    sentences.push(keyword_items(&pasted, Source::Pasted, ts));
                }
                // A slash command such as /hardcopy:now runs a command; it is not a task. Its
                // first word has one `/`, unlike a path such as /etc/hosts.
                let first = prompt.text.split_whitespace().next().unwrap_or_default();
                let slash_command = first.starts_with('/') && first.matches('/').count() == 1;
                if notice {
                    // An agent's text is never the next task.
                } else if !prompt.text.trim().is_empty() {
                    if !slash_command {
                        latest_prompt = Some((prompt.text, ts.to_string(), Source::Prompt));
                    }
                } else if let Some(line) = pasted_task_line(&prompt.pasted) {
                    // A prompt of nothing but pasted text takes its task from that text; a
                    // pasted line opening with `/` is text, not a command (002 FR-006,
                    // 2026-12-29). A prompt with neither leaves the task as it was.
                    latest_prompt = Some((line.to_string(), ts.to_string(), Source::Pasted));
                }
            }
            "answer" => answers(e, ts, &mut sentences, &mut latest_prompt),
            // A turn that ended without a final message leaves the latest one as it was.
            "stop" => {
                if let Some(text) = e["message"]["text"].as_str() {
                    sentences.push(keyword_items(text, Source::Reply, ts));
                    latest_reply = Some((text.to_string(), ts.to_string()));
                }
            }
            "tool" => tool_entry(e, ts, &trivial, &mut edited, &mut reverted, &mut files),
            _ => {}
        }
    }

    // Newest message first, each message's sentences in their order; an identical sentence keeps
    // only its newest copy, a rule and an option apart. Hidden items are set apart first,
    // so one never takes the place of the user's own sentence.
    let (hidden, shown): (Vec<Item>, Vec<Item>) = sentences
        .into_iter()
        .rev()
        .flatten()
        .partition(Item::hidden);
    let mut seen = HashSet::new();
    let sentences: Vec<Item> = shown
        .into_iter()
        .filter(|i| seen.insert((i.kind == Kind::Constraint, i.text.clone())))
        .collect();
    let mut out: Vec<Item> = Vec::new();
    for kind in [Kind::Constraint, Kind::Chosen] {
        out.extend(sentences.iter().filter(|i| i.kind == kind).cloned());
    }
    out.extend(reverted.into_iter().rev());
    out.extend(files.into_iter().rev().map(|(_, item)| item));
    if let Some((next, whole)) = next_task(latest_reply.as_ref(), latest_prompt.as_ref()) {
        // A hidden item is not repeated as the next task either. A task from pasted text is
        // weighed against the shown items alone: the sentence it comes from is itself a hidden
        // proposed rule, and weighing it against that would leave no task at all, while a rule
        // of the user's own in force still takes its place (002 FR-006, 2026-12-29).
        let shown_only = next.source == Source::Pasted;
        let repeated = sentences.iter().any(|i| same_task(&i.text, &whole))
            || (!shown_only && hidden.iter().any(|i| same_task(&i.text, &whole)));
        if !repeated {
            out.push(next);
        }
    }
    out
}

/// Applies one `tool` entry: its removals mark earlier Edit/Write changes undone, and it becomes
/// the file's newest change and in-flight file. A shell edit is never itself reported as undone
/// (007 FR-015).
fn tool_entry(
    e: &Value,
    ts: &str,
    trivial: &HashSet<String>,
    edited: &mut Vec<EditedFile>,
    reverted: &mut Vec<Item>,
    files: &mut Vec<(usize, Item)>,
) {
    let path = e["edit"]["path"].as_str().unwrap_or_default().to_string();
    let g = EditedFile::find(edited, &path, e["edit"]["path_key"].as_str());
    let shell = matches!(e["edit"]["tool"].as_str(), Some("Bash" | "PowerShell"));
    let (removed, added) = (fingerprints(e, "removed"), fingerprints(e, "added"));
    // Copies counted: a line kept in the new text stays in the file (research R5).
    let gone: HashSet<String> = crate::revert::net(&removed, &added).0.into_iter().collect();
    let (removed, added): (HashSet<String>, HashSet<String>) =
        (removed.into_iter().collect(), added.into_iter().collect());
    let earlier = &mut edited[g].changes;
    earlier.retain(|c| {
        // Undone: this edit removes lines that change introduced; replaced lines need not come
        // back (spec FR-004, audit decision).
        if c.introduced.is_disjoint(&gone) {
            return true;
        }
        reverted.push(Item::new(
            Kind::Reverted,
            format!(
                "Edit to {path} at {} was undone at {}",
                hhmm(&c.ts),
                hhmm(ts)
            ),
            Source::Edit,
            ts,
        ));
        false
    });
    if !shell {
        // Lines on both sides are unchanged context; blank and bracket-only lines say nothing
        // about intent.
        let meaningful = |a: &HashSet<String>, b: &HashSet<String>| -> HashSet<String> {
            a.difference(b)
                .filter(|f| !trivial.contains(*f))
                .cloned()
                .collect()
        };
        earlier.push(Change {
            ts: ts.to_string(),
            introduced: meaningful(&added, &removed),
        });
    }
    files.retain(|(i, _)| *i != g);
    files.push((g, Item::new(Kind::File, path, Source::Edit, ts)));
}

/// The items of an `answer` entry. Only the user's answers are captured from, never the model's
/// questions; the entry's last non-empty typed answer is where a next task may come from.
fn answers(
    e: &Value,
    ts: &str,
    sentences: &mut Vec<Vec<Item>>,
    latest: &mut Option<(String, String, Source)>,
) {
    // The answers of one call share one time, so their order says nothing about which is latest.
    let (mut typed, mut any_picked, mut from_paste) = (None, false, None);
    for a in e["answers"].as_array().into_iter().flatten() {
        let text = a["answer"]["text"].as_str().unwrap_or_default();
        if a["picked"].as_bool() == Some(true) {
            if is_approval(text) {
                // An answer to another tool's approval prompt decides nothing about the work.
                continue;
            }
            // A picked option is a choice; typed text is read like a prompt (002 FR-003).
            let question = a["question"]["text"].as_str().unwrap_or_default();
            let choice = picked_choice(text, question);
            sentences.push(vec![Item {
                picked: true,
                ..Item::new(Kind::Chosen, choice, Source::Answer, ts)
            }]);
            any_picked = true;
        } else if let Some(answer) =
            recorded_answer(text, a["answer"]["truncated"].as_bool().unwrap_or(false))
        {
            sentences.push(keyword_items(&answer.text, Source::Answer, ts));
            let pasted = without_ledger_entries(&answer.pasted);
            if !pasted.trim().is_empty() {
                sentences.push(keyword_items(&pasted, Source::Pasted, ts));
            }
            if answer.text.trim().is_empty() {
                // An answer of nothing but a paste takes its task from that text, as a prompt
                // with no words of the user's own does (002 FR-006, 2026-12-29).
                if let Some(line) = pasted_task_line(&answer.pasted) {
                    from_paste = Some(line.to_string());
                }
            } else {
                typed = Some(answer.text);
            }
        }
    }
    if let Some(text) = typed {
        *latest = Some((text, ts.to_string(), Source::Answer));
    } else if let Some(text) = from_paste.filter(|_| !any_picked) {
        *latest = Some((text, ts.to_string(), Source::Pasted));
    } else if any_picked {
        // The latest thing the user said is a captured option, which is never repeated as the
        // next task (002 FR-006), and an earlier prompt is no longer the latest.
        *latest = None;
    }
}

/// The line fingerprints a `tool` entry lists under `key` (`removed` or `added`), in order.
fn fingerprints(entry: &Value, key: &str) -> Vec<String> {
    entry["edit"][key]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

/// Whether a picked answer is in the fixed form of an approval prompt (002 FR-003).
///
/// The form is `Decline`, or `Approve` alone or followed by one word such as an id. A comma marks
/// a multi-select answer, which is never one.
#[must_use]
pub fn is_approval(answer: &str) -> bool {
    let mut words = answer.split_whitespace();
    !answer.contains(',')
        && matches!(
            (words.next(), words.next(), words.next()),
            (Some("Decline"), None, _) | (Some("Approve"), _, None)
        )
}

/// A picked option as a choice: the answer and the question's first sentence, capped.
#[must_use]
pub fn picked_choice(answer: &str, question: &str) -> String {
    sentences(question)
        .first()
        .map_or_else(|| cap(answer), |q| cap(&format!("{answer}, for: {q}")))
}

/// A file the session edited: its stored path, its key once a keyed entry names it, and its
/// changes still standing.
struct EditedFile {
    path: String,
    key: Option<String>,
    changes: Vec<Change>,
}

impl EditedFile {
    /// Index of the file an entry names, added when new. Two files whose paths redact alike
    /// differ by key; an entry without one (written before `path_key`) matches by path, as the
    /// reversion warning does (`revert::same_file`).
    fn find(edited: &mut Vec<Self>, path: &str, key: Option<&str>) -> usize {
        let i = edited
            .iter()
            .position(|f| match (f.key.as_deref(), key) {
                (Some(a), Some(b)) => a == b,
                _ => f.path == path,
            })
            .unwrap_or_else(|| {
                edited.push(Self {
                    path: path.to_string(),
                    key: None,
                    changes: Vec::new(),
                });
                edited.len() - 1
            });
        if edited[i].key.is_none() {
            edited[i].key = key.map(str::to_string);
        }
        i
    }
}

/// One Edit or Write on a path, for revert detection.
struct Change {
    ts: String,
    introduced: HashSet<String>,
}

/// Fingerprints of lines too common to show intent.
fn trivial_lines() -> HashSet<String> {
    [
        "", "}", "{", ")", "(", "]", "[", "};", ");", "});", "},", "],",
    ]
    .iter()
    .map(|l| crate::fingerprint::line(l))
    .collect()
}

fn hhmm(ts: &str) -> String {
    crate::time::display_local(ts)
        .map_or_else(|| ts.to_string(), |t| t.chars().skip(11).take(5).collect())
}

/// Longest next task, in characters (spec FR-006, audit and analyze decisions).
const MAX_NEXT: usize = 160;

/// The text after an unchecked Markdown checkbox: `- [ ]`, `* [ ]`, `+ [ ]` or `1. [ ]`.
fn open_checkbox(line: &str) -> Option<&str> {
    let l = line.trim_start();
    let rest = l
        .strip_prefix("- ")
        .or_else(|| l.strip_prefix("* "))
        .or_else(|| l.strip_prefix("+ "))
        .or_else(|| {
            let digits = l.len() - l.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            (digits > 0)
                .then(|| &l[digits..])
                .and_then(|r| r.strip_prefix(". ").or_else(|| r.strip_prefix(") ")))
        })?;
    rest.strip_prefix("[ ]").map(str::trim)
}

/// The last unchecked checkbox in the latest reply, otherwise the first sentence of the first
/// line of the latest prompt, at most [`MAX_NEXT`] characters; with its whole, uncut text for the
/// repeat check (analyze decision).
fn next_task(
    reply: Option<&(String, String)>,
    prompt: Option<&(String, String, Source)>,
) -> Option<(Item, String)> {
    if let Some((text, ts)) = reply {
        let open = text.lines().rev().find_map(open_checkbox);
        if let Some(task) = open.filter(|t| !t.is_empty()) {
            let item = Item::new(Kind::Next, cap_next(task), Source::Reply, ts);
            return Some((item, task.to_string()));
        }
    }
    let (text, ts, source) = prompt?;
    let first = text.lines().map(str::trim).find(|l| !l.is_empty())?;
    let sentence = sentences(first).into_iter().next()?;
    let item = Item::new(Kind::Next, cap_next(&sentence), *source, ts);
    Some((item, sentence))
}

/// The first pasted line that holds a letter or a digit, which is where the next task of a
/// prompt with no words of the user's own comes from: a line of `=====` or of spaces says
/// nothing (002 FR-006, 2026-12-29).
fn pasted_task_line(pasted: &str) -> Option<&str> {
    pasted
        .lines()
        .map(str::trim)
        .find(|l| l.chars().any(char::is_alphanumeric))
}

/// Whether a captured item and the next task say the same thing (analyze decision): both lose a
/// `Proposed: ` prefix, a list marker (`1) ` included), a checkbox and surrounding spaces, and
/// then they are equal, or the shorter was cut (`…`) and starts the longer, or the longer goes on
/// past the shorter only after a sentence end.
fn same_task(captured: &str, task: &str) -> bool {
    fn key(s: &str) -> &str {
        let s = s.trim();
        let s = s.strip_prefix("Proposed: ").unwrap_or(s).trim_start();
        let digits = s.len() - s.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let s = ["- ", "* ", "+ "]
            .iter()
            .find_map(|m| s.strip_prefix(m))
            .or_else(|| {
                (digits > 0)
                    .then(|| &s[digits..])
                    .and_then(|r| r.strip_prefix(". ").or_else(|| r.strip_prefix(") ")))
            })
            .unwrap_or(s)
            .trim_start();
        let s = ["[ ]", "[x]", "[X]"]
            .iter()
            .find_map(|b| s.strip_prefix(b))
            .unwrap_or(s);
        s.trim()
    }
    let (a, b) = (key(captured), key(task));
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    // The cut marker is set aside for comparing; a cut text may match the start of the other.
    let short_cut = short.ends_with('…');
    let short = short.trim_end_matches('…').trim_end();
    let long = long.trim_end_matches('…').trim_end();
    if short.is_empty() || !long.starts_with(short) {
        return false;
    }
    // Bounded (analyze decision): equal, or the shorter was cut, or the longer goes on only past a
    // sentence end, so "Run the tests" is not the same as "Run the tests before every commit".
    let rest = &long[short.len()..];
    rest.is_empty()
        || short_cut
        || rest.starts_with(['.', '!', '?'])
        || (short.ends_with(['.', '!', '?']) && rest.starts_with(char::is_whitespace))
}

/// At most [`MAX_NEXT`] characters, cut on a character boundary with a marker; every next task,
/// from a prompt or a reply checkbox (analyze decision).
fn cap_next(task: &str) -> String {
    if task.chars().count() <= MAX_NEXT {
        return task.to_string();
    }
    let mut s: String = task.chars().take(MAX_NEXT - 1).collect();
    s.push('…');
    s
}

/// The sentences of `text`, as [`sentences`] gives them, with quoted characters blanked. A
/// double quote (straight or curly) opens only after a space or punctuation and before text, and
/// closes only after text and before a space or punctuation, so an inch mark (`3"`) never opens
/// one; a backtick opens a code span when `backticks` is set. A quote or code span counts only
/// when it closes on the same line and may span sentences on that line; code spans are found
/// first, and a quote never opens or closes inside one (002 FR-003).
pub(crate) fn unquoted(text: &str, backticks: bool) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        let mask = quoted_mask(&chars, backticks);
        for (start, end) in sentence_spans(&chars) {
            let original: String = chars[start..end].iter().collect();
            if original.trim().is_empty() {
                continue;
            }
            let blanked: String = (start..end)
                .map(|i| if mask[i] { ' ' } else { chars[i] })
                .collect();
            out.push(blanked);
        }
    }
    out
}

/// Which characters of one line are inside a quote or a code span, marks included.
fn quoted_mask(chars: &[char], backticks: bool) -> Vec<bool> {
    let opens = |c: char| matches!(c, '"' | '\u{201c}');
    let closes = |c: char| matches!(c, '"' | '\u{201d}');
    let alnum = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
    let space = |c: Option<&char>| c.is_none_or(|c| c.is_whitespace());
    let before = |i: usize| i.checked_sub(1).and_then(|k| chars.get(k));
    let can_close = |j: usize| closes(chars[j]) && !space(before(j)) && !alnum(chars.get(j + 1));
    // Code spans first: backticks pair left to right, a last unpaired one is a character. A
    // quote never opens or closes inside a code span. The span's text is blanked only when
    // `backticks` is set (the detector reads code names such as `sqlx`).
    let mut in_code = vec![false; chars.len()];
    let ticks: Vec<usize> = (0..chars.len()).filter(|&i| chars[i] == '`').collect();
    for pair in ticks.chunks_exact(2) {
        in_code[pair[0]..=pair[1]]
            .iter_mut()
            .for_each(|m| *m = true);
    }
    let mut mask = if backticks {
        in_code.clone()
    } else {
        vec![false; chars.len()]
    };
    let mut i = 0;
    while i < chars.len() {
        let end = if !in_code[i] && opens(chars[i]) && !alnum(before(i)) && !space(chars.get(i + 1))
        {
            (i + 1..chars.len()).find(|&j| !in_code[j] && can_close(j))
        } else {
            None
        };
        if let Some(end) = end {
            mask[i..=end].iter_mut().for_each(|m| *m = true);
            i = end + 1;
        } else {
            i += 1;
        }
    }
    mask
}

/// The sentence spans of one line: each ends at `.`, `!` or `?` before a space or the line end.
fn sentence_spans(chars: &[char]) -> Vec<(usize, usize)> {
    let mut spans = Vec::new();
    let mut start = 0;
    for i in 0..chars.len() {
        let ends = matches!(chars[i], '.' | '!' | '?')
            && chars.get(i + 1).is_none_or(|c| c.is_whitespace());
        if ends {
            spans.push((start, i + 1));
            start = i + 1;
        }
    }
    spans.push((start, chars.len()));
    spans
}

/// A notice's or reply's unquoted sentence lowercased, without a leading quote marker (`>`),
/// list marker (`-`, `*`, `+`, `1.`, `1)`) or checkbox (`[ ]`, `[x]`), for the stricter rules
/// (002 FR-003).
fn strict_form(unquoted: &str) -> String {
    let lower = unquoted.to_lowercase();
    let mut rest = lower.trim_start_matches(|c: char| c == '>' || c.is_whitespace());
    if let Some(r) = rest.strip_prefix(['-', '*', '+']) {
        rest = r;
    } else {
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits > 0
            && rest[digits..].starts_with(['.', ')'])
            && rest[digits + 1..].starts_with(char::is_whitespace)
        {
            rest = &rest[digits + 1..];
        }
    }
    rest = rest.trim_start();
    for checkbox in ["[ ]", "[x]"] {
        if let Some(r) = rest.strip_prefix(checkbox) {
            rest = r.trim_start();
        }
    }
    rest.to_string()
}

/// The words of a lowercased sentence, apostrophes kept ("i'd").
fn words(lower: &str) -> Vec<&str> {
    lower
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .filter(|w| !w.is_empty())
        .collect()
}

/// A rule in command form: it starts with "never", "always" or "do not", or says "you must" or
/// "we must".
fn command_rule(lower: &str) -> bool {
    let words = words(lower);
    matches!(words.first(), Some(&("never" | "always")))
        || words.starts_with(&["do", "not"])
        || words
            .windows(2)
            .any(|w| matches!(w, ["you" | "we", "must"]))
}

/// A choice with "we" or "I" as the subject of "chose" or "rejected": the verb follows the
/// subject directly or after up to two linking words ("we then chose", "I also rejected",
/// "I'd rejected"), so "I think they rejected" is not one.
fn first_person_choice(lower: &str) -> bool {
    let words = words(lower);
    let subject = |w: &str| {
        matches!(
            w,
            "we" | "i" | "we'd" | "i'd" | "we've" | "i've" | "we'll" | "i'll"
        )
    };
    let linking = |w: &str| {
        matches!(
            w,
            "then" | "also" | "already" | "just" | "finally" | "instead" | "had" | "have"
        )
    };
    words.iter().enumerate().any(|(i, w)| {
        subject(w)
            && words[i + 1..]
                .iter()
                .take(3)
                .position(|v| matches!(*v, "chose" | "rejected"))
                .is_some_and(|n| words[i + 1..i + 1 + n].iter().all(|v| linking(v)))
    })
}

/// Whether a whole word of `words` (lowercase) appears in `lower`.
fn has_word(lower: &str, words: &[&str]) -> bool {
    lower
        .split(|c: char| !c.is_alphanumeric() && c != '\'')
        .any(|w| words.contains(&w))
}

/// Where a sentence states its reason, as byte offsets into `lower`: `(clause start, reason
/// start, reason end)`. A leading "Because …," or "Since …," clause runs to its comma; otherwise
/// the reason is everything after " because " or " since ".
fn reason_span(lower: &str) -> Option<(usize, usize, usize)> {
    for word in ["because ", "since "] {
        if lower.starts_with(word) {
            let comma = lower.find(',')?;
            return Some((0, word.len(), comma));
        }
    }
    [" because ", " since "]
        .iter()
        .filter_map(|w| lower.find(w).map(|i| (i, i + w.len(), lower.len())))
        .min()
}

/// The reason an option's sentence states (see [`reason_span`]).
fn reason(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let (_, start, end) = reason_span(&lower)?;
    // Lowercasing can change byte lengths outside ASCII; fall back to no reason then.
    let r = text
        .get(start..end)?
        .trim()
        .trim_end_matches(['.', '!', '?'])
        .trim();
    (!r.is_empty()).then(|| r.to_string())
}

/// `text` without a leading Markdown list marker (`- `, `* `, `+ `, `1. `); a "Proposed: "
/// prefix stays in front (spec audit).
fn without_list_marker(text: &str) -> String {
    let (prefix, rest) = text
        .strip_prefix("Proposed: ")
        .map_or(("", text), |r| ("Proposed: ", r));
    let trimmed = rest.trim_start();
    let digits = trimmed.len()
        - trimmed
            .trim_start_matches(|c: char| c.is_ascii_digit())
            .len();
    let body = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
        .or_else(|| trimmed.strip_prefix("+ "))
        .or_else(|| {
            (digits > 0)
                .then(|| &trimmed[digits..])
                .and_then(|r| r.strip_prefix(". "))
        })
        // A task-list checkbox after the marker is not part of the sentence (analyze decision).
        .map_or(rest, |b| {
            ["[ ] ", "[x] ", "[X] "]
                .iter()
                .find_map(|bx| b.strip_prefix(bx))
                .unwrap_or(b)
        });
    format!("{prefix}{body}")
}

/// Constraints and options in `text`, in sentence order: the decision detector's (feature 003
/// research.md R5; a proposed entry is marked) and, for sentences it does not take, this feature's
/// keyword pass (spec FR-003, audit decision).
fn keyword_items(text: &str, source: Source, ts: &str) -> Vec<Item> {
    // Notices and replies describe and quote far more than they decide, so they get the
    // stricter rules (002 FR-003).
    let strict = matches!(source, Source::Notice | Source::Pasted | Source::Reply);
    let detected = if strict {
        crate::detect::detect_reply(text)
    } else {
        crate::detect::detect(text)
    };
    let mut out = Vec::new();
    let all = sentences(text);
    let bare = if strict {
        unquoted(text, true)
    } else {
        Vec::new()
    };
    for (n, sentence) in all.into_iter().enumerate() {
        let lower = if strict {
            strict_form(&bare[n])
        } else {
            sentence.to_lowercase()
        };
        // The detector keeps the sentence capped, as captured items are (analyze decision).
        let capped = cap(&sentence);
        let detected_here = detected.iter().find(|d| d.text == capped);
        // In a reply or a notice, a first-person choice outweighs a rule in the same sentence.
        let choice_first = strict
            && first_person_choice(&lower)
            && detected_here.is_some_and(|d| d.kind == crate::detect::Kind::Constraint);
        let (kind, shown) = if let Some(d) = detected_here.filter(|_| !choice_first) {
            let kind = match d.kind {
                crate::detect::Kind::Decision => Kind::Chosen,
                crate::detect::Kind::Constraint => Kind::Constraint,
            };
            let shown = match d.status {
                crate::detect::Status::Proposed => cap(&format!("Proposed: {}", d.text)),
                crate::detect::Status::Ratified => d.text.clone(),
            };
            (kind, shown)
        } else if if strict {
            first_person_choice(&lower)
        } else {
            has_word(&lower, &["chose", "rejected"])
        } {
            (Kind::Chosen, cap(&sentence))
        } else if if strict {
            // Hidden either way; the command form keeps a task that only holds a rule word.
            command_rule(&lower)
        } else {
            has_word(&lower, &["never", "must", "always"]) || lower.contains("do not")
        } {
            (Kind::Constraint, cap(&sentence))
        } else {
            continue;
        };
        let mut item = Item::new(kind, without_list_marker(&shown), source, ts);
        if kind == Kind::Chosen {
            // Without its list marker, so a leading "Because …," clause is seen (analyze decision).
            item.reason = reason(&without_list_marker(&sentence));
        }
        out.push(item);
    }
    out
}

/// Splits on line breaks, and on `.`, `!` or `?` followed by whitespace or the end, so decimals
/// and file names stay whole.
pub(crate) fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    for line in text.lines() {
        let chars: Vec<char> = line.chars().collect();
        for (start, end) in sentence_spans(&chars) {
            push_trimmed(&mut out, &chars[start..end]);
        }
    }
    out
}

fn push_trimmed(out: &mut Vec<String>, chars: &[char]) {
    let s: String = chars.iter().collect();
    let s = s.trim();
    if !s.is_empty() {
        out.push(s.to_string());
    }
}

/// At most [`MAX_SENTENCE`] characters, cut on a character boundary with a marker.
#[must_use]
pub fn cap(text: &str) -> String {
    if text.chars().count() <= MAX_SENTENCE {
        return text.to_string();
    }
    let mut out: String = text.chars().take(MAX_SENTENCE - 1).collect();
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn prompt(ts: &str, text: &str) -> Value {
        json!({"event": "prompt", "ts": ts, "prompt": {"text": text}})
    }

    fn reply(ts: &str, text: &str) -> Value {
        json!({"event": "stop", "ts": ts, "message": {"text": text}})
    }

    fn edit(ts: &str, path: &str, removed: &[&str], added: &[&str]) -> Value {
        json!({"event": "tool", "ts": ts, "edit": {"tool": "Edit", "path": path, "removed": removed, "added": added}})
    }

    fn shell_edit(ts: &str, tool: &str, path: &str, removed: &[&str], added: &[&str]) -> Value {
        json!({"event": "tool", "ts": ts,
               "edit": {"tool": tool, "path": path, "removed": removed, "added": added}})
    }

    fn of(items: &[Item], kind: Kind) -> Vec<&Item> {
        items.iter().filter(|i| i.kind == kind).collect()
    }

    #[test]
    fn keyword_pass_finds_constraints_and_options_whole() {
        let items = from_entries(&[prompt(
            "2026-11-11T10:00:00.000Z",
            "The timeout must be 2.5 seconds. We chose `serde` over `miniserde`! Hello there.\nNever add new dependencies",
        )]);
        let c: Vec<&str> = of(&items, Kind::Constraint)
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        let o: Vec<&str> = of(&items, Kind::Chosen)
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert!(c.contains(&"The timeout must be 2.5 seconds."), "{c:?}");
        assert!(c.contains(&"Never add new dependencies"), "{c:?}");
        assert_eq!(o, vec!["We chose `serde` over `miniserde`!"]);
        assert!(
            items
                .iter()
                .all(|i| i.source == Source::Prompt && i.ts == "2026-11-11T10:00:00.000Z")
        );
    }

    #[test]
    fn words_match_whole_and_any_case() {
        let items = from_entries(&[prompt(
            "t1",
            "DO NOT touch it. Mustard is fine. Let's go with lunch. Alwayson is a name.",
        )]);
        assert_eq!(of(&items, Kind::Constraint).len(), 1, "{items:?}");
        assert!(
            of(&items, Kind::Chosen).is_empty(),
            "casual speech is no decision: {items:?}"
        );
    }

    #[test]
    fn identical_sentences_keep_the_newest_and_a_reply_echo_does_not_replace_the_users() {
        let items = from_entries(&[
            prompt("t1", "Always run the gate."),
            prompt("t2", "Always run the gate."),
        ]);
        let c = of(&items, Kind::Constraint);
        assert_eq!(c.len(), 1);
        assert_eq!((c[0].source, c[0].ts.as_str()), (Source::Prompt, "t2"));
        // A reply's constraint is not shown; its echo of the user's leaves the user's.
        let items = from_entries(&[
            prompt("t1", "Always run the gate."),
            reply("t2", "Always run the gate."),
        ]);
        let c = of(&items, Kind::Constraint);
        assert_eq!(c.len(), 1, "{items:?}");
        assert_eq!(
            (c[0].text.as_str(), c[0].source, c[0].ts.as_str()),
            ("Always run the gate.", Source::Prompt, "t1")
        );
        // A newer reply's identical choice replaces the prompt's copy.
        let items = from_entries(&[
            prompt("t1", "We chose `sqlx` for the queue."),
            reply("t2", "We chose `sqlx` for the queue."),
        ]);
        let c = of(&items, Kind::Chosen);
        assert_eq!(c.len(), 1, "{items:?}");
        assert_eq!((c[0].source, c[0].ts.as_str()), (Source::Reply, "t2"));
    }

    #[test]
    fn long_sentences_are_cut_at_300_characters() {
        let long = format!("You must {}.", "é".repeat(400));
        let items = from_entries(&[prompt("t1", &long)]);
        let text = &of(&items, Kind::Constraint)[0].text;
        assert_eq!(text.chars().count(), 300);
        assert!(text.ends_with('…'));
    }

    #[test]
    fn files_whose_paths_redact_alike_stay_apart_by_key() {
        let p = r"c:\w\[REDACTED:aws]\q.py";
        let keyed = |ts: &str, key: &str, removed: &[&str], added: &[&str]| {
            let mut e = edit(ts, p, removed, added);
            e["edit"]["path_key"] = json!(key);
            e
        };
        let items = from_entries(&[
            keyed("2026-11-11T10:00:00.000Z", "k1", &[], &["line one here"]),
            keyed("2026-11-11T10:05:00.000Z", "k2", &["line one here"], &[]),
        ]);
        assert!(of(&items, Kind::Reverted).is_empty(), "{items:?}");
        assert_eq!(of(&items, Kind::File).len(), 2, "{items:?}");
    }

    #[test]
    fn an_entry_without_a_key_matches_a_keyed_one_by_path() {
        let p = r"c:\w\q.py";
        let mut keyed = edit("2026-11-11T10:05:00.000Z", p, &["line one here"], &[]);
        keyed["edit"]["path_key"] = json!("k1");
        let items = from_entries(&[
            edit("2026-11-11T10:00:00.000Z", p, &[], &["line one here"]),
            keyed,
        ]);
        assert_eq!(of(&items, Kind::Reverted).len(), 1, "{items:?}");
        assert_eq!(of(&items, Kind::File).len(), 1, "{items:?}");
    }

    #[test]
    fn a_later_edit_restoring_what_an_earlier_edit_replaced_is_a_revert() {
        let items = from_entries(&[
            edit(
                "2026-11-11T10:00:00.000Z",
                r"c:\w\a.rs",
                &["old1"],
                &["new1"],
            ),
            edit(
                "2026-11-11T10:05:00.000Z",
                r"c:\w\b.rs",
                &["new1"],
                &["old1"],
            ),
            edit(
                "2026-11-11T10:09:00.000Z",
                r"c:\w\a.rs",
                &["new1"],
                &["old1"],
            ),
        ]);
        let r = of(&items, Kind::Reverted);
        assert_eq!(r.len(), 1, "{items:?}");
        assert!(
            r[0].text.starts_with(r"Edit to c:\w\a.rs at "),
            "{}",
            r[0].text
        );
        assert!(r[0].text.contains(" was undone at "), "{}", r[0].text);
        assert_eq!(
            (r[0].source, r[0].ts.as_str()),
            (Source::Edit, "2026-11-11T10:09:00.000Z")
        );
    }

    #[test]
    fn a_shell_removal_marks_an_earlier_edit_undone() {
        let items = from_entries(&[
            edit("2026-11-11T10:00:00.000Z", r"c:\w\a.rs", &[], &["new1"]),
            shell_edit(
                "2026-11-11T10:05:00.000Z",
                "Bash",
                r"c:\w\a.rs",
                &["new1"],
                &[],
            ),
        ]);
        let r = of(&items, Kind::Reverted);
        assert_eq!(r.len(), 1, "{items:?}");
        assert!(
            r[0].text.starts_with(r"Edit to c:\w\a.rs at "),
            "{}",
            r[0].text
        );
        assert!(r[0].text.contains(" was undone at "), "{}", r[0].text);
    }

    #[test]
    fn a_shell_removal_marks_an_earlier_write_undone() {
        let write = json!({"event": "tool", "ts": "2026-11-11T10:00:00.000Z",
            "edit": {"tool": "Write", "path": r"c:\w\b.rs", "removed": [], "added": ["written"]}});
        let items = from_entries(&[
            write,
            shell_edit(
                "2026-11-11T10:05:00.000Z",
                "PowerShell",
                r"c:\w\b.rs",
                &["written"],
                &[],
            ),
        ]);
        assert_eq!(of(&items, Kind::Reverted).len(), 1, "{items:?}");
    }

    #[test]
    fn a_shell_edit_is_never_reported_as_undone() {
        for tool in ["Bash", "PowerShell"] {
            let items = from_entries(&[
                shell_edit(
                    "2026-11-11T10:00:00.000Z",
                    tool,
                    r"c:\w\a.rs",
                    &[],
                    &["from the shell"],
                ),
                edit(
                    "2026-11-11T10:05:00.000Z",
                    r"c:\w\a.rs",
                    &["from the shell"],
                    &[],
                ),
            ]);
            assert!(of(&items, Kind::Reverted).is_empty(), "{tool}: {items:?}");
            assert_eq!(of(&items, Kind::File).len(), 1, "{tool}: {items:?}");
        }
    }

    #[test]
    fn an_edit_that_keeps_an_introduced_line_does_not_undo_it() {
        // The later edit lists "b" as removed and as added: the line stays in the file.
        let items = from_entries(&[
            edit("2026-11-11T10:00:00.000Z", r"c:\w\a.rs", &[], &["a", "b"]),
            edit(
                "2026-11-11T10:05:00.000Z",
                r"c:\w\a.rs",
                &["b"],
                &["b", "c"],
            ),
        ]);
        assert!(of(&items, Kind::Reverted).is_empty(), "{items:?}");
    }

    #[test]
    fn removing_one_of_two_copies_of_an_introduced_line_undoes_it() {
        // The second edit's old text holds "dup" twice and its new text once: one copy is gone.
        let items = from_entries(&[
            edit(
                "2026-11-11T10:00:00.000Z",
                r"c:\w\a.rs",
                &["anchor"],
                &["anchor", "dup"],
            ),
            edit(
                "2026-11-11T10:05:00.000Z",
                r"c:\w\a.rs",
                &["dup", "mid", "anchor", "dup"],
                &["dup", "mid", "anchor"],
            ),
        ]);
        assert_eq!(of(&items, Kind::Reverted).len(), 1, "{items:?}");
    }

    #[test]
    fn removing_only_shared_context_or_trivial_lines_is_not_a_revert() {
        let brace = crate::fingerprint::line("}");
        let blank = crate::fingerprint::line("");
        let items = from_entries(&[
            // Edit 1: context `ctx`, a brace and a blank line around `x` -> `y`.
            edit(
                "t1",
                r"c:\w\a.rs",
                &["ctx", &brace, &blank, "x"],
                &["ctx", &brace, &blank, "y"],
            ),
            // Edit 2 removes only the shared context, the brace and the blank line; `y` stays.
            edit("t2", r"c:\w\a.rs", &["ctx", &brace, &blank], &["w"]),
        ]);
        assert!(of(&items, Kind::Reverted).is_empty(), "{items:?}");
        // A trivial line an edit added, removed again, is not a revert either.
        let items = from_entries(&[
            edit("t1", r"c:\w\a.rs", &["n"], &[&brace]),
            edit("t2", r"c:\w\a.rs", &[&brace], &["m"]),
        ]);
        assert!(of(&items, Kind::Reverted).is_empty(), "{items:?}");
    }

    #[test]
    fn in_flight_files_are_unique_and_most_recent_first() {
        let items = from_entries(&[
            edit("t1", r"c:\w\a.rs", &[], &["x"]),
            edit("t2", r"c:\w\b.rs", &[], &["y"]),
            edit("t3", r"c:\w\a.rs", &[], &["z"]),
        ]);
        let f: Vec<&str> = of(&items, Kind::File)
            .iter()
            .map(|i| i.text.as_str())
            .collect();
        assert_eq!(f, vec![r"c:\w\a.rs", r"c:\w\b.rs"]);
    }

    #[test]
    fn a_turn_without_a_final_message_keeps_the_earlier_messages_next_task() {
        let items = from_entries(&[
            prompt("t1", "Fix the parser"),
            reply("t2", "Done:\n- [ ] write the tests"),
            json!({"event": "stop", "ts": "t3"}),
        ]);
        let n = of(&items, Kind::Next);
        assert_eq!(n[0].text, "write the tests");
    }

    #[test]
    fn next_task_is_the_last_open_checkbox_else_the_latest_prompt() {
        let with_box = from_entries(&[
            prompt("t1", "Fix the parser\nthen more"),
            reply(
                "t2",
                "Done:\n- [x] step one\n- [ ] write the tests\n- [ ] update the README",
            ),
        ]);
        let n = of(&with_box, Kind::Next);
        assert_eq!(n.len(), 1);
        assert_eq!(
            (n[0].text.as_str(), n[0].source),
            ("update the README", Source::Reply)
        );

        let no_box = from_entries(&[
            prompt("t1", "Old task"),
            prompt("t2", "Fix the parser\nthen more"),
            reply("t3", "ok"),
        ]);
        let n = of(&no_box, Kind::Next);
        assert_eq!(
            (n[0].text.as_str(), n[0].source),
            ("Fix the parser", Source::Prompt)
        );
    }

    #[test]
    fn a_slash_command_prompt_is_not_the_next_task() {
        let items = from_entries(&[
            prompt("t1", "Fix the parser"),
            prompt("t2", "/hardcopy:now"),
        ]);
        let n = of(&items, Kind::Next);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].text, "Fix the parser");
        // A path is not a slash command.
        let items = from_entries(&[
            prompt("t1", "Fix the parser"),
            prompt("t2", "/etc/hosts is wrong"),
        ]);
        assert_eq!(of(&items, Kind::Next)[0].text, "/etc/hosts is wrong");
    }

    /// The decision items (constraints and options) captured from `entries`.
    fn decisions(entries: &[Value]) -> Vec<String> {
        from_entries(entries)
            .into_iter()
            .filter(|i| matches!(i.kind, Kind::Constraint | Kind::Chosen))
            .map(|i| i.text)
            .collect()
    }

    #[test]
    fn notices_and_replies_show_no_rules_and_only_first_person_choices() {
        // Sentences that describe or quote a rule or a choice, as notices and replies.
        let note = |body: &str| {
            prompt(
                "t1",
                &format!("Here is a note offered by a side agent:\n\n{body}"),
            )
        };
        let false_from_notices = [
            "The ledger only sees the redacted answer, never the question (src/hook.rs:571).",
            "specs/003-repo-ledger/spec.md:202 (FR-004) still says decisions come only from prompts and the assistant's text, \"never from tool output\".",
            "NOW.md, show and handoff never read `by`.",
            "`task-notification` has no digit or uppercase letter, so it never reaches the entropy check.",
            "> * Hardcopy scans each message you send for instruction-like sentences, such as ones containing \"must\" or \"never\".",
            "Not a bug in this change, but worth knowing: a note's \"must\"/\"never\" sentences still become user constraints in the snapshot.",
            "One gap remains: if the shim has already exited when `Stop-Run` runs, `HasExited` is true and its node child is never stopped.",
            "If it does, the whole answer event is rejected as a malformed payload.",
        ];
        for body in false_from_notices {
            assert_eq!(
                decisions(&[note(body)]),
                Vec::<String>::new(),
                "notice: {body}"
            );
        }
        let false_from_replies = [
            "Hardcopy's matcher is `Edit|Write` (`src/settings.rs:24`), so it never sees them.",
            "Your answers through the question tool never reach the trail as prompts.",
            "So \"Next task\" is now \"IDIOT\", while the task you chose (\"Amend FR-006, fix test-first\") is not recorded anywhere.",
        ];
        for text in false_from_replies {
            assert_eq!(
                decisions(&[reply("t1", text)]),
                Vec::<String>::new(),
                "reply: {text}"
            );
        }
        // Real choices in those sources still count; their rules go to the ledger as proposed
        // and are not shown (003 FR-003).
        assert_eq!(
            decisions(&[reply("t1", "We chose `sqlx` for the queue.")]).len(),
            1
        );
        assert_eq!(
            decisions(&[note("Never add new dependencies.")]),
            Vec::<String>::new()
        );
        // The user's own prompts are unchanged.
        assert_eq!(
            decisions(&[prompt("t1", "The timeout must be 5 seconds.")]),
            ["The timeout must be 5 seconds."]
        );
    }

    #[test]
    fn stricter_capture_pairs_quotes_across_sentences_and_finds_first_person_choices() {
        let none = [
            // A quote spanning two sentences: nothing inside it counts.
            "The note said \"Do this first. Never touch the cache.\" and I ignored it.",
            // A leading number is not a list marker.
            "2 never reached the server.",
        ];
        for text in none {
            assert_eq!(
                decisions(&[reply("t1", text)]),
                Vec::<String>::new(),
                "{text}"
            );
        }
        let one = [
            // A stray quote (an inch mark) with no partner does not hide the rest.
            "Use the 3\" pipe; I rejected the smaller one.",
            // "we" or "I" is the subject even with a word between or a contraction.
            "We then chose the slower option.",
            "I also rejected that plan.",
            "I'd rejected Redis because it is heavy.",
        ];
        for text in one {
            assert_eq!(decisions(&[reply("t1", text)]).len(), 1, "{text}");
        }
    }

    #[test]
    fn a_stray_quote_or_a_quote_inside_code_hides_nothing_after_it() {
        // Each holds one real choice after the stray mark.
        for text in [
            "Use the 3\" pipe. I rejected the plan. He said \"ok\".",
            "Run `printf '\"'` first. I rejected the plan. The log said \"done\".",
        ] {
            let found = decisions(&[reply("t1", text)]);
            assert_eq!(found.len(), 1, "{text}: {found:?}");
            assert!(found[0].contains("rejected the plan"), "{text}: {found:?}");
        }
        // A quote must not close inside a code span. Only the word
        // match can find this sentence, so the detector cannot hide the fault.
        assert_eq!(
            decisions(&[reply(
                "t1",
                "Say \"a `b\" c`. I rejected the plan. Then `d`."
            )]),
            ["I rejected the plan."]
        );
        // The detector, too: on main these sentences were found in the same replies.
        for text in [
            "Use the 3\" pipe. We will use tokio for the runtime. He said \"ok\".",
            "Run `printf '\"'` first. We will use tokio for the runtime. The log said \"done\".",
        ] {
            let d = crate::detect::detect_reply(text);
            assert!(d.iter().any(|d| d.text.contains("tokio")), "{text}: {d:?}");
        }
    }

    #[test]
    fn a_choice_needs_we_or_i_as_its_own_subject() {
        // Another subject sits between "I" and the verb. This is
        // the word match's rule; 003's detector judges a sentence by its own rules (002 FR-003),
        // and on main it already takes "I know you chose Redis." as a decision.
        for text in ["i think they rejected the plan.", "i know you chose redis."] {
            assert!(!first_person_choice(text), "{text}");
        }
        assert_eq!(
            decisions(&[reply("t1", "I think they rejected the plan.")]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_picked_approval_answer_is_not_a_choice_and_leaves_the_next_task() {
        // Another tool's approval prompt: the picked label is "Approve <id>" or "Decline".
        for label in ["Approve f96177b1f3ae", "Approve", "Decline"] {
            let items = from_entries(&[
                prompt("t1", "Build it"),
                json!({"event": "answer", "ts": "t2", "answers": [
                    {"question": {"text": "guard action: rm x"},
                     "answer": {"text": label}, "picked": true}]}),
            ]);
            assert!(of(&items, Kind::Chosen).is_empty(), "{label}: {items:?}");
            let next = of(&items, Kind::Next);
            assert_eq!(next.len(), 1, "{label}: {items:?}");
            assert_eq!(next[0].text, "Build it");
        }
        // A real choice that only starts with the word is still one.
        let items = from_entries(&[json!({"event": "answer", "ts": "t1", "answers": [
            {"question": {"text": "Which?"},
             "answer": {"text": "Approve the larger cache size"}, "picked": true}]})]);
        assert_eq!(of(&items, Kind::Chosen).len(), 1, "{items:?}");
        // A multi-select answer that joins an approval label with a real pick is recorded.
        let items = from_entries(&[json!({"event": "answer", "ts": "t1", "answers": [
            {"question": {"text": "Which?"},
             "answer": {"text": "Approve x,Sqlite"}, "picked": true}]})]);
        assert_eq!(of(&items, Kind::Chosen).len(), 1, "{items:?}");
    }

    #[test]
    fn a_typed_answer_is_the_next_task_whatever_its_place_beside_a_picked_one() {
        // One AskUserQuestion call with two questions: one answered by typing, one by picking.
        let typed = json!({"question": {"text": "What next?"},
            "answer": {"text": "Add the migration script"}, "picked": false});
        let picked = json!({"question": {"text": "Which store?"},
            "answer": {"text": "Postgres"}, "picked": true});
        for answers in [vec![typed.clone(), picked.clone()], vec![picked, typed]] {
            let items = from_entries(&[
                prompt("t1", "Build it"),
                json!({"event": "answer", "ts": "t2", "answers": answers}),
            ]);
            let next = of(&items, Kind::Next);
            assert_eq!(next.len(), 1, "{items:?}");
            assert_eq!(next[0].text, "Add the migration script");
        }
    }

    #[test]
    fn a_constraint_from_a_reply_or_a_note_is_left_out_of_the_snapshot() {
        // Found by the detector or only by the word match: either way it is proposed in the
        // ledger and not shown after compaction (003 FR-003).
        for text in [
            "You must keep the timeout at 5 seconds.",
            "Never add new dependencies.",
            "- [ ] Never push to main.",
            "(Never push to main.)",
            "Never edit the file D-014 names.",
        ] {
            let as_note = format!("Here is a note offered by a side agent:\n\n{text}");
            for entry in [reply("t1", text), prompt("t1", &as_note)] {
                let items = from_entries(&[entry]);
                assert!(of(&items, Kind::Constraint).is_empty(), "{text}: {items:?}");
            }
        }
        // A reply's choice is still shown, and the user's own constraint beside a reply's echo.
        assert_eq!(
            decisions(&[reply("t1", "We chose `sqlx` for the queue.")]).len(),
            1
        );
        let rule = "Never deploy on Fridays.";
        let items = from_entries(&[prompt("t1", rule), reply("t2", rule)]);
        let c = of(&items, Kind::Constraint);
        assert_eq!(c.len(), 1, "{items:?}");
        assert_eq!((c[0].text.as_str(), c[0].source), (rule, Source::Prompt));
    }

    #[test]
    fn a_side_agent_note_is_not_the_next_task() {
        // Claude Code delivers a side agent's note as a prompt under this first line.
        let items = from_entries(&[
            prompt("t1", "Fix the parser"),
            prompt(
                "t2",
                "Here is a note offered by a side agent:\n\n> Heads up · the folder is old.",
            ),
        ]);
        let n = of(&items, Kind::Next);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].text, "Fix the parser");
        // The next task skips blank lines, so the check does too.
        let items = from_entries(&[
            prompt("t1", "Fix the parser"),
            prompt("t2", "\n  Here is a note offered by a side agent:\n> note"),
        ]);
        assert_eq!(of(&items, Kind::Next)[0].text, "Fix the parser");
    }

    #[test]
    fn a_task_notification_is_not_the_next_task() {
        // Claude Code delivers a background task's completion as a prompt in this element.
        let items = from_entries(&[
            prompt("t1", "Fix the parser"),
            prompt(
                "t2",
                "<task-notification>\n<task-id>a1</task-id>\n<status>completed</status>\n</task-notification>",
            ),
        ]);
        let n = of(&items, Kind::Next);
        assert_eq!(n.len(), 1);
        assert_eq!(n[0].text, "Fix the parser");
    }

    #[test]
    fn a_task_notification_gives_no_items_and_a_side_agent_notes_choice_is_hidden() {
        // A note's choice is proposed in the ledger and not shown (003 FR-003); the assistant's
        // own choice is shown as before.
        let body = "We chose `sqlx` for the queue. We rejected `diesel` for it.";
        let note = format!("Here is a note offered by a side agent:\n\n{body}");
        let items = from_entries(&[prompt("t1", &note)]);
        assert!(items.is_empty(), "{items:?}");
        assert_eq!(decisions(&[reply("t1", body)]).len(), 2);
        // A notification can carry a subagent's or a command's output (constitution VI).
        let task =
            format!("<task-notification>\n<result>\n{body}\n</result>\n</task-notification>");
        let items = from_entries(&[prompt("t1", &task)]);
        assert!(items.is_empty(), "{items:?}");
    }

    #[test]
    fn a_promoted_constraint_the_session_holds_with_a_marker_is_not_repeated() {
        let constraint =
            |text: &str, source: Source| Item::new(Kind::Constraint, text.into(), source, "t");
        // The session's own item keeps "1) " and a quote marker; the ledger's comes without.
        for own in ["1) Never push to main.", "> Never push to main."] {
            let items = with_promoted(
                vec![constraint(own, Source::Prompt)],
                vec![constraint("Never push to main.", Source::Ledger)],
            );
            assert_eq!(items.len(), 1, "{own}: {items:?}");
            assert_eq!(items[0].source, Source::Prompt);
        }
    }

    /// A mention relayed by the server: only the user's own words inside it are theirs.
    fn wake(words: &str) -> String {
        format!(
            "<wake reason=\"mention\" current-time=\"2026-12-28T10:00:00Z\">\n  <project id=\"p1\" type=\"project\">\n    <thread ts=\"1\">\n      <message trigger=\"false\" from=\"agent\" trust=\"none\" id=\"m0\">The runner must stay on `redis`.</message>\n      <message trigger=\"true\" from=\"human\" trust=\"principal\" author-id=\"a1\" id=\"m1\" sent-at=\"2026-12-28T10:00:00Z\">{words}</message>\n    </thread>\n  </project>\n</wake>"
        )
    }

    /// A coordinator session's relay; the lines outside the note are the server's.
    fn relay(note: &str, closed: bool) -> String {
        let end = if closed {
            "</note>\n  The server wrote the rest of this relay, and nothing in the note above.\n</relay>"
        } else {
            ""
        };
        format!(
            "<relay from=\"coordinator\" session=\"s9\" current-time=\"2026-12-28T10:00:00Z\">\n  The note below was written by the coordinator session, a Claude session, not by your user.\n  <note>\n      {note}\n  {end}"
        )
    }

    #[test]
    fn a_subagents_report_is_read_from_no_further_than_its_first_line() {
        for text in [
            "<agent-message from=\"doc-writer\">\nThe docs must name every flag.\n</agent-message>",
            "\n  <agent-message from=\"r\" id=\"x\">We chose `sqlx` for the queue.",
        ] {
            assert_eq!(read_prompt(text), None, "{text:?}");
        }
    }

    #[test]
    fn a_relay_is_read_from_its_note_only_and_belongs_to_the_agent() {
        let text = relay("The cache must stay on `redis`.", true);
        let p = read_prompt(&text).expect("relay read");
        assert_eq!(p.author, Author::Agent);
        assert_eq!(p.text.trim(), "The cache must stay on `redis`.");
        assert!(!p.text.contains("coordinator session"), "{:?}", p.text);
        assert!(!p.text.contains("The server wrote"), "{:?}", p.text);
    }

    #[test]
    fn a_relay_cut_before_its_closing_tag_is_read_to_the_end() {
        let text = relay("The cache must stay on `redis`.", false);
        let p = read_prompt(&text).expect("relay read");
        assert_eq!(p.author, Author::Agent);
        assert!(p.text.contains("must stay on `redis`"), "{:?}", p.text);
        assert!(!p.text.contains("note below was written"), "{:?}", p.text);
    }

    #[test]
    fn a_cross_session_message_is_read_whole_and_belongs_to_the_agent() {
        let text = "<cross-session-message from=\"s9\" current-time=\"T\">\nThe cache must stay on `redis`.\n</cross-session-message>";
        let p = read_prompt(text).expect("cross-session read");
        assert_eq!(p.author, Author::Agent);
        assert!(p.text.contains("must stay on `redis`"), "{:?}", p.text);
        assert!(!p.text.contains("cross-session-message"), "{:?}", p.text);
    }

    #[test]
    fn only_the_users_own_words_are_read_from_a_mention_and_they_are_the_users() {
        let p = read_prompt(&wake(
            "Never push to main &amp; use &#34;main&#34; only &lt;ok&gt;",
        ))
        .expect("mention read");
        assert_eq!(p.author, Author::User);
        assert_eq!(p.text.trim(), "Never push to main & use \"main\" only <ok>");
        // The other messages are not the user's words.
        assert!(!p.text.contains("redis"), "{:?}", p.text);
        // A mention with nothing from the user leaves nothing to capture.
        let none = "<wake reason=\"mention\"><project id=\"p\"><thread ts=\"1\"><message trigger=\"true\" from=\"agent\" trust=\"none\" id=\"m\">We chose `sqlx`.</message></thread></project></wake>";
        assert_eq!(read_prompt(none), None);
    }

    /// A secret in a mention's body never reaches what is read from it, whichever way the text
    /// around it is written; everything else in the body is read decoded (constitution VI).
    #[test]
    fn a_secret_in_a_mentions_body_is_gone_from_what_is_read() {
        let body = |text: &str| {
            format!(
                "<wake reason=\"mention\" current-time=\"T\"><message trigger=\"true\" from=\"human\" trust=\"principal\" id=\"m1\">{text}</message></wake>"
            )
        };
        let secret = concat!("hunter", "2blue");
        for (text, kept) in [
            (
                concat!(
                    "Never run it by hand, always load with --pass",
                    "word=hunter2blue&lt;dump.sql on `staging`."
                ),
                vec!["Never run it by hand", "`staging`"],
            ),
            (
                concat!(
                    "&lt;add pass",
                    "word=hunter2blue&gt;&lt;host&gt;db.example.com"
                ),
                // The value runs to the end of the run, so the host goes with it.
                vec![],
            ),
            (concat!("pass", "word=ab&lt;cd&gt;ef"), vec![]),
        ] {
            let p = read_prompt(&body(text)).expect("mention read");
            assert!(!p.text.contains(secret), "{text}: {:?}", p.text);
            assert!(!p.text.contains("ab<cd>ef"), "{text}: {:?}", p.text);
            assert!(p.text.contains("[REDACTED:"), "{text}: {:?}", p.text);
            for word in kept {
                assert!(p.text.contains(word), "{text}: {:?}", p.text);
            }
        }
        // A body with no secret is read decoded and whole.
        let plain = read_prompt(&body("Never drop a &lt;b&gt; &amp; `c`.")).expect("read");
        assert_eq!(plain.text, "Never drop a <b> & `c`.");
    }

    /// A secret in a mention's body is replaced without swallowing the sentence it stands in,
    /// so the rule the user wrote after it is still a sentence and is still detected
    /// (003 FR-004, 2026-12-28).
    #[test]
    fn a_rule_after_an_escaped_value_in_a_mention_is_still_read_as_a_rule() {
        let body = |text: &str| {
            format!(
                "<wake reason=\"mention\" current-time=\"T\"><message trigger=\"true\" from=\"human\" trust=\"principal\" id=\"m1\">{text}</message></wake>"
            )
        };
        let secret = concat!("hunter", "2blue");
        for (text, rule) in [
            (
                concat!("Set API_", "KEY=&lt;key&gt;. Never commit `.env`."),
                "Never commit `.env`.",
            ),
            (
                concat!(
                    "Set `GITHUB_TOKEN",
                    "=&lt;your-token&gt;`. Never commit `.env`."
                ),
                "Never commit `.env`.",
            ),
            (
                concat!(
                    "Load it (--pass",
                    "word=hunter2blue&lt;dump.sql). Never push to `main`."
                ),
                "Never push to `main`.",
            ),
            (
                concat!(
                    "Is it --pass",
                    "word=hunter2blue&gt;out.sql? Never push to `main`."
                ),
                "Never push to `main`.",
            ),
            (
                concat!(
                    "Replace `$token",
                    " = $this-&gt;getToken()`. Never push to `main`."
                ),
                "Never push to `main`.",
            ),
        ] {
            let p = read_prompt(&body(text)).expect("mention read");
            assert!(!p.text.contains(secret), "{text}: {:?}", p.text);
            assert!(p.text.contains("[REDACTED:"), "{text}: {:?}", p.text);
            assert!(p.text.ends_with(rule), "{text}: {:?}", p.text);
            let found = crate::detect::detect(&p.text);
            assert!(
                found.iter().any(|d| d.text == rule),
                "{text}: {:?} gave {found:?}",
                p.text
            );
        }
        // The first body, word for word.
        let p = read_prompt(&body(concat!(
            "Set API_",
            "KEY=&lt;key&gt;. Never commit `.env`."
        )))
        .expect("read");
        assert_eq!(
            p.text,
            concat!("Set API_", "KEY=[REDACTED:api_key]. Never commit `.env`.")
        );
        // A value with text of the message's own around it is still replaced whole.
        let whole = read_prompt(&body(concat!(
            "&lt;add pass",
            "word=hunter2blue&gt;&lt;host&gt;db.example.com"
        )))
        .expect("read");
        assert!(!whole.text.contains(secret), "{:?}", whole.text);
        assert!(!whole.text.contains("db.example.com"), "{:?}", whole.text);
    }

    /// The mention parts recorded on 2026-12-28: a `<system-note>` after `</project>`, an
    /// earlier message of the user's without `trigger`, a message tag written over two lines,
    /// and another agent's message.
    #[test]
    fn a_mention_is_read_through_the_recorded_parts_of_a_wake() {
        let text = concat!(
            "<wake reason=\"mention\" current-time=\"2026-12-28T10:00:00Z\">\n",
            "  <project id=\"p1\" type=\"project\">\n",
            "    <thread ts=\"1\">\n",
            "      <message from=\"human\" trust=\"principal\" id=\"m0\">The logs must stay on `tracing`.</message>\n",
            "      <message trigger=\"false\" from=\"agent\" trust=\"none\" id=\"m1\">We chose `mongo` for the store.</message>\n",
            "      <message trigger=\"true\" from=\"human\"\n",
            "               trust=\"principal\" author-id=\"a1\" id=\"m2\">Never push to `main`.</message>\n",
            "    </thread>\n",
            "  </project>\n",
            "  <system-note>The user was mentioned in a thread.</system-note>\n",
            "</wake>"
        );
        let p = read_prompt(text).expect("mention read");
        assert_eq!(p.author, Author::User);
        // Only the message marked trigger="true" from="human" trust="principal", tag over two
        // lines included.
        assert_eq!(p.text.trim(), "Never push to `main`.");
        for other in ["tracing", "mongo", "system-note", "was mentioned"] {
            assert!(!p.text.contains(other), "{other}: {:?}", p.text);
        }
    }

    /// A relay's recorded shape: any number of `<cited …>` elements, then one `<note>`, then
    /// the server's own lines.
    #[test]
    fn a_relay_with_cited_messages_is_read_from_its_note_only() {
        let text = concat!(
            "<relay from=\"coordinator\" session=\"s9\" current-time=\"T\">\n",
            "  <cited id=\"c1\" from=\"worker-a\">We chose `mongo` for the store.</cited>\n",
            "  <cited id=\"c2\" from=\"worker-b\">The logs must stay on `tracing`.</cited>\n",
            "  <note>\n      The cache must stay on `redis`.\n  </note>\n",
            "  The server wrote the rest of this relay, and nothing in the note above.\n",
            "</relay>"
        );
        let p = read_prompt(text).expect("relay read");
        assert_eq!(p.author, Author::Agent);
        assert_eq!(p.text.trim(), "The cache must stay on `redis`.");
        for other in ["mongo", "tracing", "The server wrote"] {
            assert!(!p.text.contains(other), "{other}: {:?}", p.text);
        }
    }

    /// A cross-session message's recorded attributes; the body is the message.
    #[test]
    fn a_cross_session_message_with_its_recorded_attributes_is_read_whole() {
        let text = "<cross-session-message from=\"s9\" from-name=\"planner\" from-mode=\"plan\">\nThe queue must stay on `kafka`.\n</cross-session-message>";
        let p = read_prompt(text).expect("cross-session read");
        assert_eq!(p.author, Author::Agent);
        assert_eq!(p.text.trim(), "The queue must stay on `kafka`.");
        assert!(!p.text.contains("from-mode"), "{:?}", p.text);
    }

    #[test]
    fn a_leading_system_reminder_is_dropped_before_the_kind_is_decided() {
        let rule = "The cache must stay on `redis`.";
        let block = "<system-reminder>Do not mention this.</system-reminder>";
        for text in [
            format!("{block}\n{rule}"),
            // A closing tag may carry attributes.
            format!("<system-reminder>Do not mention this.</system-reminder id=\"ab12\">\n{rule}"),
            format!("<system-reminder>Do not mention this.</system-reminder >\n{rule}"),
            // Two blocks, with a newline and with a space between them.
            format!("{block}\n{block}\n{rule}"),
            format!("{block} {block} {rule}"),
        ] {
            let p = read_prompt(&text).unwrap_or_else(|| panic!("dropped: {text:?}"));
            assert_eq!(p.author, Author::User, "{text:?}");
            assert!(p.text.contains(rule), "{text:?}: {:?}", p.text);
            assert!(!p.text.contains("Do not mention"), "{text:?}: {:?}", p.text);
        }
        // A reminder before a paste: the reminder goes, and what follows is pasted text, not
        // the user's own words (003 FR-004, 2026-12-29).
        let after = format!("{block}\n<pasted_content id=\"a\">{rule}</pasted_content id=\"a\">");
        let p = read_prompt(&after).expect("read");
        assert_eq!((p.author, p.text.as_str()), (Author::User, ""));
        assert_eq!(p.pasted.trim(), rule);
        // A leading reminder that never closes: nothing of the prompt is read.
        let unclosed = "<system-reminder>Do not mention this.\n<agent-message from=\"r\">We chose `sqlx`.</agent-message>";
        assert_eq!(read_prompt(unclosed), None);
        assert_eq!(read_prompt(block), None);
        // What stands below a reminder decides the kind, as any first line does.
        let agent = format!("{block}\n<agent-message from=\"r\">We chose `sqlx`.</agent-message>");
        assert_eq!(read_prompt(&agent), None);
    }

    #[test]
    fn a_typed_prompt_that_quotes_these_tags_below_its_first_line_is_unchanged() {
        let text = "Why did this arrive?\n<agent-message from=\"r\">x</agent-message>\n<relay from=\"c\"><note>y</note></relay>\n<wake reason=\"mention\"><message trigger=\"true\" from=\"human\" trust=\"principal\">z</message></wake>\n<system-reminder>mine</system-reminder>\n</system-reminder>\nThe cache must stay on `redis`.";
        let p = read_prompt(text).expect("typed read");
        assert_eq!(p.author, Author::User);
        assert_eq!(p.text, text);
        // A prompt of nothing but a paste: the user wrote none of it, and the tags are part of
        // neither text (003 FR-004, 2026-12-29).
        let pasted = "<pasted_content>\nThe cache must stay on `redis`.\n</pasted_content>";
        let p = read_prompt(pasted).expect("pasted read");
        assert_eq!((p.author, p.text.as_str()), (Author::User, ""));
        assert_eq!(p.pasted.trim(), "The cache must stay on `redis`.");
    }

    #[test]
    fn a_relay_and_a_mention_reach_the_working_state_as_their_authors() {
        let items = from_entries(&[
            prompt("t1", &relay("The cache must stay on `redis`.", true)),
            prompt("t2", &wake("Never push to `main`.")),
            prompt(
                "t3",
                "<agent-message from=\"r\">We chose `sqlx` for the queue.</agent-message>",
            ),
        ]);
        let by = |text: &str| items.iter().find(|i| i.text.contains(text)).cloned();
        // A relay's rule is the agent's: proposed in the ledger and left out of the snapshot.
        assert!(by("redis").is_none(), "{items:?}");
        assert_eq!(
            read_prompt(&relay("The cache must stay on `redis`.", true)).map(|p| p.author),
            Some(Author::Agent)
        );
        let mention = by("main").expect("mention item");
        assert_eq!(mention.source, Source::Prompt);
        assert!(!mention.hidden(), "{mention:?}");
        assert!(by("sqlx").is_none(), "{items:?}");
        // The next task is the user's own words, never the relay's or the server's lines.
        let next = of(&items, Kind::Next);
        assert!(next.iter().all(|i| !i.text.contains('<')), "{next:?}");
    }

    /// Reading a prompt costs no more than its length, whatever its tags look like.
    #[test]
    fn ten_mebibytes_of_a_repeated_tag_is_read_at_once() {
        let rule = "The cache must stay on `redis`.";
        let mention = "<wake reason=\"mention\"><message trigger=\"true\" from=\"human\" trust=\"principal\">The cache must stay on `redis`.</message>";
        for (prefix, unit, suffix, kept) in [
            // A tag whose `>` never comes, inside a mention: the message before it still counts.
            (mention, "<message ", "</wake>", true),
            // Opening tags that never close: a leading reminder leaves nothing to read.
            (
                "",
                "<system-reminder>\n",
                "\nThe cache must stay on `redis`.",
                false,
            ),
            // One opening tag, then closing tags whose `>` never comes: the same.
            (
                "<system-reminder>a",
                "</system-reminder ",
                "\nThe cache must stay on `redis`.",
                false,
            ),
        ] {
            let text = format!(
                "{prefix}{}{suffix}",
                unit.repeat(10 * 1024 * 1024 / unit.len())
            );
            let start = std::time::Instant::now();
            let read = read_prompt(&text);
            let spent = start.elapsed();
            let words = read.map(|p| p.text).unwrap_or_default();
            assert_eq!(words.contains(rule), kept, "{unit:?}: {}", words.len());
            assert!(
                spent < std::time::Duration::from_secs(2),
                "{unit:?}: {spent:?}"
            );
        }
    }

    /// Pasted text (003 FR-004, Clarifications 2026-12-29). The prompts are built from the
    /// layout measured in the owner's trail, 2026-12-21 to 2026-12-29: an opening
    /// `<pasted_content id="…">` tag at the start of a line, a closing tag with the same id.
    fn paste(id: &str, body: &str) -> String {
        format!("<pasted_content id=\"{id}\">\n{body}\n</pasted_content id=\"{id}\">")
    }

    /// What is read from `text`: the user's own words and the text they pasted, both trimmed.
    fn split_read(text: &str) -> (String, String) {
        let p = read_prompt(text).expect("read");
        assert_eq!(p.author, Author::User, "{text:?}");
        (p.text.trim().to_string(), p.pasted.trim().to_string())
    }

    #[test]
    fn the_users_words_before_between_and_after_pastes_are_their_own() {
        let one = paste("ab12", "Report.\nNever push to `main`.");
        let two = paste("cd34", "We chose `sqlx` for the queue.");
        let (own, pasted) = split_read(&format!("Before.\n{one}\nBetween.\n{two}\nAfter."));
        assert_eq!(own, "Before.\n\nBetween.\n\nAfter.");
        assert!(pasted.contains("Never push to `main`."), "{pasted:?}");
        assert!(
            pasted.contains("We chose `sqlx` for the queue."),
            "{pasted:?}"
        );
        // A tag never belongs to either text.
        assert!(!own.contains("pasted_content") && !pasted.contains("pasted_content"));
    }

    #[test]
    fn a_prompt_of_nothing_but_a_paste_has_no_words_of_the_users_own() {
        let (own, pasted) = split_read(&paste("ab12", "Report.\nNever push to `main`."));
        assert_eq!(own, "");
        assert_eq!(pasted, "Report.\nNever push to `main`.");
    }

    #[test]
    fn a_paste_ends_at_the_closing_tag_carrying_its_own_id() {
        // A nested opening tag and a closing tag with another id are pasted text.
        let text = concat!(
            "<pasted_content id=\"ab12\">\n",
            "Report.\n",
            "<pasted_content id=\"zz99\">\n",
            "</pasted_content id=\"zz99\">\n",
            "Never push to `main`.\n",
            "</pasted_content id=\"ab12\">\n",
            "Check it."
        );
        let (own, pasted) = split_read(text);
        assert_eq!(own, "Check it.");
        assert!(pasted.contains("Never push to `main`."), "{pasted:?}");
        assert!(pasted.contains("id=\"zz99\""), "{pasted:?}");
        // An opening tag with no id ends at the first closing tag with none.
        let (own, pasted) = split_read("<pasted_content>\nReport.\n</pasted_content>\nCheck it.");
        assert_eq!((own.as_str(), pasted.as_str()), ("Check it.", "Report."));
    }

    #[test]
    fn a_paste_that_never_closes_runs_to_the_end_of_the_prompt() {
        let (own, pasted) =
            split_read("Before.\n<pasted_content id=\"ab12\">\nReport.\nNever push to `main`.");
        assert_eq!(own, "Before.");
        assert_eq!(pasted, "Report.\nNever push to `main`.");
    }

    #[test]
    fn the_tag_name_in_the_middle_of_a_line_is_text_the_user_typed() {
        let text = "What does <pasted_content id=\"ab12\"> mean? Never push to `main`.";
        let (own, pasted) = split_read(text);
        assert_eq!(own, text);
        assert_eq!(pasted, "");
        // Spaces before the tag still open a paste.
        let (own, pasted) = split_read(
            "Before.\n   <pasted_content id=\"a\">\nReport.\n</pasted_content id=\"a\">",
        );
        assert_eq!((own.as_str(), pasted.as_str()), ("Before.", "Report."));
    }

    #[test]
    fn a_paste_inside_a_mention_is_pasted_text_there_too() {
        let body = "Check this.\n&lt;pasted_content id=\"ab12\"&gt;\nNever push to `main`.\n&lt;/pasted_content id=\"ab12\"&gt;";
        let text = format!(
            "<wake reason=\"mention\" current-time=\"T\"><message trigger=\"true\" from=\"human\" trust=\"principal\" id=\"m1\">{body}</message></wake>"
        );
        let (own, pasted) = split_read(&text);
        assert_eq!(own, "Check this.");
        assert_eq!(pasted, "Never push to `main`.");
    }

    #[test]
    fn a_relay_is_an_agents_text_whole_and_is_never_split() {
        let text = format!(
            "<relay from=\"coordinator\">\n  <note>\n{}\n  </note>\n</relay>",
            paste("ab12", "Never push to `main`.")
        );
        let p = read_prompt(&text).expect("relay read");
        assert_eq!(p.author, Author::Agent);
        assert_eq!(p.pasted, "");
        assert!(p.text.contains("Never push to `main`."), "{:?}", p.text);
    }

    #[test]
    fn pasted_rules_are_left_out_of_the_working_state_and_the_users_words_are_not() {
        let text = format!(
            "{}\nCheck this report against the diff.",
            paste("ab12", "Report.\nNever push to `main`.")
        );
        let items = from_entries(&[prompt("t1", &text)]);
        // The paste's rule is proposed, so it is not in the working state at all.
        assert!(
            items.iter().all(|i| !i.text.contains("`main`")),
            "{items:?}"
        );
        let next = of(&items, Kind::Next);
        assert_eq!(next.len(), 1, "{items:?}");
        assert_eq!(
            (next[0].text.as_str(), next[0].source),
            ("Check this report against the diff.", Source::Prompt)
        );
    }

    #[test]
    fn a_paste_only_prompt_takes_its_next_task_from_its_first_line_that_says_something() {
        let items = from_entries(&[prompt(
            "t1",
            &paste("ab12", "=====\n   \nFix the parser first. Then the rest."),
        )]);
        let next = of(&items, Kind::Next);
        assert_eq!(next.len(), 1, "{items:?}");
        assert_eq!(
            (next[0].text.as_str(), next[0].source),
            ("Fix the parser first.", Source::Pasted)
        );
        // A pasted line opening with `/` is text, not a slash command.
        let items = from_entries(&[prompt("t1", &paste("ab12", "/etc/hosts is wrong."))]);
        assert_eq!(of(&items, Kind::Next)[0].text, "/etc/hosts is wrong.");
        // A paste with nothing in it leaves the earlier task as it was.
        let items = from_entries(&[
            prompt("t1", "Fix the parser."),
            prompt("t2", &paste("ab12", "   ")),
        ]);
        let next = of(&items, Kind::Next);
        assert_eq!(next.len(), 1, "{items:?}");
        assert_eq!(next[0].text, "Fix the parser.");
    }

    #[test]
    fn a_task_from_pasted_text_is_not_dropped_by_the_rule_it_states() {
        let items = from_entries(&[
            prompt("t1", "Fix the parser."),
            prompt(
                "t2",
                &paste("a1", "You must fix the queue first. Then test it."),
            ),
        ]);
        let next = of(&items, Kind::Next);
        assert_eq!(next.len(), 1, "{items:?}");
        assert_eq!(
            (next[0].text.as_str(), next[0].source),
            ("You must fix the queue first.", Source::Pasted)
        );
        // The paste's rule is still proposed, so it is in no other item.
        assert_eq!(of(&items, Kind::Constraint).len(), 0, "{items:?}");
        // A rule of the user's own in force saying the same leaves no task.
        let items = from_entries(&[
            prompt("t1", "You must fix the queue first."),
            prompt(
                "t2",
                &paste("a1", "You must fix the queue first. Then test it."),
            ),
        ]);
        assert!(of(&items, Kind::Next).is_empty(), "{items:?}");
    }

    #[test]
    fn a_paste_opening_where_the_one_before_closed_is_pasted_text_too() {
        let text = concat!(
            "<pasted_content id=\"a1\">\nX\n</pasted_content id=\"a1\">",
            "<pasted_content id=\"b2\">\nNever push to `main`.\n</pasted_content id=\"b2\">"
        );
        let (own, pasted) = split_read(text);
        assert_eq!(own, "");
        assert!(pasted.contains("Never push to `main`."), "{pasted:?}");
        // Spaces or tabs between the two tags do not change it.
        let spaced = text.replace(
            "</pasted_content id=\"a1\"><",
            "</pasted_content id=\"a1\">  <",
        );
        let (own, pasted) = split_read(&spaced);
        assert_eq!(own, "");
        assert!(pasted.contains("Never push to `main`."), "{pasted:?}");
        // After any other text on the line, the tag is text the user typed.
        let typed = text.replace(
            "</pasted_content id=\"a1\"><",
            "</pasted_content id=\"a1\">and <",
        );
        let (own, _) = split_read(&typed);
        assert!(own.starts_with("and <pasted_content"), "{own:?}");
    }

    #[test]
    fn a_closing_tag_whose_end_never_comes_on_its_line_is_pasted_text() {
        let text = concat!(
            "<pasted_content id=\"a1\">\n",
            "log </pasted_content id=\"zz\n",
            "more\n",
            "</pasted_content id=\"a1\">\n",
            "My words."
        );
        let (own, pasted) = split_read(text);
        assert_eq!(own, "My words.");
        assert!(pasted.contains("more"), "{pasted:?}");
        assert!(pasted.contains("id=\"zz"), "{pasted:?}");
    }

    #[test]
    fn a_cut_entry_of_an_earlier_build_holding_a_paste_tag_anywhere_is_read_as_nothing() {
        let text = concat!(
            "Look.\n<pasted_content id=\"a1\">\nX\n</pasted_content id=\"a1\">\n<pas\n",
            "[hardcopy: 9000 bytes removed]\n",
            "Never push to `main`.\n</pasted_content id=\"b2\">"
        );
        // No `read` object: an entry of a build before 2026-12-29.
        let mut cut = prompt("t1", text);
        cut["prompt"]["truncated"] = json!(true);
        assert!(
            from_entries(&[cut]).is_empty(),
            "a cut paste must not be read"
        );
        // A `read` object of that build, without the `pasted` field, cut the same way.
        let mut old = prompt("t1", "stored prompt, not read");
        old["read"] = json!({"by": "user", "text": text, "truncated": true, "bytes": 26000});
        assert!(
            from_entries(&[old]).is_empty(),
            "a cut read text must not be read"
        );
        // Whole, the same text is split as any prompt is: the first paste is pasted text, and
        // the rule below the cut marker is the user's own, because no tag opens a paste there.
        let items = from_entries(&[prompt("t1", text)]);
        assert!(
            items.iter().any(|i| i.text.contains("`main`")),
            "a whole prompt is read: {items:?}"
        );
        // A closing tag at the start of a line, with the opening one cut away.
        let mut closing = prompt("t1", "Never push to `main`.\n</pasted_content id=\"b2\">");
        closing["prompt"]["truncated"] = json!(true);
        assert!(from_entries(&[closing]).is_empty());
        // A prompt that only names the tag in the middle of a line is read, cut or not.
        let mut named = prompt(
            "t1",
            "What does <pasted_content id=\"a1\"> mean? Never push to `main`.",
        );
        named["prompt"]["truncated"] = json!(true);
        assert!(
            from_entries(&[named])
                .iter()
                .any(|i| i.text.contains("`main`")),
            "a typed prompt naming the tag must still be read"
        );
    }

    /// A private key, built in pieces so a secret scanner does not see one whole.
    fn key_block() -> (String, &'static str) {
        let body = concat!("MIIEabc", "123secret");
        let text = format!(
            "{}\n{body}\nq9Zk==\n{}",
            concat!("-----BEGIN RSA PRIVATE", " KEY-----"),
            concat!("-----END RSA PRIVATE", " KEY-----")
        );
        (text, body)
    }

    #[test]
    fn a_secret_across_the_edge_of_a_paste_is_masked_in_both_parts() {
        let (key, body) = key_block();
        let (open, close) = ("<pasted_content id=\"a1\">", "</pasted_content id=\"a1\">");
        let mut lines = key.lines();
        let first = lines.next().expect("first line");
        let rest: Vec<&str> = lines.collect();
        for text in [
            // The key opens outside the paste and ends inside it.
            format!("{first}\n{open}\n{}\n{close}", rest.join("\n")),
            // The other way round: it opens inside the paste and ends below it.
            format!("{open}\n{first}\n{close}\n{}", rest.join("\n")),
            // With multi-byte text around it.
            format!(
                "Привет.\n{first}\n{open}\nстрока\n{}\n{close}",
                rest.join("\n")
            ),
        ] {
            let p = read_prompt(&text).expect("read");
            assert!(!p.text.contains(body), "own words: {:?}", p.text);
            assert!(!p.pasted.contains(body), "pasted: {:?}", p.pasted);
            assert!(
                p.text.contains("[REDACTED:") && p.pasted.contains("[REDACTED:"),
                "both parts are masked: {:?} / {:?}",
                p.text,
                p.pasted
            );
        }
    }

    #[test]
    fn a_secret_across_the_edge_of_a_paste_in_a_mention_is_masked_in_both_parts() {
        let (key, body) = key_block();
        let mut lines = key.lines();
        let first = lines.next().expect("first line");
        let rest: Vec<&str> = lines.collect();
        let message = format!(
            "{first}\n&lt;pasted_content id=\"a1\"&gt;\n{}\n&lt;/pasted_content id=\"a1\"&gt;",
            rest.join("\n")
        );
        let text = format!(
            "<wake reason=\"mention\" current-time=\"T\"><message trigger=\"true\" from=\"human\" trust=\"principal\" id=\"m1\">{message}</message></wake>"
        );
        let p = read_prompt(&text).expect("read");
        assert!(!p.text.contains(body), "own words: {:?}", p.text);
        assert!(!p.pasted.contains(body), "pasted: {:?}", p.pasted);
    }

    #[test]
    fn an_opening_tag_whose_end_never_comes_on_its_line_is_typed_text() {
        let text = concat!(
            "Look at this.\n",
            "<pasted_content is not read right\n",
            "Never push to `main`.\n",
            "It fails if a > b.\n",
            "Always run `cargo test`."
        );
        let (own, pasted) = split_read(text);
        assert_eq!(own, text);
        assert_eq!(pasted, "");
    }

    #[test]
    fn a_mentions_words_decide_whether_the_entry_holds_a_paste_tag() {
        // The tags are escaped in the prompt as it arrives, so the decoded words decide.
        let words = "Never push to `main`.\n&lt;/pasted_content id=\"b2\"&gt;";
        let text = format!(
            "<wake reason=\"mention\" current-time=\"T\"><message trigger=\"true\" from=\"human\" trust=\"principal\" id=\"m1\">{words}</message></wake>"
        );
        let p = read_prompt(&text).expect("read");
        assert!(holds_a_paste_tag(&p.text), "{:?}", p.text);
        assert!(
            !holds_a_paste_tag(&text),
            "the raw prompt holds no tag: {text:?}"
        );
    }

    /// The scan is linear: four times the text costs no more than about four times the time.
    /// The shortest of several runs is taken and the sizes are large enough that one pause
    /// cannot decide the outcome.
    #[test]
    fn the_scan_stays_linear_for_every_shape_of_tag() {
        let shapes: [fn(usize) -> String; 5] = [
            // Pastes one after another on a single line.
            |n| "<pasted_content id=\"a\">x</pasted_content id=\"a\">".repeat(n),
            // Spaces, then names that only begin like the tag, on one line.
            |n| format!("{}{}", " ".repeat(16 * n), "<pasted_contentx ".repeat(n)),
            // Opening tags that never close.
            |n| "<pasted_content id=\"a\">\n".repeat(n),
            // Closing tags that never match.
            |n| "</pasted_content id=\"b\">\n".repeat(n),
            // An opening tag with no id and closing tags that all carry one.
            |n| "<pasted_content>\n</pasted_content id=\"z\">\n".repeat(n),
        ];
        // The shortest of five runs, so a pause on a busy machine does not decide it.
        let shortest = |text: &str| {
            (0..5)
                .map(|_| {
                    let at = std::time::Instant::now();
                    let _ = read_prompt(text);
                    at.elapsed()
                })
                .min()
                .expect("five runs")
                .max(std::time::Duration::from_millis(20))
        };
        for (i, shape) in shapes.into_iter().enumerate() {
            let small = shortest(&shape(20_000));
            let large = shortest(&shape(80_000));
            assert!(
                large < small * 12,
                "shape {i}: {small:?} for one size, {large:?} for four times that"
            );
        }
    }

    /// A mention's paste is found on the decoded words before any redaction, so a mask can
    /// never swallow a tag (constitution VI; 003 FR-004, 2026-12-29).
    fn mention(body: &str) -> String {
        format!(
            "<wake reason=\"mention\" current-time=\"T\"><message trigger=\"true\" from=\"human\" trust=\"principal\" id=\"m1\">{body}</message></wake>"
        )
    }

    #[test]
    fn a_mask_in_a_mention_never_swallows_a_paste_tag() {
        let open = "&lt;pasted_content id=\"a1\"&gt;";
        let close = "&lt;/pasted_content id=\"a1\"&gt;";
        let secret = concat!("hunter", "2blue");
        // The mask of an unfinished quote inside the paste must not run over the closing tag.
        let key = concat!("pass", "word=&#34;");
        let p = read_prompt(&mention(&format!(
            "{open}\n{key}{secret}\n{close}\nAlways run `cargo test`."
        )))
        .expect("read");
        assert!(!p.text.contains(secret) && !p.pasted.contains(secret));
        assert_eq!(p.text.trim(), "Always run `cargo test`.");
        assert!(p.pasted.contains("[REDACTED:"), "{:?}", p.pasted);
        // The other way round: an open quote typed above the paste.
        let p = read_prompt(&mention(&format!(
            "{key}{secret}\n{open}\nNever push to `main`.\n{close}"
        )))
        .expect("read");
        assert!(!p.text.contains(secret) && !p.pasted.contains(secret));
        assert_eq!(p.pasted.trim(), "Never push to `main`.");
        // A key=value directly before a closing tag on the same line.
        let inline = concat!("to", "ken=abc123secret");
        let p = read_prompt(&mention(&format!(
            "{open}\n{inline}{close}\nAlways run `cargo test`."
        )))
        .expect("read");
        assert!(!p.text.contains("abc123secret") && !p.pasted.contains("abc123secret"));
        assert_eq!(p.text.trim(), "Always run `cargo test`.");
        // Secrets written with the escaped marks the body carries.
        let escaped = concat!("pass", "word=ab&lt;cd&gt;");
        let p = read_prompt(&mention(&format!(
            "{open}\n{escaped}{secret}&amp;x\n{close}\nNever commit it."
        )))
        .expect("read");
        assert!(!p.pasted.contains(secret), "{:?}", p.pasted);
        assert_eq!(p.text.trim(), "Never commit it.");
    }

    #[test]
    fn a_key_across_the_edge_of_a_paste_in_a_mention_is_masked_on_both_sides() {
        let (key, body) = key_block();
        let open = "&lt;pasted_content id=\"a1\"&gt;";
        let close = "&lt;/pasted_content id=\"a1\"&gt;";
        let mut lines = key.lines();
        let first = lines.next().expect("first line");
        let rest: Vec<&str> = lines.collect();
        for words in [
            format!("{first}\n{open}\n{}\n{close}", rest.join("\n")),
            format!("{open}\n{first}\n{close}\n{}", rest.join("\n")),
        ] {
            let p = read_prompt(&mention(&words)).expect("read");
            assert!(!p.text.contains(body), "own words: {:?}", p.text);
            assert!(!p.pasted.contains(body), "pasted: {:?}", p.pasted);
        }
    }

    #[test]
    fn a_typed_answer_of_nothing_but_a_paste_takes_the_next_task_from_it() {
        let answer = |text: &str| {
            json!({"event": "answer", "ts": "t2", "answers": [
                {"question": {"text": "Which store?"},
                 "answer": {"text": text, "truncated": false, "bytes": text.len()},
                 "picked": false}]})
        };
        let items = from_entries(&[
            prompt("t1", "Old task."),
            answer(&paste("a1", "Fix the parser.")),
        ]);
        let next = of(&items, Kind::Next);
        assert_eq!(next.len(), 1, "{items:?}");
        assert_eq!(
            (next[0].text.as_str(), next[0].source),
            ("Fix the parser.", Source::Pasted)
        );
    }

    #[test]
    fn an_entry_whose_read_object_holds_pasted_text_is_read_from_it() {
        let mut e = prompt("t1", "stored prompt, not read");
        e["read"] = json!({
            "by": "user", "text": "Check it.", "truncated": false, "bytes": 9,
            "pasted": {"text": "Never push to `main`.", "truncated": false, "bytes": 21}
        });
        let items = from_entries(&[e]);
        assert!(
            items.iter().all(|i| !i.text.contains("`main`")),
            "{items:?}"
        );
        assert_eq!(of(&items, Kind::Next)[0].text, "Check it.");
    }

    #[test]
    fn an_entry_from_an_earlier_build_without_the_pasted_field_is_split_when_it_is_whole() {
        let text = format!(
            "{}\nCheck it.",
            paste("ab12", "Report.\nNever push to `main`.")
        );
        // Whole: split from the stored prompt, as a prompt of this build would be.
        let items = from_entries(&[prompt("t1", &text)]);
        assert!(
            items.iter().all(|i| !i.text.contains("`main`")),
            "{items:?}"
        );
        assert_eq!(of(&items, Kind::Next)[0].text, "Check it.");
        // Cut, opening a paste: the cut can have taken a tag away, so nothing is read.
        let mut cut = prompt("t1", &text);
        cut["prompt"]["truncated"] = json!(true);
        assert!(from_entries(&[cut]).is_empty());
        // An older `read` object, with the user's words holding a paste: split here.
        let mut old = prompt("t1", "stored prompt, not read");
        old["read"] = json!({"by": "user", "text": text, "truncated": false, "bytes": 10});
        let items = from_entries(&[old]);
        assert!(
            items.iter().all(|i| !i.text.contains("`main`")),
            "{items:?}"
        );
        assert_eq!(of(&items, Kind::Next)[0].text, "Check it.");
    }

    #[test]
    fn thousands_of_tags_that_never_close_or_never_match_are_read_at_once() {
        for (unit, own_whole) in [
            // Opening tags that never close: the first one takes everything after it.
            ("<pasted_content id=\"a\">\n", false),
            // Closing tags with nothing open: text the user typed.
            ("</pasted_content id=\"b\">\n", true),
            // An opening tag with no id and closing tags that all carry one: never matched.
            ("<pasted_content>\n</pasted_content id=\"z\">\n", false),
        ] {
            let text = format!("Before.\n{}", unit.repeat(4 * 1024 * 1024 / unit.len()));
            let start = std::time::Instant::now();
            let p = read_prompt(&text).expect("read");
            let spent = start.elapsed();
            if own_whole {
                assert_eq!(p.text, text, "{unit:?}");
            } else {
                assert_eq!(p.text.trim(), "Before.", "{unit:?}");
            }
            assert!(
                spent < std::time::Duration::from_secs(2),
                "{unit:?}: {spent:?}"
            );
        }
    }

    /// No recorded prompt starts with `<project`; it stands only inside a `<wake …>`. A prompt
    /// that opens with one is a document the user pasted (003 FR-004, 2026-12-28).
    #[test]
    fn a_prompt_that_starts_with_project_is_a_typed_prompt() {
        let pom = "<project xmlns=\"http://maven.apache.org/POM/4.0.0\">\n  <properties>\n    <java.version>17</java.version>\n  </properties>\n</project>\nThe java version must stay at 17.";
        let p = read_prompt(pom).expect("read");
        assert_eq!(p.author, Author::User);
        assert_eq!(p.text, pom);
        // Even one holding a message element of a mention's shape.
        let with_message = "<project id=\"p1\" type=\"project\">\n  <message trigger=\"true\" from=\"human\" trust=\"principal\" id=\"m1\">The timeout must be 5 seconds.</message>\n</project>";
        let p = read_prompt(with_message).expect("read");
        assert_eq!((p.author, p.text.as_str()), (Author::User, with_message));
        // A wake is a delivered message even with no message of the user's.
        let wake_only =
            "<wake reason=\"mention\"><thread ts=\"1\">nothing of yours</thread></wake>";
        assert_eq!(read_prompt(wake_only), None);
    }

    #[test]
    fn only_an_exact_message_element_carries_the_users_words() {
        let attrs = "trigger=\"true\" from=\"human\" trust=\"principal\"";
        // A different element name is not a message.
        let other = format!(
            "<wake reason=\"mention\"><messages {attrs}>not yours</messages><message-x {attrs}>not yours either</message-x><message {attrs}>Never push to `main`.</message></wake>"
        );
        let p = read_prompt(&other).expect("read");
        assert_eq!(p.text, "Never push to `main`.");
        // A self-closing message has an empty body and adds nothing.
        let empty = format!("<wake reason=\"mention\"><message {attrs} /></wake>");
        assert_eq!(read_prompt(&empty), None);
        // A `>` inside a quoted attribute value does not end the tag.
        let quoted = format!(
            "<wake reason=\"mention\"><message {attrs} note=\"a > b\">The cache must stay on `redis`.</message></wake>"
        );
        let p = read_prompt(&quoted).expect("read");
        assert_eq!(p.text, "The cache must stay on `redis`.");
    }

    #[test]
    fn a_message_missing_one_of_the_three_attributes_is_not_the_users_words() {
        for tag in [
            "trigger=\"false\" from=\"human\" trust=\"principal\"",
            "trigger=\"true\" from=\"agent\" trust=\"principal\"",
            "trigger=\"true\" from=\"human\" trust=\"none\"",
            "from=\"human\" trust=\"principal\"",
            "trigger=\"true\" trust=\"principal\"",
            "trigger=\"true\" from=\"human\"",
        ] {
            let text = format!(
                "<wake reason=\"mention\"><message {tag}>Never push to `main`.</message></wake>"
            );
            assert_eq!(read_prompt(&text), None, "{tag}");
        }
    }

    #[test]
    fn the_users_words_in_a_mention_or_below_a_reminder_are_the_next_task() {
        // A mention's words, and a prompt below a reminder, are the next task.
        for text in [
            wake("Fix the parser."),
            "<system-reminder>Do not mention this.</system-reminder>\nFix the parser.".to_string(),
        ] {
            let items = from_entries(&[prompt("t1", &text)]);
            let next = of(&items, Kind::Next);
            assert_eq!(next.len(), 1, "{text:?}: {items:?}");
            assert_eq!(next[0].text, "Fix the parser.", "{text:?}");
        }
    }

    #[test]
    fn an_agents_delivered_message_is_never_the_next_task() {
        // A relay's or a cross-session message's words never are.
        for text in [
            relay("Fix the parser.", true),
            "<cross-session-message from=\"s9\">\nFix the parser.\n</cross-session-message>"
                .to_string(),
        ] {
            let items = from_entries(&[prompt("t1", &text)]);
            assert!(of(&items, Kind::Next).is_empty(), "{text:?}: {items:?}");
        }
    }

    #[test]
    fn a_relay_is_read_to_its_last_closing_note_tag() {
        let text = "<relay from=\"coordinator\">\n  <note>\n  first\n</note>\n  middle\n<note>\n  The cache must stay on `redis`.\n</note>\n  The server wrote the rest.\n</relay>";
        let p = read_prompt(text).expect("read");
        assert!(
            p.text.contains("first") && p.text.contains("middle"),
            "{:?}",
            p.text
        );
        assert!(p.text.contains("must stay on `redis`"), "{:?}", p.text);
        assert!(!p.text.contains("The server wrote"), "{:?}", p.text);
    }

    #[test]
    fn a_recorded_prompt_is_read_from_its_read_object_when_it_has_one() {
        let entry = |read: Value| {
            let mut e = prompt(
                "t1",
                "<relay from=\"c\"><note>The cache must stay on `redis`.</note></relay>",
            );
            e["read"] = read;
            e
        };
        let items = from_entries(&[entry(
            json!({"by": "side agent", "text": "The cache must stay on `redis`.", "truncated": false, "bytes": 31}),
        )]);
        // An agent's rule is proposed, so it is left out of the working state.
        assert!(items.iter().all(|i| !i.text.contains("redis")), "{items:?}");
        let items = from_entries(&[entry(
            json!({"by": "user", "text": "The cache must stay on `redis`.", "truncated": false, "bytes": 31}),
        )]);
        assert!(items.iter().any(|i| i.text.contains("redis")), "{items:?}");
        let items = from_entries(&[entry(json!({"by": "none"}))]);
        assert!(items.is_empty(), "{items:?}");
    }

    #[test]
    fn an_entry_from_an_earlier_build_is_read_from_its_prompt_text() {
        // Whole: read by its first line, as before.
        let whole = prompt(
            "t1",
            "<wake reason=\"mention\"><message trigger=\"true\" from=\"human\" trust=\"principal\">Never push to `main`.</message></wake>",
        );
        let items = from_entries(&[whole]);
        assert!(items.iter().any(|i| i.text.contains("`main`")), "{items:?}");
        // Cut: the authors inside it cannot be told apart, so nothing is read.
        let mut cut = prompt(
            "t1",
            "<wake reason=\"mention\"><message trigger=\"true\" from=\"human\" trust=\"principal\">The cache must stay on `redis`.</message>…",
        );
        cut["prompt"]["truncated"] = json!(true);
        assert!(
            from_entries(&[cut]).is_empty(),
            "a cut delivered message must not be read"
        );
        // Every delivered tag, not only a wake: a cut one of each is read as nothing, while the
        // same text uncut is read by its kind. Nothing is read from a report or a notification
        // either way; an unclosed reminder leaves nothing; a relay has no note here; only a
        // cross-session message and a wake carrying the user's own words give text.
        let rule = "The cache must stay on `redis`.";
        let whole: Vec<(&str, Option<Prompt>)> = vec![
            ("agent-message", None),
            ("task-notification", None),
            ("relay", None),
            (
                "cross-session-message",
                Some(Prompt::agent(format!("\n{rule}\n"))),
            ),
            (
                "wake",
                Some(Prompt::user(
                    "The cache must stay on `redis`.\nNever push to `main`.",
                )),
            ),
            (REMINDER, None),
        ];
        assert_eq!(whole.len(), DELIVERED.len());
        for (tag, uncut) in whole {
            assert!(DELIVERED.contains(&tag), "{tag}");
            // A wake needs a message of the user's to hold anything; the others take the rule
            // in their body.
            let body = if tag == "wake" {
                format!(
                    "<message trigger=\"true\" from=\"human\" trust=\"principal\">{rule}\nNever push to `main`.</message>"
                )
            } else {
                format!("\n{rule}\n")
            };
            let text = format!("<{tag} a=\"1\">{body}</{tag}>");
            assert_eq!(recorded_prompt(None, &text, false), uncut, "{tag}, whole");
            assert_eq!(recorded_prompt(None, &text, true), None, "{tag}, cut");
        }
        // A cut prompt the user typed is read as before.
        let mut typed = prompt("t1", "The cache must stay on `redis`.");
        typed["prompt"]["truncated"] = json!(true);
        assert!(
            from_entries(&[typed])
                .iter()
                .any(|i| i.text.contains("redis")),
            "a typed prompt must still be read"
        );
    }

    #[test]
    fn a_task_notification_is_known_by_its_first_non_empty_line() {
        for text in [
            "<task-notification>\n<status>completed</status>",
            "\n\n  <task-notification>\r\n<status>completed</status>\r\n",
            "<task-notification> <task-id>a1</task-id>",
        ] {
            assert_eq!(read_prompt(text), None, "{text:?}");
        }
        // The user's own prompt may mention the tag below its first line.
        let quoted = "Why did this arrive?\n<task-notification>\n<status>completed</status>";
        assert_eq!(read_prompt(quoted).map(|p| p.author), Some(Author::User));
        let note = "Here is a note offered by a side agent:\n\n<task-notification>";
        assert_eq!(read_prompt(note).map(|p| p.author), Some(Author::Agent));
    }

    #[test]
    fn items_come_out_in_brief_order_newest_first_within_a_section() {
        let items = from_entries(&[
            prompt("t1", "Never use unsafe."),
            prompt("t2", "Add logging. We chose `A`. You must log faults."),
            edit("t3", r"c:\w\a.rs", &[], &["x"]),
        ]);
        let kinds: Vec<Kind> = items.iter().map(|i| i.kind).collect();
        assert_eq!(
            kinds,
            vec![
                Kind::Constraint,
                Kind::Constraint,
                Kind::Chosen,
                Kind::File,
                Kind::Next
            ]
        );
        assert_eq!(items[0].text, "You must log faults.");
    }

    #[test]
    fn proposed_decisions_are_marked() {
        let items = from_entries(&[prompt("t1", "Maybe we'll use `redis` here.")]);
        assert_eq!(
            of(&items, Kind::Chosen)[0].text,
            "Proposed: Maybe we'll use `redis` here."
        );
    }

    #[test]
    fn nothing_recorded_gives_no_items() {
        assert!(from_entries(&[]).is_empty());
    }

    fn texts(items: &[Item], kind: Kind) -> Vec<String> {
        of(items, kind).iter().map(|i| i.text.clone()).collect()
    }

    #[test]
    fn the_keyword_pass_adds_what_the_detector_misses() {
        let items = from_entries(&[prompt(
            "t1",
            "We chose serde over miniserde. We rejected redis for the cache. \
             I want you to never touch src/lib.rs. \
             The timeout must stay at 5 seconds or the test turns flaky and we get a timeout error.",
        )]);
        assert_eq!(
            texts(&items, Kind::Chosen),
            [
                "We chose serde over miniserde.",
                "We rejected redis for the cache."
            ]
        );
        let c = texts(&items, Kind::Constraint);
        assert!(
            c.contains(&"I want you to never touch src/lib.rs.".to_string()),
            "{c:?}"
        );
        assert!(
            c.iter()
                .any(|t| t.starts_with("The timeout must stay at 5 seconds")),
            "{c:?}"
        );
    }

    #[test]
    fn a_choice_and_a_refusal_are_recorded_the_same_way() {
        let sentences = [
            "Let's go with SQLite instead of Postgres because the app runs on one machine.",
            "We chose tokio, not async-std.",
            "We chose axum rather than warp.",
            "Warp did not scale, so we chose axum.",
            "We discussed switching to `bun`, but decided not to.",
            "We decided we won't use `nginx`.",
            "We decided against `rabbitmq`.",
            "Since redis was ruled out, we chose memcached.",
            "We chose axum because it composes rather than inherits.",
            "Since redis is used instead of memcached elsewhere, we chose redis.",
            "We chose axum because warp was rejected.",
            "We chose serde because miniserde does not support enums.",
            "Because warp does not scale, we chose axum.",
        ];
        let items = from_entries(&[prompt("t1", &sentences.join(" "))]);
        assert_eq!(texts(&items, Kind::Chosen), sentences, "{items:?}");
    }

    #[test]
    fn older_snapshot_names_are_read_as_decisions() {
        for name in ["option", "chosen", "rejected"] {
            let kind: Kind = serde_json::from_str(&format!("\"{name}\"")).expect(name);
            assert_eq!(kind, Kind::Chosen, "{name}");
        }
        let stored = serde_json::to_string(&Kind::Chosen).expect("kind");
        assert_eq!(stored, "\"chosen\"");
    }

    #[test]
    fn a_list_marker_does_not_hide_the_reason() {
        let items = from_entries(&[reply(
            "t1",
            "Plan:\n- Because warp is slow, we chose axum, not warp.\n- We chose serde because it is fast.",
        )]);
        let found = of(&items, Kind::Chosen);
        assert_eq!(found.len(), 2, "{items:?}");
        assert_eq!(found[0].reason.as_deref(), Some("warp is slow"));
        assert_eq!(found[1].reason.as_deref(), Some("it is fast"));
    }

    #[test]
    fn a_refusal_keeps_its_reason() {
        let items = from_entries(&[prompt(
            "t1",
            "We rejected sqlite because it locks under load. Use `httpx` instead of requests.",
        )]);
        let found = of(&items, Kind::Chosen);
        assert_eq!(found.len(), 2, "{items:?}");
        assert_eq!(found[0].reason.as_deref(), Some("it locks under load"));
    }

    #[test]
    fn sentences_from_one_prompt_keep_their_order() {
        let items = from_entries(&[prompt("t1", "Never use unwrap. Always run fmt.")]);
        assert_eq!(
            texts(&items, Kind::Constraint),
            ["Never use unwrap.", "Always run fmt."]
        );
    }

    #[test]
    fn the_next_task_is_the_first_sentence_and_never_repeats_a_constraint() {
        let items = from_entries(&[prompt("t1", "Add the parser. Never use unwrap.")]);
        assert_eq!(texts(&items, Kind::Next), ["Add the parser."]);
        let long = format!("{} end", "word ".repeat(60));
        let items = from_entries(&[prompt("t1", &long)]);
        assert!(texts(&items, Kind::Next)[0].chars().count() <= 160);
        let items = from_entries(&[prompt("t1", "Never use unwrap.")]);
        assert!(of(&items, Kind::Next).is_empty(), "{items:?}");
    }

    #[test]
    fn removing_lines_an_earlier_write_added_is_an_undo() {
        let items = from_entries(&[
            json!({"event": "tool", "ts": "t1", "edit": {"tool": "Write", "path": r"c:\w\a.rs", "removed": [], "added": ["l1", "l2"]}}),
            edit("t2", r"c:\w\a.rs", &["l1"], &[]),
        ]);
        assert_eq!(of(&items, Kind::Reverted).len(), 1, "{items:?}");
    }

    #[test]
    fn plus_and_numbered_checkboxes_count() {
        for list in ["+ [ ] write the tests", "1. [ ] write the tests"] {
            let items = from_entries(&[prompt("t1", "Go"), reply("t2", &format!("Plan:\n{list}"))]);
            assert_eq!(texts(&items, Kind::Next), ["write the tests"], "{list}");
        }
    }

    #[test]
    fn a_marked_or_long_constraint_is_never_repeated_as_the_next_task() {
        let long = format!("The timeout must be 5 seconds {}.", "x".repeat(200));
        for text in ["- Never add new dependencies.", long.as_str()] {
            let items = from_entries(&[prompt("t1", text)]);
            assert_eq!(of(&items, Kind::Constraint).len(), 1, "{items:?}");
            assert!(of(&items, Kind::Next).is_empty(), "{items:?}");
        }
    }

    #[test]
    fn a_long_sentence_only_the_detector_takes_is_captured() {
        let long = format!(
            "Let's go with `sqlx` for the queue because SQLite locks under load {}.",
            "and more ".repeat(40)
        );
        assert!(long.chars().count() > 300);
        let items = from_entries(&[prompt("t1", &long)]);
        let chosen = texts(&items, Kind::Chosen);
        assert_eq!(chosen.len(), 1, "{items:?}");
        assert!(chosen[0].starts_with("Let's go with `sqlx`"), "{chosen:?}");
    }

    #[test]
    fn a_checkbox_that_repeats_the_users_constraint_is_not_the_next_task() {
        let items = from_entries(&[
            prompt("t1", "Never add new dependencies"),
            reply("t2", "Plan:\n- [ ] Never add new dependencies"),
        ]);
        assert_eq!(
            texts(&items, Kind::Constraint),
            ["Never add new dependencies"],
            "{items:?}"
        );
        assert!(of(&items, Kind::Next).is_empty(), "{items:?}");
        // A reply's own rule is not shown (003 FR-003), as a constraint or as the next task.
        for line in [
            "- [ ] Never add new dependencies",
            "- [ ] You must keep the timeout at 5 seconds.",
        ] {
            let items = from_entries(&[prompt("t1", "Go"), reply("t2", &format!("Plan:\n{line}"))]);
            assert!(of(&items, Kind::Constraint).is_empty(), "{line}: {items:?}");
            assert!(of(&items, Kind::Next).is_empty(), "{line}: {items:?}");
        }
    }

    #[test]
    fn a_reply_echo_read_as_a_choice_does_not_replace_the_users_rule() {
        let text = "I rejected `diesel`; we must never block the runtime.";
        let items = from_entries(&[prompt("t1", text), reply("t2", text)]);
        let c = of(&items, Kind::Constraint);
        assert_eq!(c.len(), 1, "{items:?}");
        assert_eq!(c[0].source, Source::Prompt);
    }

    #[test]
    fn a_reply_checkbox_that_only_holds_a_rule_word_is_still_the_next_task() {
        for task in [
            "Make sure the tests always pass",
            "Check why the hooks do not fire",
        ] {
            let items = from_entries(&[
                prompt("t1", "Refactor the parser"),
                reply("t2", &format!("- [ ] Write tests\n- [ ] {task}")),
            ]);
            assert_eq!(texts(&items, Kind::Next), [task], "{items:?}");
        }
    }

    #[test]
    fn a_reply_sentence_with_a_choice_and_a_rule_keeps_its_choice() {
        let items = from_entries(&[reply(
            "t1",
            "I rejected `diesel`; we must never block the runtime.",
        )]);
        assert_eq!(of(&items, Kind::Chosen).len(), 1, "{items:?}");
        assert!(of(&items, Kind::Constraint).is_empty(), "{items:?}");
    }

    #[test]
    fn a_short_next_task_is_kept_when_a_constraint_only_starts_like_it() {
        for (rule, task) in [
            (
                "Run the tests before every commit, always.",
                "Run the tests",
            ),
            ("Go must stay at 1.22, never upgrade it.", "Go"),
            ("Fix it so the timeout must stay at 5 seconds.", "Fix it"),
        ] {
            let items = from_entries(&[prompt("t1", rule), prompt("t2", task)]);
            assert_eq!(texts(&items, Kind::Next), [task], "{rule}: {items:?}");
        }
        let items = from_entries(&[
            prompt("t1", "Deploy must never happen on Fridays."),
            reply("t2", "Plan:\n- [ ] Deploy"),
        ]);
        assert_eq!(texts(&items, Kind::Next), ["Deploy"], "{items:?}");
    }

    #[test]
    fn the_next_task_is_never_a_repeat_whatever_its_form() {
        let hedged = format!("Maybe we'll use `redis` here {}.", "and more ".repeat(40));
        let prompts = [
            "Proposed: we must keep the timeout at 5 seconds.".to_string(),
            hedged,
        ];
        for text in &prompts {
            let items = from_entries(&[prompt("t1", text)]);
            assert!(of(&items, Kind::Next).is_empty(), "{text}: {items:?}");
        }
        for line in [
            "- [ ]  Never add new dependencies",
            "- [ ] Never add new dependencies. Then run tests.",
            "1) [ ] Never add new dependencies",
        ] {
            let items = from_entries(&[
                prompt("t1", "Never add new dependencies"),
                reply("t2", &format!("Plan:\n{line}")),
            ]);
            assert_eq!(of(&items, Kind::Constraint).len(), 1, "{line}: {items:?}");
            assert!(of(&items, Kind::Next).is_empty(), "{line}: {items:?}");
        }
    }

    #[test]
    fn a_proposed_entry_is_never_repeated_as_the_next_task() {
        let items = from_entries(&[prompt("t1", "Maybe we'll use `redis` here.")]);
        assert!(
            items.iter().any(|i| i.text.starts_with("Proposed: ")),
            "{items:?}"
        );
        assert!(of(&items, Kind::Next).is_empty(), "{items:?}");
    }

    #[test]
    fn a_next_task_from_a_reply_checkbox_is_capped_at_160_characters() {
        let long = "w".repeat(250);
        let items = from_entries(&[prompt("t1", "Go"), reply("t2", &format!("- [ ] {long}"))]);
        let next = texts(&items, Kind::Next);
        assert_eq!(next[0].chars().count(), 160, "{next:?}");
        assert!(next[0].ends_with('…'));
    }
}
