use laravel::Application;
use laravel::foundation::ApplicationBuilder;

use crate::discovery::io::ai::voyage_embedder;
use crate::discovery::io::http;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_services(|app| {
            app.search().embed_with(voyage_embedder::embed_for_indexing);
        })
        .with_routing(|routing, _| {
            routing.health("/up").web(http::routes);
        })
}
