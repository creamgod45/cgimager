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

共用的 `class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
