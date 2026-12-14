# Rust API dictionary

The public API of the `cg_component` crate. The generated rustdoc is the final authority:

```bash
cargo doc -p cg-component --no-deps --open
```

## cg_component

### Components

Each of the 65 components lists its constructor and methods on its [component page](/en/components/); the rules they share:

- All implement `Component`: `write_html(&self, &mut String)` (required) and `render(&self) -> Html` (provided).
- Builder methods are `#[must_use]` and take `self`, returning `Self`. The shared `class(&str)`, `attribute(&str, impl Into<AttributeValue>)` and `attributes(Attributes)` are covered in [Template functions and attributes](/en/components/templates#attributes).
- Containers' `push` takes a component by value (no `&`). `&T`, `Box<T>`, `Html`, `Option<T>` (`None` renders nothing), `Vec<T>`, arrays and tuples of up to 12 items implement `Component` too, so several go in at once: `push((a, b, c))`.
- A field's label parameter is `impl IntoLabel`: pass `"Name"`, a `String`, `Html`, or `None` for no label.

### Composition

| Type | Constructor | Methods |
|---|---|---|
| `Schema` | `Schema::entries()` / `actions()` / `form()` | `push(impl Component)` `push_html(Html)` `method(&str)` `action(&str)` `csrf(Option<&str>)` `multipart(bool)` `novalidate(bool)` |
| `Page` | `Page::new(title)` | `schema(Schema)` `schemas(impl IntoIterator<Item = Schema>)` `schema_html(Html)` `slug(..)` `url(..)` `get_slug()` |
| `Cluster` | `Cluster::new(label)` | `page(Page)` `pages(..)` `slug(..)` `active_page(slug)` (panics when missing; check with `find_page(&str)` first) |
| `FileDrop` | `FileDrop::new(name)` | See `cg_component::file_drop` below and the [FileDrop page](/en/components/file-drop) |

### Option enums

| Type | Values (`as_str()`) | Default |
|---|---|---|
| `Color` | `neutral` `primary` `success` `warning` `danger` `info` | Badge `Neutral`, Button `Primary` |
| `Size` | `sm` `md` `lg` | `Md` |
| `Variant` | `solid` `outline` `ghost` | `Solid` |
| `IconSize` | `xs` `sm` `md` `lg` `xl` | `Md` (`Sm` as a Badge / Button icon) |
| `IconPosition` | `before` `after` | `Before` |
| `ButtonType` | `button` `submit` `reset` | `Button` |

Every enum has `ALL: &[Self]`, `as_str()`, `Display` and `FromStr` (the error lists the valid values).

### Attributes and HTML

| Item | Description |
|---|---|
| `Attributes` | `set(&mut self, &str, impl Into<AttributeValue>)`, `add_classes(iter)`, `merge(Self)`, `get(&str) -> Option<&AttributeValue>`, `render(&[&str]) -> String`. See [Template functions and attributes](/en/components/templates#attributes) |
| `AttributeValue` | An attribute value; `From<&str>`, `String`, `bool`, integers, `f64` |
| `Content` | Component content: plain text (escaped) or `Html` (as is). `to_markup()`, `as_text()` |
| `escape(&str) -> Cow<str>` | Escapes `& < > " '` like PHP's `e()` |
| `ButtonValue` | The argument of `Button::value`; `From` strings, numbers, `bool` (`true` → `1`) |
| `IconInput` | The argument of `icon(..)`; `From<&str>`, `String` (becomes an `Sm` `Icon`), `Icon`. `into_icon()` |

### The icon registry

| Function | Description |
|---|---|
| `IconDefinition::register(name, paths, view_box) -> Result<(), String>` | Registers or replaces an icon |
| `IconDefinition::find(name) -> Result<IconDefinition, String>` | Looks one up |
| `IconDefinition::names() -> Vec<String>` | Every name |

### Registration

| Item | Description |
|---|---|
| `CgServiceProvider` | Add it in `with_providers`: template functions, the `share_head` and `share_form_state` middleware, the package commands (`linker:list` and so on), the `file` table migration, the `FILEDROP_*` settings and the `filedrop:prune` schedule |
| `cg_component::register(&mut ViewConfig)` | Call inside `.with_views` when you want only the template functions, without the provider |
| `cg_component::jinja::add_functions(&mut Environment)` | Adds them to a bare MiniJinja `Environment` (for tests) |

Every component has a template function (`cg_badge`, `cg_text_input`, `cg_schema`, `cg_file_drop`…), plus `cg_head`, `cg_html_attrs` and `cg_render_object`. See [Template functions and attributes](/en/components/templates).

### Form state

| Item | Description |
|---|---|
| `share_form_state` | Web middleware (the provider adds it): hands the errors and old input a failed validation flashed to the fields, which show them on their own. See [Validation errors & old input](/en/components/form-errors) |
| A field's `error(..)` / `error_bag(..)` | Set the message explicitly, or read a named form's errors |

### cg_component::file_drop

| Item | Description |
|---|---|
| `FileDrop` | The upload area builder (also exported from the crate root) |
| `FileLibrary` | The "my files" component: `FileLibrary::for_user(&user).await?` or `FileLibrary::new(&files)`; `grid()` `card()` `accept(..)` `max_size(..)` `max_files(n)` `locale(..)` `id(..)` `configure(\|drop\| ..)` |
| `StoredFile` | The `file` table's model: `owned_by(&user)` (the user's files), `owned(&ids, &user)` (only the user's own), `name()`, `url()`, `to_file_drop()` |
| `FileDropConfig` | `FILEDROP_DISK`, `FILEDROP_TEMP_PATH`, `FILEDROP_CAPACITY`, `FILEDROP_PRUNE_AFTER`, `APP_LOCALE` |
| `routes::<U>(&mut Router)` | The six `/file-drop/*` endpoints (`runtime::routes` calls it) |
| `bytes(&str) -> u64` | `"20MB"` → bytes |
| `prune_stale_uploads(&Path, minutes, SystemTime)` | The cleanup `filedrop:prune` runs |

## cg_component::runtime

| Item | Description |
|---|---|
| `routes::<U>(&mut Router)` | Registers the four fragment and Linker endpoints: `POST /{prefix}/render`, `/render/token` (60/min), `/linker` (120/min), `/linker/stateless/{alias}/call` (120/min), and FileDrop's six `/file-drop/*`. `U` is the user model |
| `share_head` | Web middleware: issues render tokens for page requests and shares the head tags with templates |
| `HEAD_VARIABLE` / `HTML_ATTRIBUTE_VARIABLE` | The names of the template variables `share_head` shares (`cg_head_tags`, `cg_html_attribute`) |
| `Allow` | `Render` / `StateRead` / `StateWrite` |
| `render_object(name, &[Allow]) -> Attributes` | A render object (permission boundary + namespace) |
| `render_trigger(name, RenderMethod, Option<&str>, &[(&str, &str)]) -> Attributes` | Renders on click; the third argument is the target |
| `render_auto(name, RenderMethod, &[(&str, &str)]) -> Attributes` | Renders automatically after load |
| `kebab(&str) -> String` | `customerId` → `customer-id` (for `data-param-*`) |

### runtime::render

| Item | Description |
|---|---|
| `register(name, Fn(RenderInput) -> Future<Output = laravel::Result<Html>>)` | Registers a fragment |
| `has(name) -> bool` | Whether it's registered |
| `RenderInput` | `method: RenderMethod`, `params: BTreeMap<String, String>`, `target: Option<String>`, `url: Option<String>`; `param(&str) -> Option<&str>` |
| `RenderMethod` | `Components` / `Toast` / `Page` / `Isolated`; `as_str()` |
| `POOL` | Tokens kept per session (16) |
| `SESSION_KEY` | The session key tokens are stored under (`cg_render_before`) |
| `issue(&Session) -> String` / `consume(&Session, &str) -> bool` | Issue / use a token (for tests or custom endpoints) |
| `fingerprint(&str) -> String` | A fragment fingerprint (hex of the first 16 bytes of SHA-256) |
| `render` / `token` | Endpoint handlers (registered by `routes`) |

### runtime::endpoints

| Item | Description |
|---|---|
| `prefix()` | The current endpoint prefix |
| `meta_name()` | The name of the endpoint meta (`m-…`) |
| `render_url()` / `render_token_url()` / `linker_url()` | Prefixed paths |
| `meta_payload()` | The meta content `{"r":…,"t":…,"l":…}` |
| `html_attribute()` | ` data-cg-endpoints="…"` for `<html>` |
| `head_tags(csrf, render_token)` | The meta tags for `<head>` |
| `derive(purpose, key)` / `app_key()` | Underlying: HMAC-SHA256 derivation |
| `PURPOSE_PREFIX` / `PURPOSE_META` | The purpose strings used for derivation |

### runtime::linker

| Item | Description |
|---|---|
| `LinkerComponent` | A trait requiring `Serialize + DeserializeOwned + Default + Send + Sync + 'static`. Constants `ALIAS`, `MODE` (default `Stateful`), `METHODS`, `ALLOWS_REFERER_URLS` (default empty = unrestricted); methods `mount` (default does nothing), `booted`, `call` |
| `LinkerContext` | `user: String`, `alias: &'static str`, `instance: Option<String>`, `referer: Option<String>` |
| `LinkerMode` | `Stateful` / `Stateless` |
| `Args` | `serde_json::Map<String, Value>` |
| `register::<C>()` | Registers a component (at startup) |
| `mount::<C, U>(&user, Args) -> laravel::Result<LinkerMount>` | Creates an instance or signs a URL |
| `LinkerMount` | `attributes: Attributes`; `html() -> String` |
| `bind(&Value) -> Result<(String, String), String>` | `data-linker-bind` |
| `MIN_DELAY_MS` | 800 |
| `LinkerResponse` | `ok()` `fail(FailureKind)` `validation(iter)` `policy(&str)` `not_found()`; `message(&str)` `data(&str, impl Serialize)` `then(Action)` `catch(Action)` `always(Action)`; `is_ok()` `kind()` `to_json()` `status()` |
| `FailureKind` | `Validation` `Policy` `Expired` `Conflict` `Service` `Fatal`; `default_message()`, `status()` (409 for `Expired` / `Conflict`, 200 otherwise) |
| `Action` | `new(&str, Value) -> Result<Self, String>`; shortcuts `scroll_to` `class` `focus` `reset` `state_set` `state_clear` `render_fragment` `render_page` `toast` `confirm`; `name()` |
| `On` | `Then` / `Catch` / `Always` |
| `BUILTIN_ACTIONS` | The built-in action spec table |
| `messages` | Fixed text: `VALIDATION` `POLICY` `EXPIRED` `CONFLICT` `BUSY` `NOT_FOUND` `FATAL` `UNKNOWN_METHOD` `REFERER` `UNAUTHENTICATED` `UNVERIFIED` |
| `stateful` / `stateless` | Endpoint handlers (registered by `routes`) |

### runtime::linker::store

Storage for Stateful instances. Usually not used directly; tests or admin tools might.

| Item | Description |
|---|---|
| `IDLE` / `RENEW_INTERVAL` / `MAX_LIFETIME` | 1800 / 90 / 28800 seconds |
| `Record` | `alias` `state` `rev` `created_at` `renewed_at` `expires_at` `absolute_expires_at` |
| `key(user, instance)` | `linker:{user}:{instance}` |
| `create` / `find` / `update` / `renew` | Async access |

## JavaScript (`resources/js/cg/runtime.js`)

| Export | Description |
|---|---|
| `boot(root?)` (default) | Binds state, components and Linker, and runs auto-rendering |
| `registerLinkerAction(name, fn)` | Registers a custom action, `fn(args, context)` |
| `within(context, selector)` | `querySelector` inside the mount point |
| `callLinker(element, method, args)` | Calls a Linker method from JS |
| `renderBlade(options)` / `renderBladeAuto(root)` | Requests fragments directly |
| `bindState` / `bindLinker` / `bindComponents` | Individual binding (usually handled by `boot`) |
| `CGEvent` | The PHP version's event base class |

Synced from the PHP project; its documentation and source are authoritative for behavior.
