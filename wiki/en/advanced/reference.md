# Attribute cheat sheet

## Rust functions that produce attributes

PHP's Blade directives are functions you call in handlers in Rust. They return `Attributes` (or a string), which you pass to templates with `with_html` or add to components with `.attributes(..)`.

| PHP | Rust | Effect |
|---|---|---|
| `@renderObject('name', [...])` | `runtime::render_object("name", &[Allow::…])`; template `{{ cg_render_object("name", [...]) }}` | Permission boundary + namespace |
| `@renderBlade(Controller::class, 'components', [...], '#target')` | `runtime::render_trigger("name", RenderMethod::Components, Some("#target"), &[...])` | Renders on click |
| `@renderAuto(Controller::class, 'components', [...])` | `runtime::render_auto("name", RenderMethod::Components, &[...])` | Renders after load (the element needs an `id`) |
| `@renderInline(Controller::class, [...])` | Call your fragment function directly and put the `Html` in the template | Rendered in place by the server |
| `@linker('alias')` | `linker::mount::<C, User>(&user, args).await?.html()` | Linker mount point |
| `@linkerBind([...])` | `linker::bind(&json!([...]))`; builder `.linker_bind([...])`; template `{{ cg_linker_bind([...]) }}` | Several Linker triggers on one element |
| `@linkerRefSeed('ref', $seed)` | Output `<script type="application/json" data-linker-ref-seed="ref">` yourself ([example](./table-repeat#first-render-data-and-seeds)) | Initial data for `dom.repeat` |
| `SiteEndpoints::headTags()` | `{{ cg_head() }}` (needs the `share_head` middleware) | CSRF, render token, endpoint meta |
| `<html {!! … !!}>` | `<html{{ cg_html_attrs() }}>` | The endpoint meta name |

## Client state `data-state-*`

| Attribute | Permission | Example |
|---|---|---|
| `data-state-init` | write | `"open=false tab=list"` |
| `data-state-bind` | write | `"keyword"` |
| `data-state-set` | write | `"tab=chart"` (`Button::state_set`) |
| `data-state-toggle` | write | `"open"` (`Button::state_toggle`) |
| `data-state-text` | read | `"matchCount"` / `"@cartCount"` |
| `data-state-show` | read | `"open"` / `"!open"` |
| `data-state-class` | read | `"open:is-open"` |
| `data-state-is` | read | `"step=2"` |
| `data-state-is-class` | read | `"step=2:is-current; step>2:is-done"` |

The permissions correspond to `Allow::StateRead` (read) and `Allow::StateWrite` (write). A leading `@` means a global key.

## Render fragments `data-render-*`

| Attribute | Effect |
|---|---|
| `data-render-blade-object` / `data-render-allow` | A render object (produced by `render_object`) |
| `data-cg-event="renderBlade"` | Trigger (produced by `render_trigger`) |
| `data-render-auto` | Renders automatically after load (produced by `render_auto`) |
| `data-render-name` | The name from `render::register` |
| `data-render-method` | `components` / `isolated` / `toast` / `page` |
| `data-render-target` | Selector for where to insert |
| `data-param-*` | The params sent (names in kebab-case, `runtime::kebab`) |

## Linker `data-linker-*`

| Attribute | Effect |
|---|---|
| `data-linker` / `-mode` / `-instance` / `-url` / `-min-delay` | The mount point (produced by `linker::mount`; don't write by hand) |
| `data-linker-call` | Method name |
| `data-linker-args` | `'{"id":3}'` / `form` / `keyword,tab` |
| `data-linker-value` | Merges the element's own value under this key |
| `data-linker-extra` | Fixed values, merged last |
| `data-linker-on` | Triggering event |
| `data-linker-debounce` | Milliseconds |
| `data-linker-bind` | Several triggers (`linker::bind`) |
| `data-linker-confirm` / `-danger` / `-title` / `-label` / `-target` | Confirmation |
| `data-linker-refresh-on-reconnect` | Refetch when the connection comes back |
| `data-linker-ref-dom` / `-empty` / `-meta` / `-allow` / `-seed` | `dom.repeat` reference structure |

## PHP attributes → Rust

| PHP | Rust |
|---|---|
| `#[Computable]` | List the method name in `const METHODS` |
| `#[Computable(cache: true)]` | Use the cache yourself, with `context.user` in the key |
| `#[Validate([...])]` | Read `args` in `call`, validate, return `LinkerResponse::validation([...])` |
| `#[RequiresAuth]` | The runtime always requires a login |
| `#[RequiresVerified]` | Check yourself and return `LinkerResponse::policy(messages::UNVERIFIED)` |
| `#[Authorize('ability', Model::class, arg: 'id')]` | `Model::find_or_fail(id).await?` + `user.authorize(Policy::ability, &model).await?` |
| `allowsRefererUrls()` | `const ALLOWS_REFERER_URLS: &[&str] = &["/orders/*"]` |
| `mode(): LinkerMode` | `const MODE: LinkerMode = LinkerMode::Stateless` |

## LinkerComponent

| API | Effect |
|---|---|
| `const ALIAS` | The name the browser uses |
| `const MODE` | `Stateful` (default) / `Stateless` |
| `const METHODS` | Exposed methods |
| `const ALLOWS_REFERER_URLS` | Restricts source pages (path wildcards) |
| `async fn mount(&mut self, &LinkerContext, &Args)` | When an instance is created (Stateless can't have parameters) |
| `fn booted(&mut self, &LinkerContext)` | Before every call |
| `async fn call(&mut self, &LinkerContext, &str, Args)` | Dispatches methods |
| Struct fields | Server-side state (written back on Stateful success) |
| `LinkerResponse::ok().data(..)` | Success |
| `LinkerResponse::validation` / `policy` / `not_found` / `fail` | Failures |
| `.then()` / `.catch()` / `.always()` | Pipeline |

## Events

| Event | `detail` |
|---|---|
| `cg:state` | `{ key, value, previous }` |
| `cg:rendered` | `{ root, … }` |
| `cg:error` | The exception |

## Commands

```bash
cargo test --workspace
python3 scripts/sync-php-assets.py ../CGWebFramework
cargo run -- linker:list --methods
cargo run -- component:lint
cargo run -- route:list
```
