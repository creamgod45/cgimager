use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{auth_login, dashboard, welcome};
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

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

    // cg-component render and Linker endpoints, under the APP_KEY-derived prefix.
    cg_component::runtime::routes::<User>(route);

    route.fallback(async || laravel::abort(404));
}
