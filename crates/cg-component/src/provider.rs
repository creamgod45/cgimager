//! Laravel for Rust [`ServiceProvider`] for `cg-component`.
//!
//! Registering [`CgServiceProvider`] in `src/app.rs` wires:
//! - MiniJinja template functions (`cg_badge`, `cg_button`, `cg_icon`, `cg_head`, `cg_html_attrs`)
//! - Web middleware (`cg_component::runtime::share_head`, `cg_component::share_form_state`, which
//!   lets form fields show the previous request's validation errors and old input)
//! - Package CLI commands (`linker:list`, `make:linker`, `make:linker-action`, `component:list`,
//!   `component:lint`, `make:component`, `filedrop:prune`, scheduled hourly, `view:cache`, `view:clear`)
//! - The `file` table FileDrop records uploads in, and the `FILEDROP_*` settings

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

// laravel-rust 0.2: migrations are declared at module level (0.1 takes them inline in `register`).
laravel::db::migrations!(fn migrations = "database/migrations");

#[derive(Clone, Copy, Debug, Default)]
pub struct CgServiceProvider;

impl ServiceProvider for CgServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.views().minijinja(crate::jinja::add_functions);
        app.middleware().web(|web| {
            web.append(crate::runtime::share_head);
            web.append(crate::form_state::share_form_state);
        });
        app.discover(env!("CARGO_CRATE_NAME"));
        app.migrations().add(migrations());
        app.schedule().command("filedrop:prune").hourly();
    }
}
