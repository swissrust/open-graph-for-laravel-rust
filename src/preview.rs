use std::collections::BTreeMap;

use laravel::http::client::reqwest::Url;
use serde::{Deserialize, Serialize};

use crate::html::{Node, head_of};

/// What a page says about itself, to show where someone links to it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preview {
    /// The page's address: the one it declares as canonical, or else the one it was read from.
    pub url: String,
    /// The page's title.
    pub title: Option<String>,
    /// A sentence or two about the page.
    pub description: Option<String>,
    /// The address of the image that stands for the page.
    pub image: Option<String>,
    /// What the image shows, for people who can't see it.
    pub image_alt: Option<String>,
    /// The name of the site the page belongs to, such as `GitHub`.
    pub site_name: Option<String>,
    /// What the page is, such as `website`, `article`, or `video.movie`.
    pub kind: Option<String>,
    /// The page's language and region, such as `de_CH`.
    pub locale: Option<String>,
    /// The address of the site's icon.
    pub favicon: Option<String>,
    /// Every `og:`, `twitter:`, and `article:` property the page declares, by its name, for the
    /// ones that have no field here, such as `og:video` or `article:published_time`.
    pub properties: BTreeMap<String, String>,
}

impl Preview {
    /// Whether the page said nothing a preview could show.
    pub fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none() && self.image.is_none()
    }
}

/// Reads a page's preview from its HTML. `url` is the address the HTML came from, which relative
/// addresses in it are resolved against.
///
/// The page's Open Graph properties are used first, then its Twitter Card properties, then what
/// every page has: its `<title>` and its description.
///
/// ```
/// let preview = open_graph::parse(
///     r#"<head>
///         <meta property="og:title" content="Laravel for Rust">
///         <meta property="og:image" content="/images/card.png">
///     </head>"#,
///     "https://example.com/blog/post",
/// );
///
/// assert_eq!(preview.title.as_deref(), Some("Laravel for Rust"));
/// assert_eq!(preview.image.as_deref(), Some("https://example.com/images/card.png"));
/// ```
pub fn parse(html: &str, url: &str) -> Preview {
    let mut properties = BTreeMap::new();
    let mut named = BTreeMap::new();
    let mut title = None;
    let mut icon = None;
    let mut canonical = None;

    for node in head_of(html) {
        match node {
            Node::Title(text) => {
                title.get_or_insert(text);
            }
            Node::Tag(tag) if tag.name == "meta" => {
                let Some(content) = tag
                    .attribute("content")
                    .map(|content| content.trim().to_owned())
                else {
                    continue;
                };
                // Pages mix up `property` and `name`, so both are read for both kinds.
                let Some(key) = tag.attribute("property").or_else(|| tag.attribute("name")) else {
                    continue;
                };
                let key = key.trim().to_ascii_lowercase();
                if content.is_empty() {
                    continue;
                }

                if ["og:", "twitter:", "article:"]
                    .iter()
                    .any(|prefix| key.starts_with(prefix))
                {
                    // A page may declare several images; the first one is its main one.
                    properties.entry(key).or_insert(content);
                } else {
                    named.entry(key).or_insert(content);
                }
            }
            Node::Tag(tag) => {
                let relation = tag
                    .attribute("rel")
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let relations: Vec<&str> = relation.split_whitespace().collect();
                let Some(target) = tag
                    .attribute("href")
                    .filter(|target| !target.trim().is_empty())
                else {
                    continue;
                };

                if relations.contains(&"icon") {
                    icon.get_or_insert(target);
                } else if relations.contains(&"canonical") {
                    canonical.get_or_insert(target);
                }
            }
        }
    }

    let base = Url::parse(url).ok();
    // Only web addresses: the page chooses these, and an application that renders one as a link
    // would otherwise render the page's `javascript:` address.
    let absolute = |address: &String| {
        let address = match &base {
            Some(base) => base.join(address.trim()).ok()?,
            None => Url::parse(address.trim()).ok()?,
        };

        matches!(address.scheme(), "http" | "https").then(|| String::from(address))
    };
    let first = |keys: &[&str]| keys.iter().find_map(|key| properties.get(*key).cloned());

    Preview {
        url: first(&["og:url"])
            .or(canonical)
            .as_ref()
            .and_then(absolute)
            .unwrap_or_else(|| url.to_owned()),
        title: first(&["og:title", "twitter:title"]).or(title),
        description: first(&["og:description", "twitter:description"])
            .or_else(|| named.get("description").cloned()),
        image: first(&[
            "og:image:secure_url",
            "og:image",
            "og:image:url",
            "twitter:image",
            "twitter:image:src",
        ])
        .as_ref()
        .and_then(absolute),
        image_alt: first(&["og:image:alt", "twitter:image:alt"]),
        site_name: first(&["og:site_name"]).or_else(|| named.get("application-name").cloned()),
        kind: first(&["og:type"]),
        locale: first(&["og:locale"]),
        favicon: icon.as_ref().and_then(absolute),
        properties,
    }
}
