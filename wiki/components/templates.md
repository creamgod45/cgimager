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
| `cg_button(label, …)` | `color`、`size`、`variant`、`icon`、`icon_position`、`icon_only`、`disabled`、`type`、`name`、`value`、`attrs` | [Button](./button) |
| `cg_icon(name, …)` | `size`、`label`、`attrs` | [Icon](./icon) |
| `cg_head()` | — | 版型 `<head>` 用：CSRF、render token、端點 meta 標籤 |
| `cg_html_attrs()` | — | 版型 `<html>` 用：` data-cg-endpoints="m-…"` |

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

## 在樣板裡放 runtime 屬性

`runtime::render_object` 等函式在 handler 裡呼叫，轉成字串後傳進樣板：

```rust
view("page", data! {})
    .with_html("panel_attrs", Html::raw(runtime::render_object("panel", &[Allow::StateRead]).render(&[])))
```

```html
<section{{ panel_attrs }}>…</section>
```

`render(&[])` 的結果開頭已經有空白，樣板裡緊貼著標籤名稱寫。
