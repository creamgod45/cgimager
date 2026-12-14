use crate::cg::dashboard::{self as article_form, Dashboard};
use crate::models::{Article, Permission, User};
use cg_component::runtime::linker::{self, Args};
use cg_component::runtime::render::RenderMethod;
use cg_component::runtime::{self, Allow};
use cg_component::{
    Button, ButtonType, Card, Cluster, Component, IconInput, Image, ItemList, LinkerCall, ListItem, Modal, Page,
    Pagination, Schema, Select, Skeleton, Sound, Stack, TextInput, Video, escape,
};
use laravel::auth::Auth;
use laravel::db::{self, Builder};
use laravel::prelude::*;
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

    let cluster = Cluster::new("社群").pages([dashboard().await?, files(&user).await?]);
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

pub async fn dashboard() -> laravel::Result<Page> {
    Ok(Page::new("首頁").slug("home").url("/dashboard/home").schemas([
        Schema::entries()
            .class("p-5")
            .push(
                Card::new()
                    .title("最近熱門分享")
                    .body(empty("還沒有熱門統計，之後會依瀏覽次數排序。")),
            )
            .push(
                Card::new()
                    .title("最近上傳分享")
                    .push(shares(latest_shares().await?, published_on)),
            )
            .push(
                Card::new()
                    .title("檔案最大分享")
                    .push(shares(largest_shares().await?, |article| {
                        largest_file(article).map_or_else(String::new, human_size)
                    })),
            ),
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
    ]))
}

const SHARES: u64 = 5;

/// Shared articles with what the list shows.
fn public_articles() -> Builder<Article> {
    Article::query()
        .scope(Article::shared)
        .with((Article::user, Article::files))
}

async fn latest_shares() -> laravel::Result<Vec<Article>> {
    public_articles()
        .order_by(Article::published_at.desc())
        .limit(SHARES)
        .get()
        .await
}

/// Public articles by the size of their largest file. `file.size` is stored as text.
async fn largest_shares() -> laravel::Result<Vec<Article>> {
    public_articles()
        .has(Article::files)
        .order_by(
            db::raw!(
                "(select max(cast(f.size as bigint)) from article_file af \
                 join file f on f.id = af.file_id where af.article_id = articles.id)"
            )
            .desc(),
        )
        .limit(SHARES)
        .get()
        .await
}

/// One line per article: an excerpt, its author and file count, and `meta` on the right.
fn shares(articles: Vec<Article>, meta: impl Fn(&Article) -> String) -> Html {
    if articles.is_empty() {
        return empty("目前還沒有公開分享。");
    }
    let mut list = ItemList::new().divided(true);
    for article in &articles {
        list = list.push(
            ListItem::new(format!("article-{}", article.id), excerpt(&article.body))
                .description(format!("{} · {} 個檔案", article.user.name, article.files.len()))
                .meta(meta(article)),
        );
    }
    list.render()
}

fn empty(message: &str) -> Html {
    Html::raw(format!(r#"<p class="text-sm text-slate-500">{}</p>"#, escape(message)))
}

fn excerpt(body: &str) -> String {
    const LIMIT: usize = 30;
    let mut text: String = body.chars().take(LIMIT).collect();
    if body.chars().count() > LIMIT {
        text.push('…');
    }
    text
}

fn published_on(article: &Article) -> String {
    article
        .published_at
        .unwrap_or(article.created_at)
        .strftime("%Y-%m-%d")
        .to_string()
}

fn largest_file(article: &Article) -> Option<u64> {
    article.files.iter().filter_map(|file| file.size.parse().ok()).max()
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["B", "KB", "MB", "GB"];
    let mut size = bytes as f64;
    let mut unit = 0;
    while size >= 1024.0 && unit < UNITS.len() - 1 {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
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
            let delete = Button::new("刪除")
                .icon(IconInput::from("delete"))
                .icon_only(Some("刪除"))
                .linker_call(
                    LinkerCall::new("deleteArticle")
                        .args(serde_json::json!({ "article": article.id }))
                        .confirm(serde_json::json!({ "message": "確定要刪除這篇文章嗎？", "danger": true })),
                );
            let mut entry = Card::new()
                .title(user.name.clone())
                .attribute("id", article_form::article_card_id(article.id))
                .push(
                    Schema::entries()
                        .class("grid grid-cols-2 gap-4 my-2")
                        .push(
                            Stack::new()
                                .direction("row")
                                .align("center")
                                .justify("start")
                                .push_html(Html::raw(article.body.clone())),
                        )
                        .push(
                            Stack::new()
                                .direction("row")
                                .align("center")
                                .justify("end")
                                .push(delete),
                        ),
                );
            for file in article.files().get().await? {
                entry = match file.r#type.as_str() {
                    "image" => entry.push(
                        Image::new(article_form::file_url(&file).await?, file.name())
                            .attribute("style", "height:300px"),
                    ),
                    "video" => entry.push(
                        Video::new(article_form::file_url(&file).await?)
                            .attribute("style", "height:300px")
                            .label(file.name()),
                    ),
                    "audio" => entry.push(Sound::new(article_form::file_url(&file).await?).label(file.name())),
                    _ => entry,
                };
            }
            articles_stack = articles_stack.push(entry);
        }
    }
    let mut card = Card::new().title("我的檔案").push(articles_stack);
    if let Some(mut pagination) = pagination {
        pagination = pagination.class("mt-5");
        card = card.push(pagination);
    }

    Ok(Page::new("檔案")
        .slug("files")
        .url("/dashboard/files")
        .schemas([Schema::entries().push(card).push(recent_files())]))
}

/// The latest uploads, fetched after the page loads; the skeletons show until they arrive.
fn recent_files() -> Card {
    let placeholder = Skeleton::new("載入中")
        .animation("pulse")
        .dimensions("160px", Some("160px"));
    Card::new().title("最近上傳的檔案").push(
        Stack::new()
            .direction("row")
            .gap("sm")
            .class("flex-nowrap overflow-hidden")
            .attribute("id", "recent-files")
            .attributes(runtime::render_auto(
                article_form::RECENT_FILES_FRAGMENT,
                RenderMethod::Components,
                &[],
            ))
            .push([
                placeholder.clone(),
                placeholder.clone(),
                placeholder.clone(),
                placeholder,
            ]),
    )
}
