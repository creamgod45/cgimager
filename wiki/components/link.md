# Link

套用按鈕樣式的超連結。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 動作 | `cg_link` | `cg_component::Link` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#link{rust}

## 樣板用法

```jinja
{{ cg_link("說明文件", "/docs", new_tab=true) }}
```

函式簽名：

```text
cg_link(label, url, color=, size=, variant=, icon=, icon_position=, icon_only=, /// disabled=, target=, new_tab=, rel=, download=, opens=, closes=, toggles=, state_set=, linker_call=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<a class="cg-action cg-link cg-action--solid cg-action--primary cg-action--md" data-component="link" href="/docs" target="_blank" rel="noopener noreferrer">
  <span class="cg-action__label">說明文件</span>
</a>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `label` | `<span class="cg-action__label">` |
| `icon` | `.cg-icon` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#link-slots{rust}

```jinja
{{ cg_link("說明文件", "/docs", new_tab=true, slots={"label": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 打開視窗與呼叫 Linker

Link 和 [Button](./button#控制其他互動元件) 有同一組互動方法（PHP `HasActionInteraction`）：

| Rust | 樣板參數 | 輸出 |
|---|---|---|
| `.state_set(key, value)` | `state_set={key: value}` | `data-state-set="key=<JSON>"` |
| `.state_toggle(key)` | `toggles=key` | `data-state-toggle="key"` |
| `.opens_modal(key)` / `.closes_modal(key)` | `opens=key` / `closes=key` | `data-state-set="key=true/false"` |
| `.linker_call(LinkerCall 或方法名)` | `linker_call=...` | `data-linker-bind` |

```jinja
{{ cg_link("看明細", "#order-tabs", state_set={"activeTab": "detail"}) }}
{{ cg_link("編輯", "#", opens="editOrder") }}
```

寫入狀態不會擋掉連結的預設行為（與 PHP 相同）：點下去狀態改了，瀏覽器也照樣跟著 `href` 走。所以 `href` 只放頁內錨點（`#order-tabs` 會捲到分頁那裡）或 `#`；要換頁就不要同時寫狀態。純粹的開關用 Button。`linker_call` 預設 `prevent: true`，不會跟著 `href` 走。

停用（`disabled=true`）的 Link 會輸出 `<span>`，這些互動屬性一併拿掉。

## 可用方法

| 方法 |
|---|
| `Link::new(label: impl Into<Content>, url: impl Into<String>)` |
| `.color(color: Color)` |
| `.size(size: Size)` |
| `.variant(variant: Variant)` |
| `.icon(icon: impl Into<IconInput>)` |
| `.icon_position(position: IconPosition)` |
| `.icon_only(accessible_label: Option<&str>)` |
| `.disabled(disabled: bool)` |
| `.target(target: &str)` |
| `.new_tab(new_tab: bool)` |
| `.rel(relations: &str)` |
| `.download(filename: Option<&str>)` |
| `.state_set(key: &str, value: impl Into<serde_json::Value>)` |
| `.state_toggle(key: &str)` |
| `.opens_modal(key: &str)` |
| `.closes_modal(key: &str)` |
| `.linker_call(call: impl Into<LinkerCall>)` |
| `.linker_bind(bindings: impl IntoIterator<Item = impl Into<LinkerCall>>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
