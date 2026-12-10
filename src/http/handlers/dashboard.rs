use crate::cg::dashboard::{self as article_form, Dashboard};
use crate::models::{Article, Permission, User};
use cg_component::file_drop::StoredFile;
use cg_component::runtime::linker::{self, Args};
use cg_component::runtime::{self, Allow};
use cg_component::{
    Button, ButtonType, Card, Cluster, Component, Image, LinkerCall, Modal, Page, Pagination, Schema, Select, Skeleton,
    Sound, Stack, TextInput, Video,
};
use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::storage;
use laravel::view::{Html, View};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct DashboardParams {
    page: Option<String>,
}

#[laravel::auth::page(home)]
pub async fn show(user: Auth<User>, Params(params): Params<DashboardParams>) -> laravel::Result<View> {
    let logined = user.check().await?;

    let mut linker_attrs = runtime::render_object(
        article_form::SCOPE,
        &[Allow::Render, Allow::StateRead, Allow::StateWrite],
    )
    .render(&[]);
    if let Some(user) = user.user().await? {
        linker_attrs.push_str(&linker::mount::<Dashboard, User>(&user, Args::new()).await?.html());
    }

    let cluster = Cluster::new("社群").pages([dashboard(&user), files(&user).await?]);
    let active = params
        .page
        .filter(|slug| cluster.find_page(slug).is_some())
        .unwrap_or_else(|| "home".to_owned());
    let page = cluster.active_page(active);

    Ok(
        view("dashboard", data! { logined, laravel_version => laravel::VERSION })
            .with_html("page", page.render())
            .with_html("panel_attrs", Html::raw(linker_attrs)),
    )
}

pub fn dashboard(_user: &Auth<User>) -> Page {
    Page::new("首頁").slug("home").url("/dashboard/home").schemas([
        Schema::entries()
            .class("p-5")
            .push(Card::new().title("最近熱門分享"))
            .push(Card::new().title("最近上傳分享"))
            .push(Card::new().title("檔案最大分享")),
        Schema::form()
            .attribute("id", "create-article")
            .class("p-5")
            .push(
                Card::new()
                    .title("檔案上傳")
                    .push(Html::raw(format!(
                        r#"<div id="{}">{}</div>"#,
                        article_form::FILES_TARGET,
                        article_form::attachments_drop().render().as_str()
                    )))
                    .push(Button::new("建立文章").class("mt-5").opens_modal(article_form::MODAL)),
            )
            .push(article_modal()),
    ])
}

/// Lives inside the form above, so `args("form")` sends its fields together with the uploaded file ids.
fn article_modal() -> Modal {
    Modal::new(article_form::MODAL)
        .title("建立文章")
        .description("請填寫以下表單")
        .push(
            TextInput::new("body", "文章內容")
                .required(true)
                .autocomplete("off")
                .min_length(3),
        )
        .push(
            Select::new("permission", "權限")
                .required(true)
                .options(Permission::OPTIONS),
        )
        .push_footer(Button::new("取消").closes_modal(article_form::MODAL))
        .push_footer(
            Button::new("送出")
                .button_type(ButtonType::Submit)
                .linker_call(LinkerCall::new("store").args("form")),
        )
}

pub async fn files(user: &Auth<User>) -> laravel::Result<Page> {
    // cg-component.css is unlayered, so its `cg-stack--gap-md` beats a plain utility; `!` wins.
    let mut articles_stack = Stack::new().class("gap-y-5!");
    let mut pagination = None;

    if let Some(user) = user.user().await? {
        let articles = Article::query()
            .filter(Article::user_id.eq(user.id))
            .order_by(Article::id.desc())
            .paginate(5)
            .await?
            .with_path("/dashboard/files");
        pagination = Some(Pagination::from_paginator(&articles));
        for article in articles.items() {
            let mut entry = Card::new().title(article.body.clone());
            for file in article.files().get().await? {
                entry = match file.r#type.as_str() {
                    "image" => entry.push(Image::new(file_url(&file).await?, file.name())),
                    "video" => entry.push(
                        Video::new(file_url(&file).await?)
                            .attribute("style", "height:300px")
                            .label(file.name()),
                    ),
                    "audio" => entry.push(Sound::new(file_url(&file).await?).label(file.name())),
                    _ => entry,
                };
            }
            articles_stack = articles_stack.push(entry);
        }
    }
    let mut card = Card::new().title("我的檔案").push(articles_stack);
    if let Some(pagination) = pagination {
        card = card.push(pagination);
    }

    Ok(Page::new("檔案")
        .slug("files")
        .url("/dashboard/files")
        .schemas([Schema::entries().push(card).push(
            Stack::new()
                .direction("row")
                .gap("sm")
                .class("bg-white p-5 rounded-xl")
                .class("flex flex-nowrap overflow-hidden")
                .push(
                    Skeleton::new("載入中")
                        .animation("pulse")
                        .dimensions("300px", Some("300px")),
                )
                .push(
                    Skeleton::new("載入中")
                        .animation("pulse")
                        .dimensions("300px", Some("300px")),
                )
                .push(
                    Skeleton::new("載入中")
                        .animation("pulse")
                        .dimensions("300px", Some("300px")),
                )
                .push(
                    Skeleton::new("載入中")
                        .animation("pulse")
                        .dimensions("300px", Some("300px")),
                ),
        )]))
}

/// Files on the `public` disk have a direct URL; anything else gets a short-lived signed one.
async fn file_url(file: &StoredFile) -> laravel::Result<String> {
    match file.url() {
        Some(url) => Ok(url),
        None => storage::disk(&file.disk)?.temporary_url(&file.path, 5.minutes()).await,
    }
}
