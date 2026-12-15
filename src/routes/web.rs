use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{Throttle, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{auth_login, dashboard, telemetry, welcome};
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route
        .post("/telemetry/biometrics", telemetry::store)
        .middleware(Throttle::per_minute(60));

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth_login::login);
        route.post("/login", auth_login::login_post);
        route.get("/register", auth_login::register);
        route.post("/register", auth_login::register_post);
    });

    route.middleware(Authenticate).group(|route| {
        route.get("/logout", auth_login::logout);
        route.get("/dashboard/{page?}", dashboard::show);
    });

    // cg-component render and Linker endpoints (longer timeout for local AI RAG & large uploads).
    route.middleware(Timeout::after(3.minutes())).group(|route| {
        cg_component::runtime::routes::<User>(route);
    });

    route.fallback(async || laravel::abort(404));
}
