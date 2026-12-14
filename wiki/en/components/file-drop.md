# FileDrop

A drag-and-drop upload area that sends files in resumable chunks. Files upload as soon as they are picked, and each finished file's id goes into a hidden field submitted with the form.

| Category | Template function | Rust |
|---|---|---|
| Form Fields | `cg_file_drop` | `cg_component::FileDrop` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-drop{rust}

## Template usage

```jinja
{{ cg_file_drop("attachments", id="attachments-drop", multiple=3, layout="grid", accept=["image/*", ".pdf"], max_size="20MB", locale="zh_TW") }}
```

Signature:

```text
cg_file_drop(name, id=, multiple=, layout=, behavior=, accept=[], max_size=, chunk=, concurrency=, /// preview=[image, video, audio], thumbnail=[w, h, fit], animate=, dropzone=, rename=, probe=, guard=, /// retry=[times, backoff], removed_field=, locale=, on={event: expression})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-filedrop cg-filedrop--grid" id="attachments-drop" data-filedrop>
  <script type="application/json" data-filedrop-config>{"id":"attachments-drop","name":"attachments","layout":"grid","behavior":"auto","multiple":true,"maxFiles":3,"maxSize":20971520,"chunkSize":1048576,"concurrency":1,"accept":["image/*",".pdf"],"preview":{"image":true,"video":true,"audio":true},"thumbnail":{"width":160,"height":160,"fit":"cover"},"animate":true,"dropzone":true,"rename":true,"probe":true,"guard":"strict","retry":{"times":3,"backoff":600},"existing":[],"removedField":null,"template":null,"hooks":[],"extra":[],"endpoints":{"init":"/file-drop/init","chunk":"/file-drop/chunk","complete":"/file-drop/complete","abort":"/file-drop/abort","remove":"/file-drop/remove","status":"/file-drop/status"},"lang":{"drop":"把檔案拖進來，或","browse":"選擇檔案","upload":"開始上傳","upload_all":"全部上傳（:count）","cancel":"中斷","retry":"重試","remove":"移除","rename":"重新命名","rename_hint":"顯示名稱","empty":"尚未選擇檔案","queue":"佇列：:done / :total","columns":{"name":"檔名","size":"大小","status":"狀態","actions":"操作"},"status":{"idle":"待處理","invalid":"不符合條件","queued":"等待上傳","uploading":"上傳中","paused":"已暫停","finalizing":"處理中","done":"完成","failed":"失敗","cancelled":"已中斷"},"errors":{"too_many":"最多只能上傳 :max 個檔案","too_large":"檔案超過 :max","bad_type":"不支援的檔案格式","offset":"傳輸位置不同步，已自動續傳","network":"連線中斷","server":"伺服器錯誤（:status）","aborted":"已由使用者中斷"},"server_busy":"伺服器忙碌中，稍候繼續…","guard":{"blocked":"還有檔案正在上傳，請等待完成或先移除再送出。","blocked_failed":"有檔案上傳失敗，請重試或移除後再送出。"}}}</script>
  <div data-filedrop-inputs hidden>
  </div>
  <input type="file" class="cg-filedrop-input" data-filedrop-file multiple accept="image/*,.pdf" hidden>
  <div class="cg-filedrop-zone" data-filedrop-zone tabindex="0" role="button" aria-describedby="attachments-drop-hint">
    <svg class="cg-filedrop-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true">
      <path stroke-linecap="round" stroke-linejoin="round" d="M12 16V4m0 0L8 8m4-4 4 4M4 16v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-2"/>
    </svg>
    <p class="cg-filedrop-hint" id="attachments-drop-hint">
      把檔案拖進來，或
      <button type="button" class="cg-filedrop-browse" data-filedrop-browse>選擇檔案</button>
    </p>
  </div>
  <p class="cg-filedrop-notice" data-filedrop-notice role="status" aria-live="polite" hidden>
  </p>
  <div class="cg-filedrop-list" data-filedrop-list role="list">
    <p class="cg-filedrop-empty" data-filedrop-empty>尚未選擇檔案</p>
  </div>
  <div class="cg-filedrop-foot">
    <span class="cg-filedrop-queue" data-filedrop-queue aria-live="polite">
    </span>
    <button type="button" class="form-input-button fit" data-filedrop-browse data-filedrop-browse-fallback hidden>選擇檔案</button>
  </div>
</div>
```

## Styling inner layers

`class` (`attrs={"class": …}` in templates) only reaches the root element. To style an inner layer, add Tailwind classes with `slot_class(slot, classes)`, or `slots={slot: classes}` in templates, onto the elements below. Without them the output is exactly the PHP markup.

| Slot | Added to |
|---|---|
| `zone` | `<div class="cg-filedrop-zone">` |
| `icon` | `<svg class="cg-filedrop-icon">` |
| `head` | `.cg-filedrop-head` (not in the example above) |
| `hint` | `<p class="cg-filedrop-hint">` |
| `browse` | `<button class="cg-filedrop-browse">` |
| `notice` | `<p class="cg-filedrop-notice">` |
| `empty` | `<p class="cg-filedrop-empty">` |
| `queue` | `<span class="cg-filedrop-queue">` |
| `list` | `<div class="cg-filedrop-list">` |
| `foot` | `<div class="cg-filedrop-foot">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-drop-slots{rust}

```jinja
{{ cg_file_drop("attachments", id="attachments-drop", multiple=3, layout="grid", accept=["image/*", ".pdf"], max_size="20MB", locale="zh_TW", slots={"zone": "p-4", "icon": "size-5"}) }}
```

How it works and its caveats: [Template functions & attributes](./templates#styling-inner-layers).

## A "my files" page

A page where users upload, see and remove their own files has two ready-made forms. Uploads are recorded as they finish and removals take effect at once, so such a page needs no form.

**Generate it**: creates a handler and a template in your app, as code you own and can change:

```bash
laravel make:file-drop Files
```

It creates `src/http/handlers/files.rs` and `resources/views/files.html`, and adds `pub mod files;` to `src/http/handlers/mod.rs`. Following the hint it prints, add `route.get("/files", files::index)` to a route group that requires login. `--title` sets the page title, `--dry-run` only shows the plan.

**Use the component**: `FileLibrary` loads the user's files into an upload area that goes into any `Schema`:

```rust
let user = auth.user().await?.or_abort(401)?;
let library = FileLibrary::for_user(&user).await?.grid().accept(["image/*", ".pdf"]);
Page::new("Files").schema(Schema::entries().push(library))
```

`FileLibrary` uses the table layout and holds up to 100 files by default (`.max_files(n)`); reach any other setting with `.configure(|drop| drop.chunk("2MB"))`.

## In a form

Put FileDrop in a `Schema::form()`; the field submits file ids (`attachments[]` with several files). Load them with `StoredFile::owned`, which returns only the user's own files and skips other users' ids or ids that don't exist:

```rust
#[laravel::input]
#[validate(authenticated)]
pub struct StorePost {
    #[serde(default)]
    attachments: Vec<i64>,
}

pub async fn store(auth: Auth<User>, Valid(form): Valid<StorePost>) -> laravel::Result<Redirect> {
    let user = auth.user().await?.or_abort(401)?;
    let files = StoredFile::owned(&form.attachments, &user).await?;
    // Check each file's mime_type and size again, then store the association
    Ok(Redirect::back())
}
```

When editing, show attached files again with `FileDrop::new("attachments").existing(&files)`.

## How it works and settings

There is nothing to wire: `CgServiceProvider` and `cg_component::runtime::routes::<User>(route)` bring everything:

- **Endpoints**: `/file-drop/init`, `chunk`, `complete`, `abort`, `remove` and `status`, with the PHP contract. Uploading needs a logged-in user; `remove` only deletes the user's own files.
- **Table**: finished files are recorded in the `file` table (`cg_component::file_drop::StoredFile`); run `laravel migrate` to create it.
- **Frontend**: `resources/js/filedrop/` and `resources/css/filedrop.css` are synced from the PHP repository by `scripts/sync-php-assets.py` and imported by `site.js` / `site.css`.
- **Cleanup**: `filedrop:prune` removes interrupted chunk files every hour.

| Variable | Default | Meaning |
|---|---|---|
| `FILEDROP_DISK` | `public` | The disk finished files are stored on |
| `FILEDROP_TEMP_PATH` | `storage/app/filedrop/tmp` | Where chunks are kept while uploading |
| `FILEDROP_CAPACITY` | `8` | Chunks processed at once; above it the browser waits |
| `FILEDROP_PRUNE_AFTER` | `180` | Minutes a temp file is kept |
| `APP_LOCALE` | `en` | The interface language when the session has no `locale` (`en`, `zh_TW`, `zh-HK`) |

Request size limits in the reverse proxy and server only need to fit one chunk (1MB by default), not a whole file.

## Methods

| Method |
|---|
| `FileDrop::new(name: impl Into<String>)` |
| `.id(id: impl Into<String>)` |
| `.locale(locale: impl Into<String>)` |
| `.multiple(max: u64)` |
| `.single()` |
| `.layout(layout: &str)` |
| `.grid()` |
| `.table()` |
| `.card()` |
| `.tag()` |
| `.auto()` |
| `.manual()` |
| `.max_size(size: &str)` |
| `.chunk(size: &str)` |
| `.concurrency(count: u64)` |
| `.preview(image: bool, video: bool, audio: bool)` |
| `.thumbnail(width: u64, height: u64, fit: &str)` |
| `.animate(animate: bool)` |
| `.dropzone(dropzone: bool)` |
| `.dropzone_auto()` |
| `.rename(enabled: bool)` |
| `.probe(probe: bool)` |
| `.guard(mode: &str)` |
| `.unguarded()` |
| `.retry(times: u64, backoff_ms: u64)` |
| `.existing(files: impl IntoIterator<Item = &'a StoredFile>)` |
| `.removed_field(field: &str)` |
| `.on(event: &str, expression: &str)` |
| `.template(template: laravel::view::Html)` |
| `.to_json()` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
