use laravel::console::{Console, command};

/// Fetch a page and show its preview.
#[command("open-graph:fetch")]
pub async fn fetch(
    /// The page's address.
    url: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    let preview = crate::fetch(&url).await?;
    let rows = [
        ("URL", Some(preview.url.clone())),
        ("Title", preview.title.clone()),
        ("Description", preview.description.clone()),
        ("Image", preview.image.clone()),
        ("Site", preview.site_name.clone()),
        ("Type", preview.kind.clone()),
        ("Locale", preview.locale.clone()),
        ("Favicon", preview.favicon.clone()),
    ];

    for (label, value) in rows {
        if let Some(value) = value {
            console.line(format!("{label:<12} {value}"));
        }
    }

    if preview.is_empty() {
        console.warn("The page declares nothing a preview could show.");
        return Ok(1);
    }

    Ok(0)
}
