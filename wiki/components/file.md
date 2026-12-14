# File

檔案下載資訊卡。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 內容 | `cg_file` | `cg_component::File` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#file{rust}

## 樣板用法

```jinja
{{ cg_file("報價單.pdf", "/files/quote.pdf", size_bytes=204800, mime_type="application/pdf") }}
```

函式簽名：

```text
cg_file(name, url, description=, size_bytes=, mime_type=, modified_at=, icon=, download=, new_tab=, variant=, disabled=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<article class="cg-file cg-file--default" data-component="file">
  <a class="cg-file__content" href="/files/quote.pdf" target="_self">
    <span class="cg-file__icon">
      <svg class="cg-icon cg-icon--lg" data-component="icon" data-icon="file" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
        <path d="M6 2h8l4 4v16H6z" />
        <path d="M14 2v5h5" />
      </svg>
    </span>
    <span class="cg-file__body">
      <span class="cg-file__name">報價單.pdf</span>
      <span class="cg-file__metadata">
        <span>PDF</span>
        <span>200 KB</span>
        <span>application/pdf</span>
      </span>
    </span>
    <span class="cg-file__download" aria-hidden="true">
      <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="download" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
        <path d="M12 3v12" />
        <path d="m7 10 5 5 5-5" />
        <path d="M5 21h14" />
      </svg>
    </span>
  </a>
</article>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `icon` | `<span class="cg-file__icon">` |
| `body` | `<span class="cg-file__body">` |
| `content` | `<a class="cg-file__content">` |
| `name` | `<span class="cg-file__name">` |
| `description` | `.cg-file__description` （上方範例沒有輸出這一層） |
| `metadata` | `<span class="cg-file__metadata">` |
| `download` | `<span class="cg-file__download">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#file-slots{rust}

```jinja
{{ cg_file("報價單.pdf", "/files/quote.pdf", size_bytes=204800, mime_type="application/pdf", slots={"icon": "size-5", "body": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `File::new(name: impl Into<Content>, url: impl Into<String>)` |
| `.description(description: impl Into<Content>)` |
| `.size_bytes(bytes: u64)` |
| `.mime_type(mime: impl Into<String>)` |
| `.modified_at(formatted: impl Into<String>)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.download(filename: Option<&str>)` |
| `.new_tab(new_tab: bool)` |
| `.variant(variant: &str)` |
| `.disabled(disabled: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
