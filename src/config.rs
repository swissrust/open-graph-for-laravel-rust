use laravel::config::Section;

/// The package's configuration, read from the `OPEN_GRAPH_*` environment variables.
#[derive(Debug, Clone, Section)]
pub struct OpenGraphConfig {
    /// How many hours a preview is cached. `0` turns the cache off.
    #[env("OPEN_GRAPH_CACHE_HOURS", default = 24)]
    pub cache_hours: u64,
    /// The cache store that holds the previews. The default is the application's default store.
    #[env("OPEN_GRAPH_CACHE_STORE")]
    pub cache_store: Option<String>,
    /// How many seconds a page may take to answer.
    #[env("OPEN_GRAPH_TIMEOUT_SECONDS", default = 5)]
    pub timeout_seconds: u64,
    /// How many kilobytes of a page are read at most. The preview is in the page's head, so
    /// reading stops there anyway; the limit is for pages that never end theirs.
    #[env("OPEN_GRAPH_MAX_KILOBYTES", default = 512)]
    pub max_kilobytes: usize,
    /// The user agent pages see. The default names the application, from `APP_NAME` and
    /// `APP_URL`, in the form crawlers use.
    #[env("OPEN_GRAPH_USER_AGENT")]
    pub user_agent: Option<String>,
    /// Whether addresses in private networks may be fetched. Only turn it on when nobody but
    /// you chooses the addresses, such as on an intranet.
    #[env("OPEN_GRAPH_ALLOW_PRIVATE", default = false)]
    pub allow_private: bool,
}
