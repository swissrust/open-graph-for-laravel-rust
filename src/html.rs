//! Just enough of an HTML reader to find the tags of a page's head, however carelessly the
//! page was written.

/// A start tag: its name in lower case, and its attributes.
pub(crate) struct Tag<'a> {
    pub(crate) name: String,
    attributes: Vec<(String, &'a str)>,
}

impl Tag<'_> {
    /// An attribute's value with its entities decoded, or `None` when the tag has no such
    /// attribute.
    pub(crate) fn attribute(&self, name: &str) -> Option<String> {
        self.attributes
            .iter()
            .find(|(attribute, _)| attribute == name)
            .map(|(_, value)| decoded(value))
    }
}

/// What the reader finds in a head.
pub(crate) enum Node<'a> {
    Tag(Tag<'a>),
    /// The text of the page's `<title>`.
    Title(String),
}

/// The tags and the title of the page's head. Reading stops where the body starts.
pub(crate) fn head_of(html: &str) -> Vec<Node<'_>> {
    let mut nodes = Vec::new();
    let mut rest = html;

    while let Some(start) = rest.find('<') {
        rest = &rest[start + 1..];

        if let Some(comment) = rest.strip_prefix("!--") {
            rest = comment.find("-->").map_or("", |end| &comment[end + 3..]);
            continue;
        }

        let Some(end) = end_of_tag(rest) else { break };
        let (inside, after) = (&rest[..end], &rest[end + 1..]);
        rest = after;

        let name: String = inside
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '/')
            .collect::<String>()
            .to_ascii_lowercase();

        match name.as_str() {
            "/head" | "body" => break,
            "title" => {
                let end = find_ignoring_case(rest, "</title").unwrap_or(rest.len());
                nodes.push(Node::Title(collapsed(&decoded(&rest[..end]))));
                rest = &rest[end..];
            }
            // What is inside of these isn't markup, and may hold a `<` of its own.
            "script" | "style" | "noscript" => {
                let closing = format!("</{name}");
                rest = find_ignoring_case(rest, &closing).map_or("", |end| &rest[end..]);
            }
            "meta" | "link" => nodes.push(Node::Tag(Tag {
                attributes: attributes_of(&inside[name.len()..]),
                name,
            })),
            _ => {}
        }
    }

    nodes
}

/// Where the tag that starts here ends: at the first `>` that isn't inside a quoted value.
fn end_of_tag(text: &str) -> Option<usize> {
    let mut quote = None;

    for (at, character) in text.char_indices() {
        match (quote, character) {
            (None, '>') => return Some(at),
            (None, '"' | '\'') => quote = Some(character),
            (Some(open), close) if open == close => quote = None,
            _ => {}
        }
    }

    None
}

fn attributes_of(mut text: &str) -> Vec<(String, &str)> {
    let mut attributes = Vec::new();

    loop {
        text = text
            .trim_start_matches(|character: char| character.is_whitespace() || character == '/');
        if text.is_empty() {
            return attributes;
        }

        let name_end = text
            .find(|character: char| character.is_whitespace() || character == '=')
            .unwrap_or(text.len());
        let name = text[..name_end].to_ascii_lowercase();
        text = text[name_end..].trim_start();

        let value = match text.strip_prefix('=') {
            None => "",
            Some(after) => {
                let after = after.trim_start();
                let (value, rest) = match after.chars().next() {
                    Some(quote @ ('"' | '\'')) => {
                        let inner = &after[1..];
                        let end = inner.find(quote).unwrap_or(inner.len());
                        (&inner[..end], inner.get(end + 1..).unwrap_or(""))
                    }
                    _ => {
                        let end = after.find(char::is_whitespace).unwrap_or(after.len());
                        (&after[..end], &after[end..])
                    }
                };
                text = rest;
                value
            }
        };

        if !name.is_empty() {
            attributes.push((name, value));
        }
    }
}

fn find_ignoring_case(text: &str, needle: &str) -> Option<usize> {
    let (text, needle) = (text.as_bytes(), needle.as_bytes());

    text.windows(needle.len())
        .position(|window| window.eq_ignore_ascii_case(needle))
}

fn collapsed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The text with its character references replaced: the named ones pages use in titles, and
/// every numeric one.
fn decoded(text: &str) -> String {
    let mut decoded = String::with_capacity(text.len());
    let mut rest = text;

    while let Some(start) = rest.find('&') {
        decoded.push_str(&rest[..start]);
        rest = &rest[start..];

        let reference = rest[1..]
            .find(';')
            .filter(|end| *end <= 10)
            .map(|end| &rest[1..=end]);
        match reference.and_then(character_of) {
            Some(character) => {
                decoded.push(character);
                rest = &rest[reference.map_or(0, str::len) + 2..];
            }
            None => {
                decoded.push('&');
                rest = &rest[1..];
            }
        }
    }
    decoded.push_str(rest);

    decoded
}

fn character_of(reference: &str) -> Option<char> {
    if let Some(number) = reference.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };

        return char::from_u32(code);
    }

    Some(match reference {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        "laquo" => '«',
        "raquo" => '»',
        "copy" => '©',
        "reg" => '®',
        "trade" => '™',
        "auml" => 'ä',
        "ouml" => 'ö',
        "uuml" => 'ü',
        "Auml" => 'Ä',
        "Ouml" => 'Ö',
        "Uuml" => 'Ü',
        "szlig" => 'ß',
        "eacute" => 'é',
        "egrave" => 'è',
        "agrave" => 'à',
        "ccedil" => 'ç',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn character_references_are_decoded_and_stray_ampersands_kept() {
        assert_eq!(
            decoded("Tom &amp; Jerry &#8211; caf&eacute; &#x1F600;"),
            "Tom & Jerry – café 😀"
        );
        assert_eq!(decoded("R&D &unknown; a & b &"), "R&D &unknown; a & b &");
    }

    #[test]
    fn attributes_are_read_however_they_are_quoted() {
        let nodes = head_of(r#"<META Property=og:title content='A "quoted" > title' data-x />"#);
        let Some(Node::Tag(tag)) = nodes.first() else {
            panic!("a tag is found");
        };

        assert_eq!(tag.name, "meta");
        assert_eq!(tag.attribute("property").as_deref(), Some("og:title"));
        assert_eq!(
            tag.attribute("content").as_deref(),
            Some(r#"A "quoted" > title"#)
        );
        assert_eq!(tag.attribute("data-x").as_deref(), Some(""));
        assert_eq!(tag.attribute("missing"), None);
    }

    #[test]
    fn scripts_comments_and_the_body_are_not_read() {
        let nodes = head_of(
            r#"<head>
                <!-- <meta property="og:title" content="In a comment"> -->
                <script>if (a < b) document.write('<meta property="og:title" content="In a script">')</script>
                <title>
                    The   real &amp; only title
                </title>
            </head>
            <body><meta property="og:title" content="In the body"></body>"#,
        );

        assert_eq!(nodes.len(), 1);
        assert!(matches!(&nodes[0], Node::Title(title) if title == "The real & only title"));
    }
}
