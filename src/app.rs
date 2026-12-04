use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel::inertia;

use crate::middleware::HandleInertiaRequests;
use crate::modules::discovery::io::ai::voyage_embedder;
use crate::modules::discovery::io::http;

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(laravel::db::migrations!("database/migrations"))
        .with_services(|app| {
            app.search().embed_with(voyage_embedder::embed_for_indexing);
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_routing(|routing, _| {
            routing.health("/up").web(http::routes);
        })
}
