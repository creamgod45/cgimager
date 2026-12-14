# RichTextEditor

富文字編輯器。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 表單欄位 | `cg_rich_text_editor` | `cg_component::RichTextEditor` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#rich-text-editor{rust}

## 樣板用法

```jinja
{{ cg_rich_text_editor("body", label="內容", placeholder="輸入內容", height="md") }}
```

函式簽名：

```text
cg_rich_text_editor(name, label=, value=, placeholder=, height=, max_length=, tools=, ...)
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<div class="cg-field" data-field="body" data-rich-text-editor data-rich-text-readonly="false" data-rich-text-server-invalid="false">
  <label class="cg-field__label" for="cg-field-body">內容</label>
  <div class="cg-rich-text-editor cg-rich-text-editor--md">
    <div class="cg-rich-text-editor__toolbar" role="toolbar" aria-label="文字格式">
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="bold" aria-label="粗體" title="粗體">粗體</button>
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="italic" aria-label="斜體" title="斜體">斜體</button>
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="underline" aria-label="底線" title="底線">底線</button>
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="insertUnorderedList" aria-label="項目符號" title="項目符號">項目符號</button>
      <button type="button" class="cg-rich-text-editor__tool" data-rich-text-command="insertOrderedList" aria-label="編號清單" title="編號清單">編號清單</button>
    </div>
    <div class="cg-rich-text-editor__content" id="cg-field-body" role="textbox" contenteditable="true" tabindex="0" aria-multiline="true" data-placeholder="輸入內容" data-component="rich-text-editor" data-rich-text-content>
    </div>
    <textarea class="cg-visually-hidden" name="body" tabindex="-1" aria-hidden="true" data-rich-text-value>
    </textarea>
  </div>
</div>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `field` | `<div class="cg-field">` |
| `label` | `<label class="cg-field__label">` |
| `required` | `.cg-field__required` （上方範例沒有輸出這一層） |
| `help` | `.cg-field__help` （上方範例沒有輸出這一層） |
| `error` | `.cg-field__error` （上方範例沒有輸出這一層） |
| `toolbar` | `<div class="cg-rich-text-editor__toolbar">` |
| `tool` | `<button class="cg-rich-text-editor__tool">` |
| `content` | `<div class="cg-rich-text-editor__content">` |
| `count` | `.cg-rich-text-editor__count` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#rich-text-editor-slots{rust}

```jinja
{{ cg_rich_text_editor("body", label="內容", placeholder="輸入內容", height="md", slots={"field": "mb-6", "label": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 驗證錯誤與舊值

驗證失敗導回這頁時，欄位會自己從 session 帶上第一則錯誤訊息（`.error()` 有給就用它），多數欄位也會填回送出的值。同頁多個表單用 `.error_bag("名稱")`。詳見[驗證錯誤與舊值](./form-errors)。

## 可用方法

| 方法 |
|---|
| `RichTextEditor::new(name: impl Into<String>, label: impl IntoLabel)` |
| `.value(value: impl Into<Content>)` |
| `.placeholder(placeholder: impl Into<String>)` |
| `.height(height: &str)` |
| `.max_length(max: u32)` |
| `.tools(tools: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
