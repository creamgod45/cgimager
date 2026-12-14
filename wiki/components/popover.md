# Popover

定位在觸發元件旁的浮動內容。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 浮層 | `cg_popover` | `cg_component::Popover` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#popover{rust}

## 樣板用法

```jinja
{{ cg_popover(cg_button("說明"), "這是說明內容", title="提示") }}
```

函式簽名：

```text
cg_popover(trigger, body?, id=, title=, label=, placement=, align=, width=, offset=, open=, dismissible=, close_label=, state_key=, scope=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 用 call 區塊放內容

要放很多個元件時，可以把內容直接寫在 `{% call %}…{% endcall %}` 區塊裡，輸出跟用參數傳入相同。

```jinja
{% call cg_popover(cg_button("說明"), title="運費") %}
    <p>滿 NT$1,000 免運，離島另計。</p>
{% endcall %}
```

這個元件沒有具名 slot，區塊內容全部放進主要內容。

規則與注意事項見[樣板函式與屬性](./templates#用-call-區塊放內容)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-floating-root cg-popover-root" data-render-blade-object="popover-bbdf66a73b05" data-render-allow="state:read state:write" data-component="popover" data-floating="popover" data-floating-placement="bottom" data-floating-align="start" data-floating-offset="8" data-floating-state="open" data-floating-open="false">
  <button class="cg-action cg-button cg-action--solid cg-action--primary cg-action--md" data-component="button" type="button" data-floating-trigger="" aria-haspopup="dialog" aria-controls="cg-popover-X6V708fDuJ" aria-expanded="false">
    <span class="cg-action__label">說明</span>
  </button>
  <div class="cg-popover cg-popover--md" id="cg-popover-X6V708fDuJ" role="dialog" data-floating-panel tabindex="-1" aria-labelledby="cg-popover-X6V708fDuJ-title" hidden>
    <div class="cg-popover__header">
      <div class="cg-popover__title" id="cg-popover-X6V708fDuJ-title">提示</div>
      <button type="button" class="cg-popover__close" data-floating-close aria-label="關閉浮動內容">×</button>
    </div>
    <div class="cg-popover__content">這是說明內容</div>
  </div>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `panel` | `<div class="cg-popover">` |
| `header` | `<div class="cg-popover__header">` |
| `title` | `<div class="cg-popover__title">` |
| `close` | `<button class="cg-popover__close">` |
| `content` | `<div class="cg-popover__content">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#popover-slots{rust}

```jinja
{{ cg_popover(cg_button("說明"), "這是說明內容", title="提示", slots={"panel": "p-4", "header": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Popover::new(trigger: impl Component, content: impl Into<Content>)` |
| `Popover::with_trigger_html(trigger: Html, content: impl Into<Content>)` |
| `.id(id: impl Into<String>)` |
| `.push(component: impl Component)` |
| `.title(title: impl Into<Content>)` |
| `.label(label: impl Into<String>)` |
| `.placement(placement: &str, align: &str)` |
| `.width(width: &str)` |
| `.offset(pixels: u8)` |
| `.open(open: bool)` |
| `.dismissible(dismissible: bool, close_label: Option<&str>)` |
| `.state_key(key: impl Into<String>)` |
| `.scope(scope: impl Into<String>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
