# Card

卡片容器，可帶標題、說明、圖片與動作。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 內容 | `cg_card` | `cg_component::Card` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#card{rust}

## 樣板用法

```jinja
{{ cg_card(title="方案", description="適合小型團隊", body="每月 NT$299") }}
```

函式簽名：

```text
cg_card(title=, description=, body=, key=, url=, image=, color=, heading_level=, collapsible=, collapsed=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 用 call 區塊放內容

要放很多個元件時，可以把內容直接寫在 `{% call %}…{% endcall %}` 區塊裡，輸出跟用參數傳入相同。

```jinja
{% call cg_card(title="方案") %}
    <p>適合小型團隊</p>
    {{ cg_badge("熱門", color="success") }}
    {% call cg_slot("actions") %}
        {{ cg_button("選擇方案") }}
    {% endcall %}
{% endcall %}
```

區塊裡用 `{% call cg_slot("名稱") %}…{% endcall %}` 標出具名 slot，其餘內容是預設 slot。這個元件的具名 slot：`actions`。

規則與注意事項見[樣板函式與屬性](./templates#用-call-區塊放內容)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<article class="cg-card cg-card--default" data-component="card">
  <div class="cg-card__header">
    <div class="cg-card__heading">
      <h3 class="cg-card__title">方案</h3>
      <div class="cg-card__description">適合小型團隊</div>
    </div>
  </div>
  <div class="cg-card__content">每月 NT$299</div>
</article>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `image` | `.cg-card__image` （上方範例沒有輸出這一層） |
| `header` | `<div class="cg-card__header">` |
| `heading` | `<div class="cg-card__heading">` |
| `title` | `<h3 class="cg-card__title">` |
| `description` | `<div class="cg-card__description">` |
| `toggle` | `.cg-card__toggle` （上方範例沒有輸出這一層） |
| `content` | `<div class="cg-card__content">` |
| `actions` | `.cg-card__actions` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#card-slots{rust}

```jinja
{{ cg_card(title="方案", description="適合小型團隊", body="每月 NT$299", slots={"header": "p-4", "heading": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Card::new()` |
| `Card::titled(title: impl Into<Content>)` |
| `.key(key: impl Into<String>)` |
| `.title(title: impl Into<Content>)` |
| `.description(description: impl Into<Content>)` |
| `.url(url: impl Into<String>)` |
| `.image(image: impl Into<String>)` |
| `.color(color: &str)` |
| `.heading_level(level: u8)` |
| `.push(component: impl Component)` |
| `.body(content: impl Into<Content>)` |
| `.push_action(action: impl Component)` |
| `.collapsible(collapsed: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
