# Drawer

從左右側滑出的抽屜視窗。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 浮層 | `cg_drawer` | `cg_component::Drawer` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#drawer{rust}

## 樣板用法

```jinja
{{ cg_drawer("filters", side="right", title="篩選", body="篩選條件放這裡") }}
```

函式簽名：

```text
cg_drawer(name, side=, title=, description=, label=, body=, footer=, static_backdrop=, close_button=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 用 call 區塊放內容

要放很多個元件時，可以把內容直接寫在 `{% call %}…{% endcall %}` 區塊裡，輸出跟用參數傳入相同。

```jinja
{% call cg_drawer("filters", side="right", title="篩選") %}
    {{ cg_text_input("q", label="關鍵字") }}
    {{ cg_date_input("from", label="開始日期") }}
    {% call cg_slot("footer") %}
        {{ cg_button("套用", type="submit") }}
    {% endcall %}
{% endcall %}
```

區塊裡用 `{% call cg_slot("名稱") %}…{% endcall %}` 標出具名 slot，其餘內容是預設 slot。這個元件的具名 slot：`footer`。

規則與注意事項見[樣板函式與屬性](./templates#用-call-區塊放內容)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-modal cg-modal--right" data-component="drawer" data-modal="filters" data-modal-variant="right" role="dialog" aria-modal="true" aria-labelledby="cg-modal-title-filters" tabindex="-1" hidden="">
  <div class="cg-modal-backdrop" data-modal-dismiss>
  </div>
  <div class="cg-modal-panel" tabindex="-1">
    <header class="cg-modal-head">
      <div class="cg-modal-heading">
        <h2 class="cg-modal-title" id="cg-modal-title-filters">篩選</h2>
      </div>
      <button class="cg-action cg-button cg-action--ghost cg-action--neutral cg-action--sm cg-action--icon-only cg-modal-close" data-state-set="filters=false" data-component="button" type="button" aria-label="關閉">
        <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="x" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
          <path d="M6 6l12 12" />
          <path d="M18 6 6 18" />
        </svg>
        <span class="cg-action__label cg-visually-hidden">關閉</span>
      </button>
    </header>
    <div class="cg-modal-body" id="cg-modal-body-filters">篩選條件放這裡</div>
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

<<< @/../crates/cg-component/tests/wiki_examples.rs#drawer-slots{rust}

```jinja
{{ cg_drawer("filters", side="right", title="篩選", body="篩選條件放這裡", slots={"backdrop": "p-4", "panel": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 打開與關閉

和 [Modal](./modal#打開、關閉與隱藏) 相同：放在有 `state:read`、`state:write` 的 `cg_render_object(...)` 裡，用 `drawer.open_button(..)` 或 `Button::new(..).opens_modal("filters")` / `.closes_modal("filters")` 開關。

## 可用方法

| 方法 |
|---|
| `Drawer::new(name: impl Into<String>)` |
| `.side(side: &str)` |
| `.title(title: impl Into<Content>)` |
| `.description(description: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.static_backdrop(is_static: bool)` |
| `.close_button(show: bool)` |
| `.push(component: impl Component)` |
| `.body(content: impl Into<Content>)` |
| `.push_footer(action: impl Component)` |
| `.open_button(label: impl Into<Content>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
