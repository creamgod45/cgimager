# Avatar

使用者頭像，可帶狀態點。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 內容 | `cg_avatar` | `cg_component::Avatar` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#avatar{rust}

## 樣板用法

```jinja
{{ cg_avatar("王小明", initials="王", size="lg", status="online") }}
```

函式簽名：

```text
cg_avatar(name, src=, initials=, shape=, size=, status=, eager=, decorative=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<span class="cg-avatar cg-avatar--circle cg-avatar--lg" data-component="avatar" data-status="online">
  <span class="cg-avatar__initials" role="img" aria-label="王小明">王</span>
  <span class="cg-avatar__status cg-avatar__status--online" aria-hidden="true">
  </span>
  <span class="cg-visually-hidden">Status: online</span>
</span>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `image` | `.cg-avatar__image` （上方範例沒有輸出這一層） |
| `initials` | `<span class="cg-avatar__initials">` |
| `status` | `<span class="cg-avatar__status">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#avatar-slots{rust}

```jinja
{{ cg_avatar("王小明", initials="王", size="lg", status="online", slots={"initials": "p-4", "status": "text-sm text-gray-500"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Avatar::new(name: impl Into<String>)` |
| `.source(source: impl Into<String>)` |
| `.initials(initials: impl Into<String>)` |
| `.shape(shape: &str)` |
| `.size(size: &str)` |
| `.status(status: &str)` |
| `.eager(eager: bool)` |
| `.decorative(decorative: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
