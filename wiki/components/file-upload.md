# FileUpload

檔案上傳欄位，可限制類型、數量與大小。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_file_upload` | `cg_component::FileUpload` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-upload{rust}

## 樣板用法

```jinja
{{ cg_file_upload("avatar", label="頭像", accept="image/*", max_size_kb=2048) }}
```

函式簽名：

```text
cg_file_upload(name, label=, accept=, multiple=, capture=, max_files=, max_size_kb=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field cg-file-upload" data-field="avatar">
  <label class="cg-field__label" for="cg-field-avatar">頭像</label>
  <input class="cg-field__control cg-file-upload__control" type="file" id="cg-field-avatar" name="avatar" accept="image/*" data-max-size-kb="2048" data-component="file-upload">
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` （上方範例沒有輸出這一層） |
| `control` | `<input class="cg-field__control">` |
| `help` | `.cg-field__help` （上方範例沒有輸出這一層） |
| `error` | `.cg-field__error` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-upload-slots{rust}

```jinja
{{ cg_file_upload("avatar", label="頭像", accept="image/*", max_size_kb=2048, slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `FileUpload::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.accept(accept: impl Into<String>)` |
| `.multiple(multiple: bool)` |
| `.capture(capture: impl Into<String>)` |
| `.max_files(max: u32)` |
| `.max_size_kb(kb: u64)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
