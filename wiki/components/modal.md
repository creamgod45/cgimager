# Modal

彈出的對話視窗。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 浮層 | `cg_modal` | `cg_component::Modal` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#modal{rust}

## 樣板用法

```jinja
{{ cg_modal("confirm", title="確認刪除", body="確定要刪除這筆資料嗎？") }}
```

函式簽名：

```text
cg_modal(name, title=, description=, label=, variant=, body=, footer=, static_backdrop=, autofocus=, close_button=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 用 call 區塊放內容

要放很多個元件時，可以把內容直接寫在 `{% call %}…{% endcall %}` 區塊裡，輸出跟用參數傳入相同。

```jinja
{% call cg_modal("confirm-delete", title="刪除訂單") %}
    <p>刪除後無法復原。</p>
    {{ cg_text_input("reason", label="原因") }}
    {% call cg_slot("footer") %}
        {{ cg_button("取消", variant="ghost", closes="confirm-delete") }}
        {{ cg_button("刪除", color="danger") }}
    {% endcall %}
{% endcall %}
```

區塊裡用 `{% call cg_slot("名稱") %}…{% endcall %}` 標出具名 slot，其餘內容是預設 slot。這個元件的具名 slot：`footer`。

規則與注意事項見[樣板函式與屬性](./templates#用-call-區塊放內容)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-modal cg-modal--center" data-component="modal" data-modal="confirm" data-modal-variant="center" role="dialog" aria-modal="true" aria-labelledby="cg-modal-title-confirm" tabindex="-1" hidden="">
  <div class="cg-modal-backdrop" data-modal-dismiss>
  </div>
  <div class="cg-modal-panel" tabindex="-1">
    <header class="cg-modal-head">
      <div class="cg-modal-heading">
        <h2 class="cg-modal-title" id="cg-modal-title-confirm">確認刪除</h2>
      </div>
      <button class="cg-action cg-button cg-action--ghost cg-action--neutral cg-action--sm cg-action--icon-only cg-modal-close" data-state-set="confirm=false" data-component="button" type="button" aria-label="關閉">
        <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="x" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
          <path d="M6 6l12 12" />
          <path d="M18 6 6 18" />
        </svg>
        <span class="cg-action__label cg-visually-hidden">關閉</span>
      </button>
    </header>
    <div class="cg-modal-body" id="cg-modal-body-confirm">確定要刪除這筆資料嗎？</div>
  </div>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `backdrop` | `<div class="cg-modal-backdrop">` |
| `panel` | `<div class="cg-modal-panel">` |
| `head` | `<header class="cg-modal-head">` |
| `heading` | `<div class="cg-modal-heading">` |
| `title` | `<h2 class="cg-modal-title">` |
| `description` | `.cg-modal-description` （上方範例沒有輸出這一層） |
| `close` | `<button class="cg-modal-close">` |
| `body` | `<div class="cg-modal-body">` |
| `foot` | `.cg-modal-foot` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#modal-slots{rust}

```jinja
{{ cg_modal("confirm", title="確認刪除", body="確定要刪除這筆資料嗎？", slots={"backdrop": "p-4", "panel": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 打開、關閉與隱藏

開關是前端狀態，按下去不會發請求。Modal 的名稱就是狀態 key：寫入 `true` 打開，`false` 關閉。

Modal 必須放在有 `state:read` 的 render object 裡，否則打不開。要讓 Esc、點遮罩關閉，或讓頁面上的按鈕寫入狀態，還要有 `state:write`：

```html
<section{{ cg_render_object("tickets", ["state:read", "state:write"]) }}>
    {{ cg_button("開新工單", opens="newTicket") }}
    {{ cg_modal("newTicket", title="開新工單", body=form) }}
</section>
```

Button 和 Link 都能開關（樣板用 `opens` / `closes`）。Rust 端用同名 helper：

```rust
let modal = Modal::new("newTicket")
    .title("開新工單")
    .push_footer(Button::new("取消").closes_modal("newTicket"));
let open = modal.open_button("開新工單");   // = Button::new(..).opens_modal("newTicket")
```

| 要做的事 | 屬性 | Rust |
|---|---|---|
| 打開 | `opens="newTicket"` → `data-state-set="newTicket=true"` | `.opens_modal("newTicket")` |
| 關閉 | `closes="newTicket"` → `data-state-set="newTicket=false"` | `.closes_modal("newTicket")` |
| 切換任意布林 | `toggles="advanced"` → `data-state-toggle="advanced"` | `.state_toggle("advanced")` |
| 真值才顯示 | `data-state-show="advanced"` | `.attribute("data-state-show", "advanced")` |
| 值相符才顯示 | `data-state-is="step=2"` | `.attribute("data-state-is", "step=2")` |
| 不讓 Esc／遮罩關閉 | `data-modal-static` | `.static_backdrop(true)` |

Popover、Tabs、Carousel 也能用同樣方式從外面控制，見 [Button](./button#控制其他互動元件)。

由伺服器決定開關時（例如表單送出成功後關掉），在 Linker 方法回傳 `Action::state_set("tickets", "newTicket", false)`。第一個參數是 render object 的名稱。

## 可用方法

| 方法 |
|---|
| `Modal::new(name: impl Into<String>)` |
| `.title(title: impl Into<Content>)` |
| `.description(description: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.variant(variant: &str)` |
| `.static_backdrop(is_static: bool)` |
| `.autofocus(selector: impl Into<String>)` |
| `.close_button(show: bool)` |
| `.push(component: impl Component)` |
| `.body(content: impl Into<Content>)` |
| `.push_footer(action: impl Component)` |
| `.open_button(label: impl Into<Content>)` |
| `.body_id()` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
