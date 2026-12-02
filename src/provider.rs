use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::config::OpenGraphConfig;
use crate::fetcher::Fetcher;

/// Registers the fetcher and the `open-graph:fetch` command.
///
/// ```no_run
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(open_graph::OpenGraphServiceProvider);
/// });
/// ```
pub struct OpenGraphServiceProvider;

impl ServiceProvider for OpenGraphServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        crate::tools::register();
        mcp::skill("open-graph", include_str!("../skills/open-graph/SKILL.md"));

        let config = app.config().section::<OpenGraphConfig>().clone();
        let fetcher = Fetcher::new(config, &app.config().app.name, &app.config().app.url);

        app.instance(fetcher);
    }
}
