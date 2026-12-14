# Toast

浮動通知，可設定停留時間。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 回饋 | `cg_toast` | `cg_component::Toast` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#toast{rust}

## 樣板用法

```jinja
{{ cg_toast("已複製到剪貼簿", type="success", timeout=3000) }}
```

函式簽名：

```text
cg_toast(message, id=, title=, type=, icon=, timeout=, delay=, stay=, dismissible=, close_label=, actions=[], attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-note cg-note--toast cg-note--success" data-component="toast" data-notify-static data-notify-id="toast-IAtV1v2CHG" data-notify-kind="toast" data-notify-timeout="3000" data-notify-delay="0" role="status" aria-live="polite" aria-atomic="true">
  <span class="cg-note-icon">
    <svg class="cg-icon cg-icon--md" data-component="icon" data-icon="check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
      <path d="M5 12.5l4 4L19 6.5" />
    </svg>
  </span>
  <div class="cg-note-body">
    <div class="cg-note-message">已複製到剪貼簿</div>
  </div>
  <button type="button" class="cg-note-close" data-notify-action="dismiss" aria-label="關閉通知">×</button>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `icon` | `<span class="cg-note-icon">` |
| `body` | `<div class="cg-note-body">` |
| `title` | `.cg-note-title` （上方範例沒有輸出這一層） |
| `message` | `<div class="cg-note-message">` |
| `actions` | `.cg-note-actions` （上方範例沒有輸出這一層） |
| `close` | `<button class="cg-note-close">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#toast-slots{rust}

```jinja
{{ cg_toast("已複製到剪貼簿", type="success", timeout=3000, slots={"icon": "size-5", "body": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Toast::new(message: impl Into<Content>)` |
| `.id(id: impl Into<String>)` |
| `.title(title: impl Into<Content>)` |
| `.feedback_type(kind: FeedbackType)` |
| `.success()` |
| `.info()` |
| `.warning()` |
| `.danger()` |
| `.icon(icon: impl Into<IconInput>)` |
| `.without_icon()` |
| `.timeout(milliseconds: u64)` |
| `.delay(milliseconds: u64)` |
| `.stay(closeable: bool)` |
| `.dismissible(dismissible: bool, close_label: Option<&str>)` |
| `.push_action(action: impl Component)` |
| `.push_action_html(html: Html)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
