use crate::form_requests::auth_login::{LoginForm, RegisterForm};
use crate::http::handlers::{dashboard, welcome};
use crate::models::User;
use cg_component::{Button, ButtonType, Card, Checkbox, Color, Component, Content, Link, Page, Schema, TextInput};
use laravel::auth::Auth;
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::Limit;
use laravel::session::csrf_token;
use laravel::validation::ValidRequest;
use laravel::view::{Html, View};
use laravel::{config, rate_limit};

/// Both ways to use components: build them in Rust and pass the markup with `with_html`, or call
/// the template functions (`cg_badge`, `cg_button`, `cg_icon`) inside the view.
#[laravel::auth::page(login)]
pub async fn login() -> laravel::Result<View> {
    let page = Page::new(&config().app.name).schema(
        Schema::form()
            .method("POST")
            .action("/login")
            .csrf(Some(&*csrf_token()?.to_string()))
            .push(&TextInput::new("email", Some(Content::from("Email"))).input_type("email"))
            .push(&TextInput::new("password", Some(Content::from("Password"))).input_type("password"))
            .push(&Checkbox::new("remember", "記住登入狀態"))
            .push(&Button::new("登入").button_type(ButtonType::Submit))
            .push_html(Html::raw("<hr>"))
            .push(
                &Card::new()
                    .title("其他選項")
                    .push(&Link::new("註冊", "/register").color(Color::Success)),
            ),
    );

    Ok(view("login", ()).with_html("page", page.render()))
}

pub async fn login_post(auth: Auth<User>, login: ValidRequest<LoginForm>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);

    let key = format!("login:{}|{}", login.email.to_lowercase(), login.request().ip());

    rate_limit::check(&key, limit).await??;

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn register() -> laravel::Result<View> {
    let page = Page::new(&config().app.name).schema(
        Schema::form()
            .method("POST")
            .action("/register")
            .csrf(Some(&*csrf_token()?.to_string()))
            .push(&TextInput::new("username", Some(Content::from("Username"))))
            .push(&TextInput::new("email", Some(Content::from("Email"))))
            .push(&TextInput::new("password", Some(Content::from("Password"))).input_type("password"))
            .push(
                &TextInput::new("password_confirmation", Some(Content::from("Password confirmed")))
                    .input_type("password"),
            )
            .push(&Button::new("註冊").button_type(ButtonType::Submit))
            .push_html(Html::raw("<hr>"))
            .push(
                &Card::new()
                    .title("其他選項")
                    .push(&Link::new("登入", "/login").color(Color::Success)),
            ),
    );

    Ok(view("register", ()).with_html("page", page.render()))
}

pub async fn register_post(auth: Auth<User>, form: Valid<RegisterForm>) -> laravel::Result<Redirect> {
    let user = create!(User {
        name: &form.username,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    Ok(redirect!(dashboard::show))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;
    Ok(redirect!(welcome::show).with("message", "登出成功"))
}
