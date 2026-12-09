//! Component view cache, after Blade's compiled views.
//!
//! A cacheable template function (`cg_badge`, `cg_button`, …) renders the same markup for the same
//! arguments, so its output is kept by function name and arguments and later calls skip building
//! and rendering the component. Functions whose markup depends on the request (form fields with
//! old input and errors, `cg_head`, render tokens) or that draw random ids (Tooltip, Popover,
//! Toast) are never cached.
//!
//! Like `php artisan view:cache`, [`compile`] (the `view:cache` command) renders ahead of time
//! every component call in `resources/views` whose arguments are literals, and writes the result
//! to `storage/framework/views/cg-components.json`; `view:clear` deletes it. A running
//! application loads that file, checks it again at most once a second, and drops everything it
//! holds once the file is replaced or deleted, so both commands reach running servers. The file
//! is stamped with the executable's build, so markup from older component code is never served.
//!
//! `CG_VIEW_CACHE=false` turns the cache off.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, PoisonError, RwLock};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use laravel::config::Section;
use laravel::context::Context;
use laravel::view::minijinja::value::{Rest, ValueKind};
use laravel::view::minijinja::{Environment, Error, State, UndefinedBehavior, Value};
use serde::{Deserialize, Serialize};

/// Calls cached while the application runs, on top of the compiled ones. Reaching it starts the
/// learned calls over, so pages built from changing data can't grow the cache forever nor crowd
/// out the calls every page repeats, which come back on their next render.
const LEARNED_LIMIT: usize = 4096;
const CHECK_EVERY_MS: u64 = 1000;

/// Component view cache settings, from the environment.
#[derive(Clone, Debug, Section)]
pub struct ViewCacheConfig {
    /// Whether component template functions reuse markup rendered for the same arguments.
    #[env("CG_VIEW_CACHE", default = true)]
    pub enabled: bool,
}

#[derive(Default)]
struct Store {
    compiled: HashMap<String, String>,
    learned: HashMap<String, String>,
    file: Option<PathBuf>,
    loaded: Option<SystemTime>,
}

#[derive(Serialize, Deserialize)]
struct CacheFile {
    build: String,
    entries: HashMap<String, String>,
}

static STORE: LazyLock<RwLock<Store>> = LazyLock::new(RwLock::default);
static STARTED: LazyLock<Instant> = LazyLock::new(Instant::now);
static LAST_CHECK: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// While [`compile`] runs on this thread, the calls it renders, kept apart from the calls
    /// other threads of the process cache meanwhile.
    static COMPILING: RefCell<Option<HashMap<String, String>>> = const { RefCell::new(None) };
}

/// What [`compile`] found in the views.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CompileReport {
    pub templates: usize,
    pub calls: usize,
    pub cached: usize,
}

/// The compiled cache file of the application at `base`.
#[must_use]
pub fn path(base: &Path) -> PathBuf {
    base.join("storage/framework/views/cg-components.json")
}

/// Whether the running application caches component markup. Outside an application (a bare
/// MiniJinja environment in tests) the cache is in memory only and always on.
fn enabled() -> bool {
    Context::current().is_none() || laravel::config().section::<ViewCacheConfig>().enabled
}

/// Registers `function` under `name`, served from the cache when the arguments were seen before.
pub(crate) fn add_cached<F, Rv, Args>(environment: &mut Environment<'static>, name: &'static str, function: F)
where
    F: laravel::view::minijinja::functions::Function<Rv, Args>,
    Rv: laravel::view::minijinja::value::FunctionResult,
    Args: for<'a> laravel::view::minijinja::value::FunctionArgs<'a>,
{
    if !enabled() {
        environment.add_function(name, function);
        return;
    }
    if Context::current().is_some() {
        attach(path(&laravel::config().app.base_path));
    }
    let inner = Value::from_function(function);
    environment.add_function(name, move |state: &State, args: Rest<Value>| {
        call(name, &inner, state, &args)
    });
}

fn call(name: &str, inner: &Value, state: &State, args: &[Value]) -> Result<Value, Error> {
    let Some(key) = key(name, args) else {
        return inner.call(state, args);
    };
    if COMPILING.with_borrow(Option::is_some) {
        let rendered = inner.call(state, args)?;
        if rendered.is_safe()
            && let Some(markup) = rendered.as_str()
        {
            COMPILING.with_borrow_mut(|entries| entries.as_mut().map(|entries| entries.insert(key, markup.to_owned())));
        }
        return Ok(rendered);
    }
    refresh();
    if let Some(markup) = lookup(&key) {
        return Ok(Value::from_safe_string(markup));
    }
    let rendered = inner.call(state, args)?;
    if rendered.is_safe()
        && let Some(markup) = rendered.as_str()
    {
        let mut store = STORE.write().unwrap_or_else(PoisonError::into_inner);
        if store.learned.len() >= LEARNED_LIMIT {
            store.learned.clear();
        }
        store.learned.insert(key, markup.to_owned());
    }
    Ok(rendered)
}

fn lookup(key: &str) -> Option<String> {
    let store = STORE.read().unwrap_or_else(PoisonError::into_inner);
    store.compiled.get(key).or_else(|| store.learned.get(key)).cloned()
}

/// The function name and arguments as one string, `None` when an argument isn't plain data (a
/// callable, an iterator, a custom object) whose markup the cache can't vouch for, or a variable
/// the template wasn't given.
fn key(name: &str, args: &[Value]) -> Option<String> {
    let mut key = String::from(name);
    for arg in args {
        key.push('(');
        write_value(&mut key, arg)?;
        key.push(')');
    }
    Some(key)
}

fn write_value(out: &mut String, value: &Value) -> Option<()> {
    match value.kind() {
        ValueKind::None => out.push('n'),
        ValueKind::Bool => out.push(if value.is_true() { 't' } else { 'f' }),
        ValueKind::Number => {
            let _ = write!(out, "#{value};");
        }
        ValueKind::String => {
            let text = value.as_str()?;
            let _ = write!(out, "{}{}:{text}", if value.is_safe() { 'h' } else { 's' }, text.len());
        }
        ValueKind::Bytes => {
            let bytes = value.as_bytes()?;
            let _ = write!(out, "b{}:", bytes.len());
            for byte in bytes {
                let _ = write!(out, "{byte:02x}");
            }
        }
        ValueKind::Seq => {
            out.push('[');
            for item in value.try_iter().ok()? {
                write_value(out, &item)?;
                out.push(',');
            }
            out.push(']');
        }
        ValueKind::Map => {
            out.push('{');
            for item in value.try_iter().ok()? {
                write_value(out, &item)?;
                out.push('=');
                write_value(out, &value.get_item(&item).ok()?)?;
                out.push(',');
            }
            out.push('}');
        }
        _ => return None,
    }
    Some(())
}

fn now_ms() -> u64 {
    u64::try_from(STARTED.elapsed().as_millis()).unwrap_or(u64::MAX)
}

/// Uses the compiled cache file from now on, loading it if the cache had none yet.
fn attach(file: PathBuf) {
    {
        let store = STORE.read().unwrap_or_else(PoisonError::into_inner);
        if store.file.as_deref() == Some(file.as_path()) {
            return;
        }
    }
    let mut store = STORE.write().unwrap_or_else(PoisonError::into_inner);
    if store.file.as_deref() != Some(file.as_path()) {
        store.file = Some(file);
        reload(&mut store);
    }
}

/// Reloads the compiled cache when `view:cache` or `view:clear` changed its file.
fn refresh() {
    let now = now_ms();
    let last = LAST_CHECK.load(Ordering::Relaxed);
    if now.saturating_sub(last) < CHECK_EVERY_MS
        || LAST_CHECK
            .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
            .is_err()
    {
        return;
    }
    let (file, loaded) = {
        let store = STORE.read().unwrap_or_else(PoisonError::into_inner);
        match &store.file {
            Some(file) => (file.clone(), store.loaded),
            None => return,
        }
    };
    if modified(&file) != loaded {
        reload(&mut STORE.write().unwrap_or_else(PoisonError::into_inner));
    }
}

fn reload(store: &mut Store) {
    store.learned.clear();
    store.compiled.clear();
    store.loaded = None;
    let Some(file) = store.file.clone() else {
        return;
    };
    store.loaded = modified(&file);
    let Ok(contents) = std::fs::read_to_string(&file) else {
        return;
    };
    if let Ok(cache) = serde_json::from_str::<CacheFile>(&contents)
        && cache.build == build()
    {
        store.compiled = cache.entries;
    }
}

fn modified(file: &Path) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|metadata| metadata.modified()).ok()
}

/// Identifies the component code: the crate version and when the executable was built. The
/// `view:cache` command and the server run the same executable, so their stamps match until the
/// application is rebuilt.
fn build() -> String {
    let built = std::env::current_exe()
        .ok()
        .and_then(|exe| modified(&exe))
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map_or(0, |since| since.as_nanos());
    format!("{}+{built}", env!("CARGO_PKG_VERSION"))
}

/// Renders every component call in the `.html` templates under `views` whose arguments are
/// literals, and writes the markup to `file` in place of what it held. `configure` adds the
/// template functions, as [`crate::jinja::add_functions`] does.
///
/// # Errors
/// When the views can't be read or the cache file can't be written.
pub fn compile(
    views: &Path,
    file: &Path,
    configure: impl Fn(&mut Environment<'static>),
) -> std::io::Result<CompileReport> {
    let mut environment = Environment::new();
    environment.set_undefined_behavior(UndefinedBehavior::Strict);
    configure(&mut environment);
    let sources = templates(views)?
        .iter()
        .map(std::fs::read_to_string)
        .collect::<std::io::Result<Vec<_>>>()?;

    // Compile from scratch, without the old file, so calls removed from the views don't stay.
    COMPILING.set(Some(HashMap::new()));
    let mut report = CompileReport::default();
    for source in &sources {
        report.templates += 1;
        for expression in component_calls(source) {
            report.calls += 1;
            // A call reading a variable fails (`Strict`) or isn't cached (undefined argument), and is left
            // to the running application.
            let _ = environment
                .compile_expression(expression)
                .and_then(|compiled| compiled.eval(()));
        }
    }

    let entries = COMPILING.take().unwrap_or_default();
    report.cached = entries.len();
    if let Some(directory) = file.parent() {
        std::fs::create_dir_all(directory)?;
    }
    let cache = CacheFile {
        build: build(),
        entries,
    };
    std::fs::write(file, serde_json::to_string(&cache)?)?;
    Ok(report)
}

/// Deletes the compiled cache file. `false` when there was none.
///
/// # Errors
/// When the file exists but can't be deleted.
pub fn clear(file: &Path) -> std::io::Result<bool> {
    match std::fs::remove_file(file) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn templates(views: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    let mut pending = vec![views.to_path_buf()];
    while let Some(directory) = pending.pop() {
        for entry in std::fs::read_dir(&directory)? {
            let path = entry?.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|extension| extension == "html") {
                found.push(path);
            }
        }
    }
    found.sort();
    Ok(found)
}

/// The expressions of `{{ cg_…(…) }}` print tags. A tag ends at the first `}}` after which the
/// expression's brackets and quotes balance, so dict literals in arguments don't end it early.
fn component_calls(source: &str) -> Vec<&str> {
    let mut calls = Vec::new();
    let mut rest = source;
    while let Some(start) = rest.find("{{") {
        let body = &rest[start + 2..];
        let body = body.strip_prefix('-').unwrap_or(body);
        let Some(end) = expression_end(body) else {
            break;
        };
        let expression = body[..end].trim().trim_end_matches('-').trim();
        if expression.starts_with("cg_") {
            calls.push(expression);
        }
        rest = &body[end + 2..];
    }
    calls
}

fn expression_end(body: &str) -> Option<usize> {
    let mut depth = 0_i32;
    let mut quote = None;
    let mut escaped = false;
    for (index, character) in body.char_indices() {
        if let Some(open) = quote {
            if escaped {
                escaped = false;
            } else if character == '\\' {
                escaped = true;
            } else if character == open {
                quote = None;
            }
            continue;
        }
        match character {
            '"' | '\'' => quote = Some(character),
            '(' | '[' | '{' => depth += 1,
            ')' | ']' => depth -= 1,
            '}' if depth == 0 && body[index..].starts_with("}}") => return Some(index),
            '}' => depth -= 1,
            _ => {}
        }
    }
    None
}
