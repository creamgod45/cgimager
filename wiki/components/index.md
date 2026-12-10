# 元件總覽

cg-component 原本是 PHP（Laravel + Blade）的元件框架：伺服器端渲染 HTML、狀態放在 GET 查詢字串、沒有 JavaScript 也能用。Laravel for Rust 的樣板是 MiniJinja，不能跑 Blade，所以這裡的元件是 **Rust struct 自己輸出 HTML**，輸出結構跟 PHP 版一致，因此 `resources/css/cg-component.css` 與 JS 原封不動共用。

## 全部元件

每個元件一頁，都有 Rust 用法、樣板用法、實際輸出與可用方法。Rust 範例放在 `crates/cg-component/tests/wiki_examples.rs`，由測試編譯並執行。

### 基礎

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Badge](./badge) | `cg_badge` | 狀態與分類標籤。 |
| [Heading](./heading) | `cg_heading` | 標題與說明文字的群組。 |
| [Icon](./icon) | `cg_icon` | SVG 圖示。 |
| [Image](./image) | `cg_image` | 響應式圖片，預設延遲載入。 |
| [Label](./label) | `cg_label` | 表單欄位標籤。 |
| [Separator](./separator) | `cg_separator` | 水平或垂直的分隔線，可帶文字。 |
| [Stack](./stack) | `cg_stack` | 用 flex 排列子元件的容器。 |

### 動作

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Button](./button) | `cg_button` | 互動按鈕。 |
| [ButtonGroup](./button-group) | `cg_button_group` | 把相關按鈕排成一組。 |
| [DropdownMenu](./dropdown-menu) | `cg_dropdown_menu` | 以原生 `<details>` 實作的下拉選單，沒有 JavaScript 也能開合。 |
| [Link](./link) | `cg_link` | 套用按鈕樣式的超連結。 |

### 表單欄位

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Checkbox](./checkbox) | `cg_checkbox` | 核取方塊。 |
| [ColorPicker](./color-picker) | `cg_color_picker` | 色彩選擇器，可附常用色。 |
| [Combobox](./combobox) | `cg_combobox` | 可輸入搜尋的下拉選單。 |
| [DateInput](./date-input) | `cg_date_input` | 原生日期與時間輸入。 |
| [DatePicker](./date-picker) | `cg_date_picker` | 附月曆彈窗的日期選擇器。 |
| [FileDrop](./file-drop) | `cg_file_drop` | 分塊上傳、可續傳的拖放上傳區。檔案在選取後就分塊傳到伺服器，完成的檔案 id 會寫進隱藏欄位，隨表單一起送出。 |
| [FileUpload](./file-upload) | `cg_file_upload` | 檔案上傳欄位，可限制類型、數量與大小。 |
| [RadioButton](./radio-button) | `cg_radio_button` | 單選按鈕。同一個 `name` 的按鈕互斥。 |
| [Rating](./rating) | `cg_rating` | 星級評分。 |
| [RichTextEditor](./rich-text-editor) | `cg_rich_text_editor` | 富文字編輯器。 |
| [SearchInput](./search-input) | `cg_search_input` | 搜尋輸入框，可清除、可帶送出按鈕。 |
| [SegmentedControl](./segmented-control) | `cg_segmented_control` | 分段式單選控制項。 |
| [Select](./select) | `cg_select` | 原生下拉選擇，支援多選。 |
| [Slider](./slider) | `cg_slider` | 數值範圍滑桿。 |
| [TextArea](./text-area) | `cg_text_area` | 多行文字輸入。 |
| [TextInput](./text-input) | `cg_text_input` | 單行文字輸入，`input_type` 決定是 text、email、number 等。 |
| [Toggle](./toggle) | `cg_toggle` | 開關切換。 |

### 資料呈現

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Accordion](./accordion) | `cg_accordion` | 以原生 `<details>` 實作的折疊面板。 |
| [Chart](./chart) | `cg_chart` | 圖表（amCharts／Chart.js），資料直接內嵌在 HTML。 |
| [ItemList](./item-list) | `cg_item_list` | 結構化的項目清單，可帶說明、連結與圖示。 |
| [Table](./table) | `cg_table` | 資料表，支援排序連結、分頁與空狀態。 |
| [Tabs](./tabs) | `cg_tabs` | 頁籤切換。 |
| [TreeView](./tree-view) | `cg_tree_view` | 階層樹狀清單。 |

### 回饋

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Alert](./alert) | `cg_alert` | 內嵌的警示與狀態訊息。 |
| [Callout](./callout) | `cg_callout` | 放在內容旁的補充說明區塊。 |
| [Toast](./toast) | `cg_toast` | 浮動通知，可設定停留時間。 |

### 導覽

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Breadcrumbs](./breadcrumbs) | `cg_breadcrumbs` | 麵包屑路徑。 |
| [Navigation](./navigation) | `cg_navigation` | 可巢狀的主導覽選單。 |
| [Pagination](./pagination) | `cg_pagination` | 分頁連結，頁碼放在查詢字串，沒有 JavaScript 也能用。 |

### 狀態

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [ProgressBar](./progress-bar) | `cg_progress_bar` | 線性進度條。 |
| [ProgressIndicator](./progress-indicator) | `cg_progress_indicator` | 環形進度指示器。 |
| [Skeleton](./skeleton) | `cg_skeleton` | 載入中的骨架佔位。 |
| [Spinner](./spinner) | `cg_spinner` | 旋轉的載入指示器。 |
| [Stepper](./stepper) | `cg_stepper` | 多步驟流程的進度條。 |

### 內容

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Avatar](./avatar) | `cg_avatar` | 使用者頭像，可帶狀態點。 |
| [Card](./card) | `cg_card` | 卡片容器，可帶標題、說明、圖片與動作。 |
| [Carousel](./carousel) | `cg_carousel` | 多張內容的輪播。 |
| [File](./file) | `cg_file` | 檔案下載資訊卡。 |
| [Quote](./quote) | `cg_quote` | 引言與出處。 |
| [Sound](./sound) | `cg_sound` | 音訊播放器，可附逐字稿。 |
| [Video](./video) | `cg_video` | 影片播放器，可附字幕軌。 |

### 浮層

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Drawer](./drawer) | `cg_drawer` | 從左右側滑出的抽屜視窗。 |
| [Modal](./modal) | `cg_modal` | 彈出的對話視窗。 |
| [Popover](./popover) | `cg_popover` | 定位在觸發元件旁的浮動內容。 |
| [Tooltip](./tooltip) | `cg_tooltip` | 懸停或聚焦時出現的提示。 |

### 頁面結構

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [Cluster](./cluster) | `cg_cluster` | 多個 Page 共用一組導覽，並顯示作用中的頁面。 |
| [FieldSet](./field-set) | `cg_field_set` | 把相關欄位包成一組，附圖例標題。 |
| [Footer](./footer) | `cg_footer` | 頁面頁尾。 |
| [Header](./header) | `cg_header` | 頁面頁首，含品牌與導覽。 |
| [Hero](./hero) | `cg_hero` | 首頁的主視覺區塊。 |
| [Page](./page) | `cg_page` | 有標題的頁面，由多個 Schema 組成；`schemas([...])` 一次放多個。 |
| [Schema](./schema) | `cg_schema` | 把元件分組：`entries`、`actions` 或 `form`（含 CSRF 與方法偽裝）。`push` 一次可以放多個元件：tuple 放不同型別，陣列或 `Vec` 放同型別。 |

### 無障礙

| 元件 | 樣板函式 | 說明 |
|---|---|---|
| [SkipLink](./skip-link) | `cg_skip_link` | 讓鍵盤使用者跳到主要內容的連結。 |
| [VisuallyHidden](./visually-hidden) | `cg_visually_hidden` | 只給螢幕閱讀器讀的文字。 |

## 兩種用法

### 在 Rust 裡建構

```rust
use cg_component::{Badge, Button, ButtonType, Color, Component};
use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    let status = Badge::new("已付款").color(Color::Success).icon("check").render();
    let save = Button::new("儲存").icon("check").button_type(ButtonType::Submit).render();

    view("orders.show", ()).with_html("status", status).with_html("save", save)
}
```

- `render()` 回傳 Laravel 的 `Html`。用 `View::with_html` 傳進樣板才不會被跳脫，也可以直接當成回應回傳，或放進另一段 HTML（`html.as_str()`）。
- 顏色、尺寸、樣式是 enum，打錯在編譯期就會發現。
- PHP 版會丟例外的規則（例如 icon-only 按鈕沒有 icon、不存在的 icon 名稱），Rust 版會 **panic**。用 `Button::validate()` 可以先檢查。

### 在樣板裡呼叫

```jinja
{{ cg_badge("Draft", color="warning", icon="warning") }}
{{ cg_button("下一步", variant="outline", icon="chevron-right", icon_position="after") }}
{{ cg_button("關閉", variant="ghost", color="neutral", size="sm", icon="x", icon_only=true) }}
{{ cg_icon("info", size="lg", label="說明") }}
```

文字一律跳脫，只有標成 safe 的值（`|safe`、`caller()`）會當成 HTML。不認得的參數、不合法的選項值直接回樣板錯誤，不會被默默忽略。完整參數見[樣板函式與屬性](./templates)。

## 共用的選項

| 型別 | 值 | 用在 |
|---|---|---|
| `Color` | `Neutral` `Primary` `Success` `Warning` `Danger` `Info` | Badge（預設 `Neutral`）、Button（預設 `Primary`） |
| `Size` | `Sm` `Md` `Lg` | Badge、Button（預設 `Md`） |
| `Variant` | `Solid` `Outline` `Ghost` | Button（預設 `Solid`） |
| `IconSize` | `Xs` `Sm` `Md` `Lg` `Xl` | Icon（預設 `Md`；當成 Badge / Button 的 icon 時是 `Sm`） |
| `IconPosition` | `Before` `After` | Button |
| `ButtonType` | `Button` `Submit` `Reset` | Button（預設 `Button`） |

每個 enum 都有 `as_str()`、`ALL`、`Display` 與 `FromStr`（樣板用小寫字串，例如 `"warning"`）。`FromStr` 失敗的訊息會列出可用值。

## 共用的屬性 API

每個元件都有：

```rust
Badge::new("x")
    .class("ml-2 shrink-0")                       // 追加 class
    .attribute("data-state-text", "matchCount")   // 單一屬性
    .attributes(runtime::render_object(...));     // 合併一組 Attributes
```

規則跟 PHP 的 `HasAttributes` 一樣：元件自己的 class 在前、你的 class 在後；其他屬性依設定順序；同名屬性後設的蓋掉先設的；`true` 輸出 `name=""`、`false` 不輸出。屬性名稱要符合 `^[A-Za-z_:][A-Za-z0-9:._-]*$`，不合法時 panic。見[樣板函式與屬性](./templates#attributes)。

## 沒有 JavaScript 也能用

元件輸出的是純 HTML：Badge、Icon 沒有行為；Button 是真的 `<button>`，`type="submit"` 在沒有 JS 時照常送出表單。互動（片段渲染、Linker）是在這之上的漸進增強。頁面狀態放在 GET 查詢字串，例如篩選表單用 `method="GET"`，重新整理與分享網址都能保留狀態。
