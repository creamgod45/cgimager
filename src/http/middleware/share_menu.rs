use crate::http::view_compose::menu::build_menu;
use crate::models::User;
use laravel::http::{Next, Request, Response, middleware};

/// Shares `menu` with every view rendered under the `web` middleware group (web session guard).
#[middleware]
pub async fn menu_middle_ware(request: Request, next: Next) -> laravel::Result<Response> {
    let logged_in = request.user::<User>().await?.is_some();
    let items = build_menu(request.uri().path(), logged_in);

    laravel::view::share("menu", items);

    Ok(next.run(request).await)
}
