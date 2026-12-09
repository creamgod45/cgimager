use laravel::foundation::ApplicationBuilder;
use laravel::{Application, model};

use crate::http::middleware::example_middleware;
use crate::http::middleware::share_menu::menu_middle_ware;
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    crate::cg::register();

    Application::configure()
        .with_providers(|providers| {
            providers.add(cg_component::CgServiceProvider);
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_views(|views, config| {
            views.share("support_email", config.mail.from.email());
            views.share("json", "{ \"test\": \"hello world\"};");
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, _| {
            // Herd 在本機終結 HTTPS 後以 loopback 轉發，需信任它才會產生 https:// 網址
            middleware.trust_proxies(["127.0.0.1/32", "::1/128"]);
            middleware.web(|web| {
                web.append(example_middleware).append(menu_middle_ware);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
