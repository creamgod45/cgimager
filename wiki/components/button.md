# Button

`<button>` 動作。對應 PHP 的 `app/Component/Button/ButtonView.blade.php`，它建立在 PHP 的 `Action` 基底上，所以 class 是 `cg-action cg-button`。

## Rust

```rust
use cg_component::{Button, ButtonType, Color, Component, IconPosition, Size, Variant};

Button::new("儲存").icon("check").button_type(ButtonType::Submit).render();
Button::new("下一步").variant(Variant::Outline).icon("chevron-right").icon_position(IconPosition::After).render();
Button::new("關閉").variant(Variant::Ghost).color(Color::Neutral).size(Size::Sm).icon("x").icon_only(None).render();
Button::new("刪除").disabled(true).name("action").value("delete").render();
```

| 方法 | 預設 | 說明 |
|---|---|---|
| `Button::new(label)` | — | `&str` / `String`（跳脫）或 `Html` |
| `.color(Color)` | `Primary` | `cg-action--{color}` |
| `.size(Size)` | `Md` | `cg-action--{size}` |
| `.variant(Variant)` | `Solid` | `cg-action--{variant}` |
| `.icon(name 或 Icon)` | 無 | 字串變成 `Sm` 的 `Icon` |
| `.icon_position(IconPosition)` | `Before` | icon 在 label 前或後 |
| `.icon_only(Option<&str>)` | 否 | 只顯示 icon，label 視覺隱藏；參數是無障礙標籤，`None` 用 label 文字 |
| `.disabled(bool)` | `false` | 輸出 `disabled aria-disabled="true"` |
| `.button_type(ButtonType)` | `Button` | `type` 屬性 |
| `.name(..)` / `.value(..)` | 無 | 表單送出的值；`value` 接字串、數字、布林（`true` → `1`） |
| `.state_set(key, value)` | — | `data-state-set="key=<JSON>"`（PHP `stateSet`） |
| `.state_toggle(key)` | — | `data-state-toggle="key"` |
| `.opens_modal(key)` / `.closes_modal(key)` | — | `state_set(key, true / false)` |
| `.validate()` | — | 先檢查 PHP 會丟例外的規則，回 `Result<(), String>` |
| `.class(...)` / `.attribute(...)` / `.attributes(...)` | — | 見[樣板函式與屬性](./templates#attributes) |

### 會 panic 的情況

跟 PHP 會丟例外的地方一樣，`render()` 前會跑 `validate()`：

| 規則 | 訊息 |
|---|---|
| `icon_only` 沒有 icon | `iconOnly Action 必須設定 icon。` |
| `icon_only` 沒有純文字的無障礙標籤（label 是 `Html` 又沒給參數，或是空白） | `iconOnly Action 需要純文字 accessible label。` |
| `state_set` / `state_toggle` 的 key 不合法 | `不合法的 state key [...]` |
| icon 名稱沒註冊 | `沒有註冊的 Icon [...]` |

資料決定的按鈕（例如 label 來自使用者）先呼叫 `validate()`，失敗時改顯示別的東西，不要讓 handler panic。

## 樣板

```jinja
{{ cg_button("下一步", variant="outline", icon="chevron-right", icon_position="after") }}
{{ cg_button("關閉", variant="ghost", color="neutral", size="sm", icon="x", icon_only=true) }}
{{ cg_button("搜尋", icon="search", icon_only="搜尋客戶") }}
{{ cg_button("送出", type="submit", name="action", value="save", attrs={"class": "w-full"}) }}
```

| 參數 | 值 |
|---|---|
| `label`（第一個） | 文字；safe 值當成 HTML |
| `color` / `size` / `variant` | 同 Rust，小寫字串 |
| `icon` | 已註冊的 icon 名稱 |
| `icon_position` | `before` / `after` |
| `icon_only` | `true`（用 label 當無障礙標籤）或字串（無障礙標籤） |
| `disabled` | 布林 |
| `type` | `button` / `submit` / `reset` |
| `name` / `value` | 字串；`value` 給布林時輸出 `1` / `0` |
| `attrs` | map |

違反上面那些規則時，樣板函式回樣板錯誤（不會 panic）。

## 輸出

```html
<button class="cg-action cg-button cg-action--ghost cg-action--neutral cg-action--sm cg-action--icon-only"
        data-component="button" type="button" aria-label="關閉">
    <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="x" … aria-hidden="true">…</svg>
    <span class="cg-action__label cg-visually-hidden">關閉</span>
</button>
```

- 屬性順序：`class`、你加的屬性、`data-component`、`type`、`name`、`value`、`disabled`、`aria-label`。比對 snapshot 時不看屬性順序。
- icon-only 的 label 仍然在 DOM 裡（`cg-visually-hidden`），螢幕閱讀器讀得到；`aria-label` 也一起輸出。

## 搭配片段渲染與 Linker

Button 是互動屬性最常掛的地方：

```rust
// 點擊重畫片段
Button::new("重新整理")
    .variant(Variant::Outline)
    .attributes(runtime::render_trigger("clock", RenderMethod::Components, Some("#clock"), &[]));

// 呼叫 Linker 方法並確認
Button::new("歸零")
    .variant(Variant::Ghost)
    .color(Color::Danger)
    .attribute("data-linker-call", "reset")
    .attribute("data-linker-confirm", "確定歸零？");

// 收整張表單送出（放在送出鈕上）
Button::new("打招呼")
    .button_type(ButtonType::Submit)
    .attribute("data-linker-call", "greet")
    .attribute("data-linker-args", "form");
```

都取自範例專案的 `src/http/handlers/runtime_demo.rs`。

## 切換客戶端狀態

```rust
Button::new("清單").state_set("tab", "list");      // data-state-set="tab=&quot;list&quot;"
Button::new("展開").state_toggle("open");
Button::new("編輯").opens_modal("editOpen");
```

值用 JSON 編碼，瀏覽器讀回來是字串 `"list"`、布林 `true`。要寫進全域 key 就在 key 前面加 `@`。按鈕要在有 `StateWrite` 的 render 物件裡。

## 測試

`tests/php_parity.rs`：`an_icon_button_matches_the_php_fields_snapshot`、`a_state_button_matches_the_php_interactions_snapshot`、`an_icon_only_button_matches_the_php_interactions_snapshot`。
