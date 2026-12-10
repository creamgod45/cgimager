# Commands

## Development

```bash
cp .env.example .env
laravel key:generate
npm install
laravel migrate
laravel dev
```

`laravel` is the Laravel for Rust CLI. The equivalent is running the application binary directly: `cargo run -- <command>`.

::: tip Name clash with PHP's Laravel Installer
If the `laravel` on your `PATH` is PHP's Laravel Installer (`laravel list` shows only `new` and `package`), install the Rust CLI under another name (such as `laravel-rust`), or use `cargo run -- <command>`. The "next step" hints the package commands print follow the name you ran: run them with `laravel-rust` and they say `laravel-rust …`, with `cargo run --` and they say `cargo run -- …`.
:::

| Command | Effect |
|---|---|
| `laravel dev` / `npm run dev` | Runs the server (restarted on Rust changes), a queue worker and Vite together |
| `cargo run -- serve` | Runs only the server |
| `cargo run -- migrate` | Runs migrations |
| `cargo run -- migrate:fresh` | Empties the database and reruns them |
| `cargo run -- make:migration create_customers_table` | Creates a migration |
| `cargo run -- route:list` | Lists routes; the four fragment and Linker routes live under `/{prefix}/…`, FileDrop's six under `/file-drop/…` |
| `cargo run -- cache:clear` | Clears the cache: **this clears every in-progress Linker instance** |
| `cargo run -- key:generate` | Generates `APP_KEY`: **the endpoint prefix and every signed URL change** |
| `cargo run -- list` | Every command |

### cg-component commands

The package commands `CgServiceProvider` registers:

| Command | Effect |
|---|---|
| `linker:list` | Lists Linker components, fragments and actions, and checks that the Rust and JS action tables match one to one. `--methods` shows each component's exposed methods and allowed referers; `--health` checks configuration, endpoints and the cache store; `--json` prints JSON |
| `make:linker Order` | Creates `src/cg/order.rs` and registers it in `src/cg/mod.rs`. `--stateless`, `--methods=submit,cancel`, `--alias=order` |
| `make:linker-action app.spinner target:string on:bool?` | Registers the action's spec in Rust and generates its `registerLinkerAction` in JS. `--dry-run` only shows the plan |
| `component:list` | Lists the component catalog. `--category field`, `--search upload`, `--json` |
| `component:lint` | Checks that every component is registered, has a template function and an `impl Component` |
| `make:component MetricCard` | Creates a component skeleton and adds it to the catalog. `--type=component\|field\|action` |
| `make:file-drop Files` | Creates a "my files" page: a handler and a template, registered in `src/http/handlers/mod.rs`. `--title`, `--dry-run` |
| `filedrop:prune` | Removes the temp files of interrupted FileDrop uploads (scheduled hourly). `--minutes=60` |

## Tests and checks

```bash
cargo test --workspace
```

```bash
DB_CONNECTION=sqlite DATABASE_URL='sqlite::memory:' cargo test --workspace
```

```bash
cargo test -p cg-component --test php_parity
```

```bash
cargo clippy --workspace --all-targets
```

```bash
npm run build
```

```bash
npm run types:check
```

## Syncing

```bash
python3 scripts/sync-php-assets.py /path/to/CGWebFramework
```

See [Syncing with the PHP project](./sync).

## This wiki

```bash
cd wiki && npm install && npm run dev
```

```bash
cd wiki && npm run build
```

`build` checks for dead links; to deploy under a subpath, set `WIKI_BASE=/path/`.

## Audits

Run this when a PR touches Linker, fragments or actions:

```bash
cargo run -- linker:list --methods
```

- **Attack surface**: every listed component and its `METHODS` is an entry point the browser can call. When a PR adds a method → review its authorization and validation ([checklist](/en/security/checklist)). The referer column is `ALLOWS_REFERER_URLS`; "不設限" (unrestricted) means any page may call it.
- **Fragment allow list**: the names registered with `render::register`.
- **Actions**: Rust's `BUILTIN_ACTIONS` and custom actions against JS's `registerLinkerAction`. When they differ the command exits non-zero and suggests `make:linker-action` to fill the gap, so it can run in CI as is.

Add the health checks before deploying:

```bash
cargo run -- linker:list --health
```

The command doesn't check these two; use grep:

### HTML output verbatim

```bash
grep -rnE 'Html::raw|\|safe' src resources/views
```

Make sure each value inserted there isn't user data, or has gone through `escape`.

### Debug output

```bash
grep -rn "dbg!\|eprintln!\|println!" src
```
