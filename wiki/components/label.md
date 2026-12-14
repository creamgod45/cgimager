# Label

表單欄位標籤。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 基礎 | `cg_label` | `cg_component::Label` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#label{rust}

## 樣板用法

```jinja
{{ cg_label("電子郵件", required=true) }}
```

函式簽名：

```text
cg_label(text, for=, required=, visually_hidden=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<label class="cg-field__label" for="email">
  電子郵件
  <span class="cg-field__required" aria-hidden="true">*</span>
</label>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `required` | `<span class="cg-field__required">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#label-slots{rust}

```jinja
{{ cg_label("電子郵件", required=true, slots={"required": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Label::new(content: impl Into<Content>)` |
| `.for_id(id: impl Into<String>)` |
| `.required(required: bool)` |
| `.visually_hidden(hidden: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
