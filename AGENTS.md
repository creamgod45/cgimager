# Laravel for Rust Application

This is a full-stack Laravel for Rust application with server-rendered MiniJinja views, the cg-component runtime and a Tailwind frontend (no React/Inertia).

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware.
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).
- `crates/cg-component/` — CG components (Badge, Button, Icon…) that render their own HTML, matching the PHP cg-component markup.
- `resources/views/layouts/site.html` + `resources/css/site.css` — layout and stylesheet for server-rendered pages.
- `resources/css/cg-component.css`, `resources/js/cg/`, `resources/js/cg-lang.json` — generated from the PHP repository by `scripts/sync-php-assets.py`; never edit by hand.
- `crates/cg-component/src/runtime/` — server side of the PHP JS runtime: render fragments and Linker (same endpoints and JSON as PHP). `src/cg/` holds this app's fragments and Linker components; register new ones in `src/cg/mod.rs`.

## Commands

- Run tests: `cargo test --workspace` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.

## CG Components

- The PHP cg-component package is the source of truth for markup and CSS. A Rust component must render the same element tree, attributes and classes as the PHP Blade view; prove it with a test in `crates/cg-component/tests/php_parity.rs` against the copied snapshots.
- Pages use server-rendered views with state in the GET query string, so they work without JavaScript.
- Use components from Rust (`Badge::new(..).render()` passed with `View::with_html`) or from templates (`{{ cg_badge(..) }}`), never by hand-writing `cg-*` markup.
- Component wiki pages (`wiki/components/*.md`, `wiki/en/components/*.md`) are generated: edit `scripts/wiki/components_data.py`, then run `python3 scripts/wiki/gen_component_wiki.py tests`, `cargo test -p cg-component --test wiki_examples`, `python3 scripts/wiki/gen_component_wiki.py pages`. Badge, Button and Icon pages are hand-written.
- Interactive behaviour goes through the synced runtime: `runtime::render_auto` / `render_trigger` / `render_object` attributes and `LinkerComponent`s. Keep the wire format identical to PHP; `tests/runtime.rs` checks it over HTTP.
