# Select

原生下拉選擇，支援多選。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_select` | `cg_component::Select` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#select{rust}

## 樣板用法

```jinja
{{ cg_select("role", label="角色", options=[{"value": "admin", "label": "管理員"}, {"value": "user", "label": "一般使用者"}], selected="user") }}
```

函式簽名：

```text
cg_select(name, label=, options=[], selected=, placeholder=, multiple=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field" data-field="role">
  <label class="cg-field__label" for="cg-field-role">角色</label>
  <select class="cg-field__control cg-select" id="cg-field-role" name="role" data-component="select">
    <option value="admin">管理員</option>
    <option value="user" selected>一般使用者</option>
  </select>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` （上方範例沒有輸出這一層） |
| `control` | `<select class="cg-field__control">` |
| `help` | `.cg-field__help` （上方範例沒有輸出這一層） |
| `error` | `.cg-field__error` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#select-slots{rust}

```jinja
{{ cg_select("role", label="角色", options=[{"value": "admin", "label": "管理員"}, {"value": "user", "label": "一般使用者"}], selected="user", slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `Select::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.options(options: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)` |
| `.push_option(option: SelectOption)` |
| `.selected(value: impl Into<String>)` |
| `.selected_many(values: impl IntoIterator<Item = impl Into<String>>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.multiple(multiple: bool)` |

### SelectOption

| 方法 |
|---|
| `SelectOption::item(value: impl Into<String>, label: impl Into<String>)` |
| `SelectOption::group(label: impl Into<String>, options: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
