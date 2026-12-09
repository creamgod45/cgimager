# Source of truth for the per-component wiki pages (see gen_component_wiki.py).
#
# id, Rust struct, category, zh description, en description,
# names to `use` from cg_component, Rust statements (must bind `html`), MiniJinja example.
#
# Badge, Button and Icon have hand-written pages and are not generated.

C = []


def add(id, struct, category, zh, en, uses, code, jinja, notes_zh="", notes_en=""):
    C.append(dict(id=id, struct=struct, category=category, zh=zh, en=en, uses=uses, code=code.strip("\n"), jinja=jinja.strip("\n"),
                  notes_zh=notes_zh.strip("\n"), notes_en=notes_en.strip("\n")))


# ---------------------------------------------------------------- primitive
add("heading", "Heading", "primitive", "標題與說明文字的群組。", "A heading with an optional description.",
    "Component, Heading",
    'let html = Heading::new("訂單").level(2).description("近 30 天").render();',
    '{{ cg_heading("訂單", level=2, description="近 30 天") }}')

add("image", "Image", "primitive", "響應式圖片，預設延遲載入。", "A responsive image, lazy loaded by default.",
    "Component, Image",
    'let html = Image::new("/images/cover.jpg", "商品封面").dimensions(Some(640), Some(360)).fit("cover").render();',
    '{{ cg_image("/images/cover.jpg", alt="商品封面", width=640, height=360, fit="cover") }}')

add("label", "Label", "primitive", "表單欄位標籤。", "A form field label.",
    "Component, Label",
    'let html = Label::new("電子郵件").for_id("email").required(true).render();',
    '{{ cg_label("電子郵件", required=true) }}')

add("separator", "Separator", "primitive", "水平或垂直的分隔線，可帶文字。", "A horizontal or vertical divider, optionally labelled.",
    "Component, Separator",
    'let html = Separator::labeled("或").render();',
    '{{ cg_separator(label="或") }}')

add("stack", "Stack", "primitive", "用 flex 排列子元件的容器。", "A flex container that lays out its children.",
    "Badge, Component, Stack",
    '''let html = Stack::new()
    .direction("row")
    .gap("sm")
    .push((Badge::new("A"), Badge::new("B")))
    .render();''',
    '{{ cg_stack(items=[cg_badge("A"), cg_badge("B")], direction="row", gap="sm") }}')

# ------------------------------------------------------------------ action
add("button-group", "ButtonGroup", "action", "把相關按鈕排成一組。", "Groups related buttons.",
    "Button, ButtonGroup, Component",
    '''let html = ButtonGroup::new()
    .attached(true)
    .push([Button::new("上一頁"), Button::new("下一頁")])
    .render();''',
    '{{ cg_button_group(items=[cg_button("上一頁"), cg_button("下一頁")], attached=true) }}')

add("dropdown-menu", "DropdownMenu", "action", "以原生 `<details>` 實作的下拉選單，沒有 JavaScript 也能開合。", "A dropdown built on native `<details>`; it opens without JavaScript.",
    "Component, DropdownMenu, Link",
    '''let html = DropdownMenu::new("更多")
    .push(Link::new("編輯", "/orders/1/edit"))
    .push(Link::new("刪除", "/orders/1/delete"))
    .render();''',
    '{{ cg_dropdown_menu("更多", items=[cg_link("編輯", "/orders/1/edit"), cg_link("刪除", "/orders/1/delete")]) }}')

add("link", "Link", "action", "套用按鈕樣式的超連結。", "A hyperlink styled like a button.",
    "Component, Link",
    'let html = Link::new("說明文件", "/docs").new_tab(true).render();',
    '{{ cg_link("說明文件", "/docs", new_tab=true) }}')

# ------------------------------------------------------------------- field
add("checkbox", "Checkbox", "field", "核取方塊。", "A checkbox.",
    "Checkbox, Component",
    'let html = Checkbox::new("agree", "我同意服務條款").checked(true).render();',
    '{{ cg_checkbox("agree", label="我同意服務條款", checked=true) }}')

add("color-picker", "ColorPicker", "field", "色彩選擇器，可附常用色。", "A color picker with optional presets.",
    "ColorPicker, Component",
    'let html = ColorPicker::new("color", "主題色").value("#3b82f6").presets(["#3b82f6", "#10b981"]).render();',
    '{{ cg_color_picker("color", label="主題色", value="#3b82f6", presets=["#3b82f6", "#10b981"]) }}')

add("combobox", "Combobox", "field", "可輸入搜尋的下拉選單。", "A searchable dropdown.",
    "Combobox, ComboboxOption, Component",
    '''let html = Combobox::new("city", "城市")
    .options([ComboboxOption::new("tpe", "台北"), ComboboxOption::new("khh", "高雄")])
    .selected("tpe")
    .placeholder("選擇城市")
    .render();''',
    '{{ cg_combobox("city", label="城市", options=[{"value": "tpe", "label": "台北"}, {"value": "khh", "label": "高雄"}], selected="tpe") }}')

add("date-input", "DateInput", "field", "原生日期與時間輸入。", "A native date and time input.",
    "Component, DateInput",
    'let html = DateInput::new("birthday", "生日").mode("date").max("2026-12-31").render();',
    '{{ cg_date_input("birthday", label="生日", mode="date", max="2026-12-31") }}')

add("date-picker", "DatePicker", "field", "附月曆彈窗的日期選擇器。", "A date picker with a calendar popup.",
    "Component, DatePicker",
    'let html = DatePicker::new("start", "開始日").value("2026-12-07").clearable(true).render();',
    '{{ cg_date_picker("start", label="開始日", value="2026-12-07", clearable=true) }}')

add("file-upload", "FileUpload", "field", "檔案上傳欄位，可限制類型、數量與大小。", "A file upload field with type, count and size limits.",
    "Component, FileUpload",
    'let html = FileUpload::new("avatar", "頭像").accept("image/*").max_size_kb(2048).render();',
    '{{ cg_file_upload("avatar", label="頭像", accept="image/*", max_size_kb=2048) }}')

add("file-drop", "FileDrop", "field", "分塊上傳、可續傳的拖放上傳區。檔案在選取後就分塊傳到伺服器，完成的檔案 id 會寫進隱藏欄位，隨表單一起送出。", "A drag-and-drop upload area that sends files in resumable chunks. Files upload as soon as they are picked, and each finished file's id goes into a hidden field submitted with the form.",
    "Component, FileDrop",
    'let html = FileDrop::new("attachments").id("attachments-drop").multiple(3).grid().accept(["image/*", ".pdf"]).max_size("20MB").locale("zh_TW").render();',
    '{{ cg_file_drop("attachments", id="attachments-drop", multiple=3, layout="grid", accept=["image/*", ".pdf"], max_size="20MB", locale="zh_TW") }}',
    notes_zh="""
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
""",
    notes_en="""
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
""")

add("radio-button", "RadioButton", "field", "單選按鈕。同一個 `name` 的按鈕互斥。", "A radio button. Buttons sharing a `name` are exclusive.",
    "Component, RadioButton",
    'let html = RadioButton::new("plan", "pro", "專業版").checked(true).render();',
    '{{ cg_radio_button("plan", "pro", label="專業版", checked=true) }}')

add("rating", "Rating", "field", "星級評分。", "A star rating.",
    "Component, Rating",
    'let html = Rating::new("score", "評分").max(5).value(4).render();',
    '{{ cg_rating("score", label="評分", max=5, value=4) }}')

add("rich-text-editor", "RichTextEditor", "field", "富文字編輯器。", "A rich text editor.",
    "Component, RichTextEditor",
    'let html = RichTextEditor::new("body", "內容").placeholder("輸入內容").height("md").render();',
    '{{ cg_rich_text_editor("body", label="內容", placeholder="輸入內容", height="md") }}')

add("search-input", "SearchInput", "field", "搜尋輸入框，可清除、可帶送出按鈕。", "A search box that can be cleared and can carry a submit button.",
    "Component, SearchInput",
    'let html = SearchInput::new("q", "搜尋").placeholder("關鍵字").clearable(true).render();',
    '{{ cg_search_input("q", label="搜尋", placeholder="關鍵字", clearable=true) }}')

add("segmented-control", "SegmentedControl", "field", "分段式單選控制項。", "A segmented single-choice control.",
    "Component, SegmentedControl",
    '''let html = SegmentedControl::new("view", "檢視")
    .options([("list", "清單"), ("grid", "格狀")])
    .selected("list")
    .render();''',
    '{{ cg_segmented_control("view", label="檢視", options=[{"value": "list", "label": "清單"}, {"value": "grid", "label": "格狀"}], selected="list") }}')

add("select", "Select", "field", "原生下拉選擇，支援多選。", "A native select, with multiple selection.",
    "Component, Select",
    '''let html = Select::new("role", "角色")
    .options([("admin", "管理員"), ("user", "一般使用者")])
    .selected("user")
    .render();''',
    '{{ cg_select("role", label="角色", options=[{"value": "admin", "label": "管理員"}, {"value": "user", "label": "一般使用者"}], selected="user") }}')

add("slider", "Slider", "field", "數值範圍滑桿。", "A numeric range slider.",
    "Component, Slider",
    'let html = Slider::new("volume", "音量").range(0.0, 100.0).value(40.0).show_value(true).render();',
    '{{ cg_slider("volume", label="音量", min=0, max=100, value=40, show_value=true) }}')

add("text-area", "TextArea", "field", "多行文字輸入。", "A multi-line text input.",
    "Component, TextArea",
    'let html = TextArea::new("note", "備註").rows(4).max_length(200).render();',
    '{{ cg_text_area("note", label="備註", rows=4, max_length=200) }}')

add("text-input", "TextInput", "field", "單行文字輸入，`input_type` 決定是 text、email、number 等。", "A single-line input; `input_type` picks text, email, number and so on.",
    "Component, TextInput",
    'let html = TextInput::new("email", "Email").input_type("email").placeholder("you@example.com").render();',
    '{{ cg_text_input("email", label="Email", type="email", placeholder="you@example.com") }}')

add("toggle", "Toggle", "field", "開關切換。", "A toggle switch.",
    "Component, Toggle",
    'let html = Toggle::new("notify", "接收通知").checked(true).color("success").render();',
    '{{ cg_toggle("notify", label="接收通知", checked=true, color="success") }}')

# -------------------------------------------------------------------- data
add("chart", "Chart", "data", "圖表（amCharts／Chart.js），資料直接內嵌在 HTML。", "A chart (amCharts / Chart.js) with its data embedded in the HTML.",
    "Chart, ChartSeries, Component",
    '''let html = Chart::new("sales")
    .chart_type("column")
    .title("月營收")
    .category_field("month")
    .push_series(ChartSeries::new("amount", "營收"))
    .data(vec![
        serde_json::json!({"month": "1 月", "amount": 120}),
        serde_json::json!({"month": "2 月", "amount": 180}),
    ])
    .render();''',
    '{{ cg_chart("sales", type="column", title="月營收", category_field="month", series=[{"field": "amount", "label": "營收"}], data=[{"month": "1 月", "amount": 120}, {"month": "2 月", "amount": 180}]) }}')

add("accordion", "Accordion", "data", "以原生 `<details>` 實作的折疊面板。", "Collapsible panels built on native `<details>`.",
    "Accordion, AccordionItem, Component",
    '''let html = Accordion::new()
    .push(AccordionItem::new("q1", "如何退貨？", "七天內可退貨。").open(true))
    .push(AccordionItem::new("q2", "運費怎麼算？", "滿千免運。"))
    .render();''',
    '{{ cg_accordion(items=[{"key": "q1", "label": "如何退貨？", "content": "七天內可退貨。", "open": true}, {"key": "q2", "label": "運費怎麼算？", "content": "滿千免運。"}]) }}')

add("item-list", "ItemList", "data", "結構化的項目清單，可帶說明、連結與圖示。", "A structured list with descriptions, links and icons.",
    "Component, ItemList, ListItem",
    '''let html = ItemList::new()
    .push(ListItem::new("a", "第一項").description("說明文字"))
    .push(ListItem::new("b", "第二項").url("/b"))
    .render();''',
    '{{ cg_item_list(items=[{"key": "a", "label": "第一項", "description": "說明文字"}, {"key": "b", "label": "第二項", "url": "/b"}]) }}')

add("table", "Table", "data", "資料表，支援排序連結、分頁與空狀態。", "A data table with sort links, pagination and an empty state.",
    "Component, Table, TableColumn, TableRow",
    '''let html = Table::new()
    .columns([TableColumn::new("id", "ID"), TableColumn::new("name", "姓名")])
    .rows([TableRow::new("1").cell("id", "1").cell("name", "王小明")])
    .striped(true)
    .render();''',
    '{{ cg_table(columns=[{"key": "id", "label": "ID"}, {"key": "name", "label": "姓名"}], rows=[{"key": "1", "id": 1, "name": "王小明"}], striped=true) }}')

add("tabs", "Tabs", "data", "頁籤切換。", "Tabbed content.",
    "Component, Tab, Tabs",
    '''let html = Tabs::new()
    .push(Tab::new("overview", "概覽", "概覽內容"))
    .push(Tab::new("settings", "設定", "設定內容"))
    .active("overview")
    .render();''',
    '{{ cg_tabs(tabs=[{"key": "overview", "label": "概覽", "content": "概覽內容"}, {"key": "settings", "label": "設定", "content": "設定內容"}], active="overview") }}')

add("tree-view", "TreeView", "data", "階層樹狀清單。", "A hierarchical tree.",
    "Component, TreeNode, TreeView",
    '''let html = TreeView::new()
    .push(TreeNode::new("src", "src").expanded(true).push(TreeNode::new("main", "main.rs")))
    .render();''',
    '{{ cg_tree_view(nodes=[{"key": "src", "label": "src", "expanded": true, "children": [{"key": "main", "label": "main.rs"}]}]) }}')

# ---------------------------------------------------------------- feedback
add("alert", "Alert", "feedback", "內嵌的警示與狀態訊息。", "An inline alert or status message.",
    "Alert, Component",
    'let html = Alert::new("儲存成功").success().title("完成").render();',
    '{{ cg_alert("儲存成功", title="完成", type="success") }}')

add("callout", "Callout", "feedback", "放在內容旁的補充說明區塊。", "A supplementary note set beside the content.",
    "Callout, Component",
    'let html = Callout::new("請先備份資料再升級。").warning().title("注意").render();',
    '{{ cg_callout("請先備份資料再升級。", title="注意", type="warning") }}')

add("toast", "Toast", "feedback", "浮動通知，可設定停留時間。", "A floating notification with a configurable timeout.",
    "Component, Toast",
    'let html = Toast::new("已複製到剪貼簿").success().timeout(3000).render();',
    '{{ cg_toast("已複製到剪貼簿", type="success", timeout=3000) }}')

# -------------------------------------------------------------- navigation
add("breadcrumbs", "Breadcrumbs", "navigation", "麵包屑路徑。", "A breadcrumb trail.",
    "BreadcrumbItem, Breadcrumbs, Component",
    '''let html = Breadcrumbs::new()
    .push(BreadcrumbItem::new("home", "首頁").url("/"))
    .push(BreadcrumbItem::new("orders", "訂單").current(true))
    .render();''',
    '{{ cg_breadcrumbs(items=[{"key": "home", "label": "首頁", "url": "/"}, {"key": "orders", "label": "訂單", "current": true}]) }}')

add("navigation", "Navigation", "navigation", "可巢狀的主導覽選單。", "A main navigation menu that can nest.",
    "Component, Navigation, NavigationItem",
    '''let html = Navigation::new()
    .push(NavigationItem::new("home", "首頁").url("/").current(true))
    .push(NavigationItem::new("settings", "設定").url("/settings"))
    .render();''',
    '{{ cg_navigation(items=[{"key": "home", "label": "首頁", "url": "/", "current": true}, {"key": "settings", "label": "設定", "url": "/settings"}]) }}')

add("pagination", "Pagination", "navigation", "分頁連結，頁碼放在查詢字串，沒有 JavaScript 也能用。", "Page links kept in the query string; works without JavaScript.",
    "Component, Pagination",
    'let html = Pagination::new(3, 10, "/orders").summary(21, 30, 100).render();',
    '{{ cg_pagination(3, 10, "/orders") }}')

# ------------------------------------------------------------------ status
add("progress-bar", "ProgressBar", "status", "線性進度條。", "A linear progress bar.",
    "Component, ProgressBar",
    'let html = ProgressBar::new("上傳進度").value(60.0).show_value(true).render();',
    '{{ cg_progress_bar("上傳進度", value=60, show_value=true) }}')

add("progress-indicator", "ProgressIndicator", "status", "環形進度指示器。", "A circular progress indicator.",
    "Component, ProgressIndicator",
    'let html = ProgressIndicator::new("完成度").value(75.0).show_value(true).render();',
    '{{ cg_progress_indicator("完成度", value=75, show_value=true) }}')

add("skeleton", "Skeleton", "status", "載入中的骨架佔位。", "A loading skeleton placeholder.",
    "Component, Skeleton",
    'let html = Skeleton::new("載入中").lines(3).render();',
    '{{ cg_skeleton(lines=3) }}')

add("spinner", "Spinner", "status", "旋轉的載入指示器。", "A spinning loading indicator.",
    "Component, Spinner",
    'let html = Spinner::new("載入中").size("lg").render();',
    '{{ cg_spinner(size="lg") }}')

add("stepper", "Stepper", "status", "多步驟流程的進度條。", "A progress tracker for multi-step flows.",
    "Component, Step, Stepper",
    '''let html = Stepper::new()
    .push(Step::new("cart", "購物車").complete())
    .push(Step::new("pay", "付款").current())
    .push(Step::new("done", "完成"))
    .active("pay")
    .render();''',
    '{{ cg_stepper(steps=[{"key": "cart", "label": "購物車", "status": "complete"}, {"key": "pay", "label": "付款", "status": "current"}, {"key": "done", "label": "完成"}], active="pay") }}')

# ----------------------------------------------------------------- content
add("avatar", "Avatar", "content", "使用者頭像，可帶狀態點。", "A user avatar with an optional status dot.",
    "Avatar, Component",
    'let html = Avatar::new("王小明").initials("王").size("lg").status("online").render();',
    '{{ cg_avatar("王小明", initials="王", size="lg", status="online") }}')

add("card", "Card", "content", "卡片容器，可帶標題、說明、圖片與動作。", "A card container with title, description, image and actions.",
    "Card, Component",
    'let html = Card::titled("方案").description("適合小型團隊").body("每月 NT$299").render();',
    '{{ cg_card(title="方案", description="適合小型團隊", body="每月 NT$299") }}')

add("carousel", "Carousel", "content", "多張內容的輪播。", "A carousel of slides.",
    "Carousel, CarouselSlide, Component",
    '''let html = Carousel::new()
    .push(CarouselSlide::new("a", "第一張"))
    .push(CarouselSlide::new("b", "第二張"))
    .active("a")
    .render();''',
    '{{ cg_carousel(slides=[{"key": "a", "content": "第一張"}, {"key": "b", "content": "第二張"}], active="a") }}')

add("file", "File", "content", "檔案下載資訊卡。", "A file download card.",
    "Component, File",
    'let html = File::new("報價單.pdf", "/files/quote.pdf").size_bytes(204_800).mime_type("application/pdf").render();',
    '{{ cg_file("報價單.pdf", "/files/quote.pdf", size_bytes=204800, mime_type="application/pdf") }}')

add("quote", "Quote", "content", "引言與出處。", "A quotation with its source.",
    "Component, Quote",
    'let html = Quote::new("簡單就是終極的複雜。").author("某位設計師").source("設計筆記", Some("/notes")).render();',
    '{{ cg_quote("簡單就是終極的複雜。", author="某位設計師", source="設計筆記", source_url="/notes") }}')

add("sound", "Sound", "content", "音訊播放器，可附逐字稿。", "An audio player with an optional transcript.",
    "Component, Sound",
    'let html = Sound::new("/audio/guide.mp3").label("導覽語音").render();',
    '{{ cg_sound("/audio/guide.mp3", label="導覽語音") }}')

add("video", "Video", "content", "影片播放器，可附字幕軌。", "A video player with optional caption tracks.",
    "Component, Video",
    'let html = Video::new("/video/intro.mp4").label("介紹影片").controls(true).render();',
    '{{ cg_video("/video/intro.mp4", label="介紹影片", controls=true) }}')

# ----------------------------------------------------------------- overlay
add("drawer", "Drawer", "overlay", "從左右側滑出的抽屜視窗。", "A drawer that slides in from the side.",
    "Component, Drawer",
    'let html = Drawer::new("filters").side("right").title("篩選").body("篩選條件放這裡").render();',
    '{{ cg_drawer("filters", side="right", title="篩選", body="篩選條件放這裡") }}')

add("modal", "Modal", "overlay", "彈出的對話視窗。", "A dialog window.",
    "Component, Modal",
    'let html = Modal::new("confirm").title("確認刪除").body("確定要刪除這筆資料嗎？").render();',
    '{{ cg_modal("confirm", title="確認刪除", body="確定要刪除這筆資料嗎？") }}')

add("popover", "Popover", "overlay", "定位在觸發元件旁的浮動內容。", "Floating content positioned next to its trigger.",
    "Button, Component, Popover",
    'let html = Popover::new(Button::new("說明"), "這是說明內容").title("提示").placement("bottom", "start").render();',
    '{{ cg_popover(cg_button("說明"), "這是說明內容", title="提示") }}')

add("tooltip", "Tooltip", "overlay", "懸停或聚焦時出現的提示。", "A hint shown on hover or focus.",
    "Button, Component, Tooltip",
    'let html = Tooltip::new(Button::new("?"), "點我看說明").placement("top").render();',
    '{{ cg_tooltip(cg_button("?"), "點我看說明", placement="top") }}')

# --------------------------------------------------------------- structure
add("schema", "Schema", "structure", "把元件分組：`entries`、`actions` 或 `form`（含 CSRF 與方法偽裝）。`push` 一次可以放多個元件：tuple 放不同型別，陣列或 `Vec` 放同型別。", "Groups components as `entries`, `actions` or a `form` (with CSRF and method spoofing). `push` takes several at once: a tuple for mixed types, an array or `Vec` for one type.",
    "Button, ButtonType, Component, Schema, Select, TextInput",
    '''let html = Schema::form()
    .method("PUT")
    .action("/users/1")
    .csrf(Some("token"))
    .push((
        TextInput::new("name", "姓名"),
        TextInput::new("email", "Email").input_type("email"),
        Select::new("role", "角色").options([("admin", "管理員"), ("user", "一般使用者")]),
        Button::new("儲存").button_type(ButtonType::Submit),
    ))
    .render();''',
    '{{ cg_schema(kind="form", method="PUT", action="/users/1", csrf="token", items=[cg_text_input("name", label="姓名"), cg_button("儲存", type="submit")]) }}')

add("page", "Page", "structure", "有標題的頁面，由多個 Schema 組成；`schemas([...])` 一次放多個。", "A titled page made of schemas; `schemas([...])` adds several at once.",
    "Badge, Button, Component, Page, Schema",
    '''let html = Page::new("使用者")
    .schemas([
        Schema::entries().push(Badge::new("3 位使用者")),
        Schema::actions().push((Button::new("新增"), Button::new("匯出"))),
    ])
    .render();''',
    '{{ cg_page(title="使用者", schemas=[cg_schema(items=[cg_badge("3 位使用者")])]) }}')

add("cluster", "Cluster", "structure", "多個 Page 共用一組導覽，並顯示作用中的頁面。", "Pages sharing one navigation and rendering the active page.",
    "Badge, Cluster, Component, Page, Schema",
    '''let html = Cluster::new("後台")
    .page(Page::new("使用者").schema(Schema::entries().push(Badge::new("3 位使用者"))))
    .page(Page::new("設定"))
    .active_page("使用者")
    .render();''',
    '{{ cg_cluster(label="後台", pages=[{"title": "使用者"}, {"title": "設定"}], active="使用者") }}')

add("field-set", "FieldSet", "structure", "把相關欄位包成一組，附圖例標題。", "Wraps related fields in a group with a legend.",
    "Component, FieldSet, TextInput",
    '''let html = FieldSet::new("聯絡方式")
    .push(TextInput::new("email", "Email"))
    .render();''',
    '{{ cg_field_set("聯絡方式", items=[cg_text_input("email", label="Email")]) }}')

add("footer", "Footer", "structure", "頁面頁尾。", "A page footer.",
    "Component, Footer",
    'let html = Footer::new().copyright("© 2026 Example").render();',
    '{{ cg_footer(copyright="© 2026 Example") }}')

add("header", "Header", "structure", "頁面頁首，含品牌與導覽。", "A page header with brand and navigation.",
    "Component, Header",
    'let html = Header::new().brand("Example", Some("/")).sticky(true).render();',
    '{{ cg_header(brand="Example", brand_url="/", sticky=true) }}')

add("hero", "Hero", "structure", "首頁的主視覺區塊。", "A landing-page hero.",
    "Component, Hero",
    'let html = Hero::new("歡迎").eyebrow("新功能").description("用後端物件拼出介面。").render();',
    '{{ cg_hero("歡迎", eyebrow="新功能", description="用後端物件拼出介面。") }}')

# ----------------------------------------------------------- accessibility
add("skip-link", "SkipLink", "accessibility", "讓鍵盤使用者跳到主要內容的連結。", "A link that lets keyboard users jump to the main content.",
    "Component, SkipLink",
    'let html = SkipLink::new("main-content").label("跳到主要內容").render();',
    '{{ cg_skip_link("main-content", label="跳到主要內容") }}')

add("visually-hidden", "VisuallyHidden", "accessibility", "只給螢幕閱讀器讀的文字。", "Text that only screen readers read.",
    "Component, VisuallyHidden",
    'let html = VisuallyHidden::new("螢幕閱讀器專用文字").render();',
    '{{ cg_visually_hidden("螢幕閱讀器專用文字") }}')

CATEGORIES = [
    ("primitive", "基礎", "Primitives"),
    ("action", "動作", "Actions"),
    ("field", "表單欄位", "Form Fields"),
    ("data", "資料呈現", "Data"),
    ("feedback", "回饋", "Feedback"),
    ("navigation", "導覽", "Navigation"),
    ("status", "狀態", "Status"),
    ("content", "內容", "Content"),
    ("overlay", "浮層", "Overlays"),
    ("structure", "頁面結構", "Structure"),
    ("accessibility", "無障礙", "Accessibility"),
]

# Hand-written pages, listed in the overview next to the generated ones.
MANUAL = [
    dict(id="icon", struct="Icon", category="primitive", zh="SVG 圖示。", en="An SVG icon.", template="cg_icon"),
    dict(id="badge", struct="Badge", category="primitive", zh="狀態與分類標籤。", en="A status or category label.", template="cg_badge"),
    dict(id="button", struct="Button", category="action", zh="互動按鈕。", en="An interactive button.", template="cg_button"),
]
