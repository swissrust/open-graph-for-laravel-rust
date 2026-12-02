use std::sync::Arc;
use std::time::Duration;

use laravel::cache;
use laravel::http::client::reqwest::{Url, redirect};
use laravel::http::client::{Client, StreamedResponse};
use laravel::stream::TryStreamExt;

use crate::config::OpenGraphConfig;
use crate::guard;
use crate::preview::{Preview, parse};

/// How many redirects are followed before a page counts as a loop.
const MOST_REDIRECTS: usize = 5;

/// Fetches pages for this process, with one connection pool and the configured limits.
#[derive(Clone)]
pub(crate) struct Fetcher(Arc<Inner>);

struct Inner {
    config: OpenGraphConfig,
    http: Client,
}

impl Fetcher {
    pub(crate) fn new(config: OpenGraphConfig, application: &str, site: &str) -> Self {
        let user_agent = config
            .user_agent
            .clone()
            .filter(|user_agent| !user_agent.trim().is_empty())
            .unwrap_or_else(|| {
                format!("Mozilla/5.0 (compatible; {application} link preview; +{site})")
            });

        let allow_private = config.allow_private;

        // Redirects are followed here, one at a time, so each address can be checked before it
        // is fetched. A client that follows them itself would follow one into the network.
        let http = Client::new()
            .timeout(Duration::from_secs(config.timeout_seconds.max(1)))
            .user_agent(&user_agent)
            .configure_transport(move |transport| {
                let transport = transport.redirect(redirect::Policy::none());
                match allow_private {
                    true => transport,
                    // Through a proxy from the environment, the proxy would look the name up,
                    // and the resolver that keeps addresses public would never be asked.
                    false => transport
                        .no_proxy()
                        .dns_resolver(Arc::new(guard::PublicOnly)),
                }
            });

        Self(Arc::new(Inner { config, http }))
    }

    pub(crate) async fn fetch(&self, url: &str) -> laravel::Result<Preview> {
        // The client's own timeout limits each wait for more of a page, not the page. A server
        // that sends a byte every few seconds would hold the fetch for days.
        let longest = Duration::from_secs(self.0.config.timeout_seconds.max(1));

        tokio::time::timeout(longest, self.fetch_now(url))
            .await
            .map_err(|_| {
                laravel::Error::msg(format!(
                    "{} took longer than {} seconds.",
                    url.trim(),
                    longest.as_secs()
                ))
            })?
    }

    async fn fetch_now(&self, url: &str) -> laravel::Result<Preview> {
        let mut url = Url::parse(url.trim())
            .map_err(|error| laravel::Error::msg(format!("`{url}` isn't an address: {error}.")))?;
        url.set_fragment(None);

        let key = format!("open-graph:{url}");
        if let Some(preview) = self.cached(&key).await? {
            return Ok(preview);
        }

        for _ in 0..=MOST_REDIRECTS {
            guard::check(&url, self.0.config.allow_private).await?;

            let page = self
                .0
                .http
                .get(url.as_str())
                .accept("text/html,application/xhtml+xml")
                .stream()
                .await?;

            if page.redirect() {
                let Some(target) = page.header("location") else {
                    return Err(laravel::Error::msg(format!("{url} redirects to nowhere.")));
                };
                url = url.join(target).map_err(|error| {
                    laravel::Error::msg(format!("{url} redirects to `{target}`: {error}."))
                })?;
                continue;
            }
            if !page.successful() {
                return Err(laravel::Error::msg(format!(
                    "{url} answered with status {}.",
                    page.status()
                )));
            }
            if !is_html(&page) {
                return Err(laravel::Error::msg(format!("{url} isn't an HTML page.")));
            }

            let preview = parse(&self.head_of(page).await?, url.as_str());
            self.remember(&key, &preview).await?;

            return Ok(preview);
        }

        Err(laravel::Error::msg(format!(
            "The page redirects more than {MOST_REDIRECTS} times."
        )))
    }

    /// The start of the page: until its head ends, or until the limit. The rest is never
    /// downloaded, so a page that is gigabytes long costs what a short one costs.
    async fn head_of(&self, page: StreamedResponse) -> laravel::Result<String> {
        let most = self.0.config.max_kilobytes.max(1) * 1024;
        let mut read: Vec<u8> = Vec::new();
        let mut chunks = page.chunks();

        while let Some(chunk) = chunks.try_next().await? {
            let searched_from = read.len().saturating_sub(b"</head>".len());
            read.extend_from_slice(&chunk);

            let ended = read[searched_from..]
                .windows(b"</head>".len())
                .any(|window| window.eq_ignore_ascii_case(b"</head>"));
            if ended || read.len() >= most {
                break;
            }
        }
        read.truncate(most);

        Ok(String::from_utf8_lossy(&read).into_owned())
    }

    async fn cached(&self, key: &str) -> laravel::Result<Option<Preview>> {
        if self.0.config.cache_hours == 0 {
            return Ok(None);
        }

        match &self.0.config.cache_store {
            Some(store) => cache::store(store)?.get(key).await,
            None => cache::get(key).await,
        }
    }

    async fn remember(&self, key: &str, preview: &Preview) -> laravel::Result<()> {
        if self.0.config.cache_hours == 0 {
            return Ok(());
        }

        let kept_for = Duration::from_secs(self.0.config.cache_hours * 60 * 60);
        match &self.0.config.cache_store {
            Some(store) => cache::store(store)?.put(key, preview, kept_for).await,
            None => cache::put(key, preview, kept_for).await,
        }
    }
}

fn is_html(page: &StreamedResponse) -> bool {
    // A page that doesn't say what it is gets the benefit of the doubt.
    page.header("content-type")
        .is_none_or(|kind| kind.contains("html") || kind.contains("xml"))
}
