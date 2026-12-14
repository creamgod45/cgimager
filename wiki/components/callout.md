# Callout

放在內容旁的補充說明區塊。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 回饋 | `cg_callout` | `cg_component::Callout` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#callout{rust}

## 樣板用法

```jinja
{{ cg_callout("請先備份資料再升級。", title="注意", type="warning") }}
```

函式簽名：

```text
cg_callout(message?, title=, type=, icon=, dismissible=, close_label=, visibility_state=, actions=[], attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 用 call 區塊放內容

要放很多個元件時，可以把內容直接寫在 `{% call %}…{% endcall %}` 區塊裡，輸出跟用參數傳入相同。

```jinja
{% call cg_callout(title="提示", type="info") %}
    匯入前請先確認欄位對應。
    {% call cg_slot("actions") %}
        {{ cg_link("看說明", "/docs/import") }}
    {% endcall %}
{% endcall %}
```

區塊裡用 `{% call cg_slot("名稱") %}…{% endcall %}` 標出具名 slot，其餘內容是預設 slot。這個元件的具名 slot：`actions`。

規則與注意事項見[樣板函式與屬性](./templates#用-call-區塊放內容)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<aside class="cg-feedback cg-callout cg-feedback--warning" data-component="callout" role="status" aria-live="polite" aria-atomic="true">
  <span class="cg-feedback__icon">
    <svg class="cg-icon cg-icon--md" data-component="icon" data-icon="warning" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
      <path d="M12 9v4" />
      <path d="M12 17h.01" />
      <path d="M10.3 3.7 2.6 17a2 2 0 0 0 1.7 3h15.4a2 2 0 0 0 1.7-3L13.7 3.7a2 2 0 0 0-3.4 0Z" />
    </svg>
  </span>
  <div class="cg-feedback__body">
    <p class="cg-feedback__title">注意</p>
    <div class="cg-feedback__message">請先備份資料再升級。</div>
  </div>
</aside>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `icon` | `<span class="cg-feedback__icon">` |
| `body` | `<div class="cg-feedback__body">` |
| `title` | `<p class="cg-feedback__title">` |
| `message` | `<div class="cg-feedback__message">` |
| `actions` | `.cg-feedback__actions` （上方範例沒有輸出這一層） |
| `close` | `.cg-feedback__close` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#callout-slots{rust}

```jinja
{{ cg_callout("請先備份資料再升級。", title="注意", type="warning", slots={"icon": "size-5", "body": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Callout::new(message: impl Into<Content>)` |
| `.title(title: impl Into<Content>)` |
| `.feedback_type(kind: FeedbackType)` |
| `.success()` |
| `.info()` |
| `.warning()` |
| `.danger()` |
| `.icon(icon: impl Into<IconInput>)` |
| `.without_icon()` |
| `.push_action(action: impl Component)` |
| `.push_action_html(html: Html)` |
| `.dismissible(dismissible: bool, close_label: Option<&str>)` |
| `.visibility_state(key: &str)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
