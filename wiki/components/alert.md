# Alert

內嵌的警示與狀態訊息。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 回饋 | `cg_alert` | `cg_component::Alert` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#alert{rust}

## 樣板用法

```jinja
{{ cg_alert("儲存成功", title="完成", type="success") }}
```

函式簽名：

```text
cg_alert(message, title=, type=, icon=, dismissible=, close_label=, visibility_state=, scope=, actions=[], attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-feedback cg-alert cg-feedback--success" data-component="alert" role="status" aria-live="polite" aria-atomic="true">
  <span class="cg-feedback__icon">
    <svg class="cg-icon cg-icon--md" data-component="icon" data-icon="check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
      <path d="M5 12.5l4 4L19 6.5" />
    </svg>
  </span>
  <div class="cg-feedback__body">
    <p class="cg-feedback__title">完成</p>
    <div class="cg-feedback__message">儲存成功</div>
  </div>
</div>
```

## 可用方法

| 方法 |
|---|
| `Alert::new(message: impl Into<Content>)` |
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
| `.scope(scope: impl Into<String>)` |

### FeedbackType

| 方法 |
|---|
| `.default_icon()` |
| `.role()` |
| `.live()` |

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
