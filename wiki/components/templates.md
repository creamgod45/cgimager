# 樣板函式與屬性

## 註冊

樣板函式由 `cg_component::register` 加進 MiniJinja（樣板專案已經做好）：

```rust
// src/app.rs
.with_views(|views, _| {
    cg_component::register(views);
})
```

只有一個裸的 MiniJinja `Environment` 時（例如測試），用 `cg_component::jinja::add_functions(&mut env)`。

## 函式一覽

| 函式 | 參數 | 輸出 |
| --- | --- | --- |
| `cg_badge(label, …)` | `color`、`size`、`icon`、`rounded`、`attrs` | [Badge](./badge) |
| `cg_button(label, …)` | `color`、`size`、`variant`、`icon`、`icon_position`、`icon_only`、`disabled`、`type`、`name`、`value`、`opens`、`closes`、`toggles`、`state_set`、`linker_call`、`linker_bind`、`attrs` | [Button](./button) |
| `cg_icon(name, …)` | `size`、`label`、`attrs` | [Icon](./icon) |
| `cg_slot(name)` | 只能寫成 `{% call cg_slot("footer") %}…{% endcall %}`，放在容器元件的 call 區塊裡 | 把內容放進該元件的具名 slot，見[用 call 區塊放內容](#用-call-區塊放內容) |
| `cg_head()` | — | 版型 `<head>` 用：CSRF、render token、端點 meta 標籤 |
| `cg_html_attrs()` | — | 版型 `<html>` 用：` data-cg-endpoints="m-…"` |
| `cg_render_object(name, allow)` | `allow`：`render`、`state:read`、`state:write` 的清單 | PHP `@renderObject`：` data-render-blade-object="…" data-render-allow="…"` |
| `cg_linker_bind(bindings)` | `bindings`：多組 `{on, call, args, value, extra, debounce, prevent, confirm}` 陣列 | PHP `@linkerBind`：` data-linker-bind="[…]"` |

`cg_head()` 與 `cg_html_attrs()` 輸出的是 `share_head` 中介層為這個請求準備的值；沒有經過那個中介層（例如非 GET、AJAX 請求）時輸出空字串。

## 跳脫

- 文字一律跳脫，規則跟 PHP 的 `e()` 相同（`&` `<` `>` `"` `'` → `&amp;` `&lt;` `&gt;` `&quot;` `&#039;`），輸出跟 Blade 逐字元一致。
- 只有標成 safe 的值當成 HTML：`|safe` 過濾器、`caller()` 的輸出、其他樣板函式的回傳值。

```jinja
{{ cg_badge("<b>Bold</b>") }}            {# 顯示 <b>Bold</b> 這幾個字 #}
{{ cg_badge("<b>Bold</b>"|safe) }}       {# 粗體；只對你自己寫死的字串這樣做 #}

{% call cg_button_with_body() %}…{% endcall %}   {# 自訂 macro 用 caller() 也算 safe #}
```

從 Rust 傳進來的元件 HTML 用 `View::with_html(name, html)`，樣板裡直接 `{{ name }}`，不會被二次跳脫。

## 嚴格的參數

- **不認得的參數直接報錯**（`kwargs.assert_all_used()`），打錯 `colour=` 不會被默默忽略。
- 選項值不合法時，錯誤訊息列出可用值：`color 不支援 [red]；可用：neutral, primary, success, warning, danger, info。`
- icon 名稱沒註冊、icon-only 沒有 icon 等規則，回樣板錯誤（Rust builder 則是 panic）。

開發時樣板錯誤會顯示在錯誤頁上；`APP_DEBUG=false` 時使用者只看到 500。

## attrs

`attrs` 是 map，規則跟 PHP 的 `attributes()` 一樣：

```jinja
{{ cg_button("送出", attrs={
    "class": ["w-full", "mt-4"],
    "data-linker-call": "save",
    "data-x": 1,
    "hidden": false,
    "autofocus": true,
    "title": none,
}) }}
```

| 值 | 輸出 |
|---|---|
| 字串、數字 | `name="值"`（跳脫） |
| `true` | `name=""` |
| `false`、`none` | 不輸出 |
| `class` 的字串或陣列 | 附加在元件自己的 class **後面** |
| 其他（map、陣列） | 樣板錯誤 |

屬性名稱要符合 `^[A-Za-z_:][A-Za-z0-9:._-]*$`（例如 `on click` 不行）。

## Attributes

Rust 端的同一套規則是 `cg_component::Attributes`，`runtime::render_object` 這類函式也回傳它：

```rust
use cg_component::{AttributeValue, Attributes};

let mut attrs = Attributes::default();
attrs.set("data-x", "1");
attrs.set("class", "extra more");     // class 會被拆開、附加
attrs.set("hidden", true);            // → hidden=""
attrs.set("data-x", "2");             // 同名：保留原位置、換值
attrs.set("skipped", false);          // 不輸出

assert_eq!(attrs.render(&["base"]), r#" class="base extra more" data-x="2" hidden="""#);
```

| 方法 | 說明 |
|---|---|
| `set(name, value)` | `value` 接 `&str`、`String`、`bool`、整數、`f64`；名稱不合法時 panic |
| `add_classes(iter)` | 追加多個 class，空字串略過 |
| `merge(other)` | 合併另一組；同名屬性用 `other` 的值 |
| `get(name)` | `Option<&AttributeValue>` |
| `render(default_classes)` | 輸出 ` class="預設 自訂" 其他="…"`，有東西時開頭帶一個空白 |

元件上的 `.attribute(..)`、`.class(..)`、`.attributes(..)` 都是包在這上面。順序規則：

1. 元件自己的 class（`render` 的參數）
2. 你加的 class，依加入順序
3. 其他屬性，依第一次設定的順序

## 用 call 區塊放內容

容器元件要放很多個元件時，可以直接把內容寫在 `{% call %}…{% endcall %}` 區塊裡，不必先用 `{% set %}` 組好再傳給 `body=`。區塊裡用 `cg_slot` 標出具名 slot，用法跟 Blade 的 `<x-slot name="footer">` 一樣：

```jinja
{% call cg_drawer("filters", side="right", title="篩選") %}
    {# 沒有標記的內容是預設 slot（body） #}
    {{ cg_text_input("q", label="關鍵字") }}
    {{ cg_date_input("from", label="開始日期") }}

    {# 具名 slot #}
    {% call cg_slot("footer") %}
        {{ cg_button("取消", variant="ghost", closes="filters") }}
        {{ cg_button("套用", type="submit") }}
    {% endcall %}
{% endcall %}
```

| 函式 | 預設 slot 放到 | 具名 slot |
|---|---|---|
| `cg_card` | 內容（`body`） | `actions` |
| `cg_modal`、`cg_drawer` | 內容（`body`） | `footer` |
| `cg_alert`、`cg_callout` | 訊息（`message`，有區塊時可以省略） | `actions` |
| `cg_popover` | 內容（第二個參數 `body`，有區塊時可以省略） | — |
| `cg_field_set`、`cg_stack`、`cg_schema` | 子內容（跟 `items=` 一樣） | — |

區塊裡可以用迴圈、外層變數，也可以再包另一個容器元件。`cg_slot` 一律交給最近的那一層，所以卡片的 `actions` 不會跑到外面抽屜的 `footer`。

不用區塊時，`cg_modal` / `cg_drawer` 也可以用 `footer=` 傳底部內容，通常搭配 `{% set %}`：

```jinja
{% set actions %}{{ cg_button("取消") }}{{ cg_button("套用", type="submit") }}{% endset %}
{{ cg_drawer("filters", title="篩選", body=fields, footer=actions) }}
```

規則：

| 情況 | 結果 |
|---|---|
| 同時給參數（`body=`、`message`、`items=`）和區塊裡的預設內容 | 錯誤，內容不會被默默蓋掉。區塊裡只放具名 slot 時，`body=` 照常可用 |
| 同一個具名 slot 出現多次 | 依出現順序接在一起 |
| `cg_slot` 名稱打錯 | 錯誤，列出這個元件的具名 slot |
| `cg_slot` 放在容器的 call 區塊外面，或寫成 `{{ cg_slot(...) }}` | 錯誤 |
| 對不接受區塊的函式用 call，例如 `{% call cg_badge(…) %}` | 錯誤，列出接受區塊的函式 |
| 區塊只有空白 | 視為沒有內容 |

- 區塊只執行一次。具名 slot 在原位置不輸出任何東西。
- 區塊內容當成 HTML 放進元件，跟 `{% set %}` 擷取的內容一樣。區塊裡用 `{{ }}` 輸出的一般變數照樣會跳脫。
- 想把同一段內容用在很多頁，用 `{% macro %}` 定義，再在區塊裡呼叫。
- 這裡的「slot」是放內容的位置。上一節的 `slot_class` / `slots={…}` 是「調整內層樣式」的插入點，兩者不同。

## 調整內層樣式

`class` 只加在元件的根元素。卡片的標題列、視窗的面板、欄位的外框這些內層，要用插入點（slot）加 class，通常是 Tailwind utility：

```rust
use cg_component::{Card, Component};

let html = Card::titled("訂單")
    .description("近 30 天")
    .slot_class("header", "px-6 bg-gray-50")
    .slot_class("title", "text-xl")
    .slot_class("header", "py-2")          // 同一個插入點可以再加
    .render();
// <div class="cg-card__header px-6 bg-gray-50 py-2">…<h3 class="cg-card__title text-xl">…
```

樣板用 `slots`，值是字串或字串陣列：

```jinja
{{ cg_card(title="訂單", slots={"header": "px-6 bg-gray-50", "title": ["text-xl", "font-bold"]}) }}
```

每個元件有哪些插入點、各自加在哪個元素，寫在該元件頁的「調整內層樣式」，Rust 端也可以讀 `Card::SLOTS`（`(插入點, 對應 class)` 的清單）。

| 情況 | 結果 |
|---|---|
| 插入點名稱打錯 | Rust 的 `slot_class` panic，訊息列出可用的插入點；樣板回傳錯誤。想自己處理錯誤用 `Slotted::try_slot_class`（要 `use cg_component::Slotted`） |
| `slots` 不是 map，或值不是字串／字串陣列 | 樣板錯誤 |
| 沒有設定任何插入點 | 輸出跟 PHP 版完全相同 |

運作方式與注意事項：

- 元件渲染完後，class 會加到每個帶有該層 class（例如 `cg-card__header`）的元素上。重複出現的層（每個分頁、每一列、每顆星）都會加到。
- 同種元件包在裡面時（卡片裡的卡片），裡面那個不受影響。其他元件不會被跳過，所以少數插入點刻意指向子元件，例如 ButtonGroup 的 `button`。
- 只有伺服器輸出的元素會加到。之後由 JavaScript 產生的元素（FileDrop 的檔案列表項目、Linker 回應才建立的 Toast）不會。
- 表單欄位的 `class` 加在輸入框本身，外層 `<div class="cg-field">` 用 `field` 插入點，標籤用 `label`。
- `resources/css/site.css` 用 `@import './cg-component.css' layer(components);` 把元件樣式放進 `components` layer，Tailwind 的 utility 才蓋得過元件自己的樣式。從舊專案升級時，記得把這行一起改掉。
- Tailwind 只產生它在原始碼裡看得到的 class（`site.css` 的 `@source` 掃 `src/` 和 `resources/views/`）。請寫完整的 class 名稱，不要用字串拼出來。

## 在樣板裡放 runtime 屬性

render object（PHP 的 `@renderObject`）直接在樣板裡寫：

```html
<section{{ cg_render_object("tickets", ["state:read", "state:write"]) }}>…</section>
```

`allow` 也可以寫成關鍵字參數 `allow=[...]`。不認得的權限會讓樣板渲染失敗，訊息跟 Rust 的 `Allow` 一樣。

其他 runtime 屬性（`render_trigger`、`render_auto` 等）沒有樣板函式，要在 handler 裡呼叫，轉成字串後傳進樣板：

```rust
view("page", data! {})
    .with_html("panel_attrs", Html::raw(runtime::render_object("panel", &[Allow::StateRead]).render(&[])))
```

```html
<section{{ panel_attrs }}>…</section>
```

`render(&[])` 的結果開頭已經有空白，樣板裡緊貼著標籤名稱寫。
