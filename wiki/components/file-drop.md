# FileDrop

分塊上傳、可續傳的拖放上傳區。檔案在選取後就分塊傳到伺服器，完成的檔案 id 會寫進隱藏欄位，隨表單一起送出。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_file_drop` | `cg_component::FileDrop` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-drop{rust}

## 樣板用法

```jinja
{{ cg_file_drop("attachments", id="attachments-drop", multiple=3, layout="grid", accept=["image/*", ".pdf"], max_size="20MB", locale="zh_TW") }}
```

函式簽名：

```text
cg_file_drop(name, id=, multiple=, layout=, behavior=, accept=[], max_size=, chunk=, concurrency=, /// preview=[image, video, audio], thumbnail=[w, h, fit], animate=, dropzone=, rename=, probe=, guard=, /// retry=[times, backoff], removed_field=, locale=, on={event: expression})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `zone` | `<div class="cg-filedrop-zone">` |
| `icon` | `<svg class="cg-filedrop-icon">` |
| `head` | `.cg-filedrop-head` （上方範例沒有輸出這一層） |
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

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 「我的檔案」頁

使用者上傳、檢視、移除自己檔案的頁面，有兩種現成做法。上傳在完成時就寫進資料表，移除也立刻生效，所以這種頁面不需要表單。

**一行產生**：在 app 裡產生 handler 與樣板，程式碼放在你的專案，可以自己改：

```bash
laravel make:file-drop Files
```

會建立 `src/http/handlers/files.rs`、`resources/views/files.html`，並在 `src/http/handlers/mod.rs` 加上 `pub mod files;`。照指令印出的提示把 `route.get("/files", files::index)` 加進需要登入的路由群組。`--title` 改頁面標題，`--dry-run` 只看計畫。

**直接用元件**：`FileLibrary` 載入使用者的檔案、顯示在上傳區，放進任何 `Schema`：

```rust
let user = auth.user().await?.or_abort(401)?;
let library = FileLibrary::for_user(&user).await?.grid().accept(["image/*", ".pdf"]);
Page::new("檔案").schema(Schema::entries().push(library))
```

`FileLibrary` 預設是表格版型，最多 100 個檔案（`.max_files(n)`）；其他設定用 `.configure(|drop| drop.chunk("2MB"))`。

## 放在表單裡

FileDrop 放進 `Schema::form()`，送出時欄位帶的是檔案 id（多檔時欄位名是 `attachments[]`）。用 `StoredFile::owned` 載入：它只回傳屬於這個使用者的檔案，別人的 id 或不存在的 id 會被略過：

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
    // 依 files 的 mime_type、size 再檢查一次，再存關聯
    Ok(Redirect::back())
}
```

編輯時把已附加的檔案顯示回去：`FileDrop::new("attachments").existing(&files)`。

## 運作與設定

不需要另外接線，`CgServiceProvider` 與 `cg_component::runtime::routes::<User>(route)` 已經帶上：

- **端點**：`/file-drop/init`、`chunk`、`complete`、`abort`、`remove`、`status`，規格與 PHP 版相同。上傳要登入；`remove` 只能刪自己的檔案。
- **資料表**：完成的檔案寫進 `file` 資料表（`cg_component::file_drop::StoredFile`），執行 `laravel migrate` 建立。
- **前端**：`resources/js/filedrop/` 與 `resources/css/filedrop.css` 由 `scripts/sync-php-assets.py` 從 PHP 專案同步，`site.js` / `site.css` 已引入。
- **清理**：中斷的分塊暫存檔由 `filedrop:prune` 每小時清掉。

| 環境變數 | 預設 | 說明 |
|---|---|---|
| `FILEDROP_DISK` | `public` | 完成的檔案存放的 disk |
| `FILEDROP_TEMP_PATH` | `storage/app/filedrop/tmp` | 上傳中分塊的暫存位置 |
| `FILEDROP_CAPACITY` | `8` | 同時處理的分塊數，超過時前端會稍候再傳 |
| `FILEDROP_PRUNE_AFTER` | `180` | 暫存檔保留分鐘數 |
| `APP_LOCALE` | `en` | session 沒有 `locale` 時的介面語言（`en`、`zh_TW`、`zh-HK`） |

反向代理與伺服器的請求大小上限只要容得下一個分塊（預設 1MB），不必開到整個檔案的大小。

## 可用方法

| 方法 |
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

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
