# 宣告式綁定

`data-state-*` 屬性把 DOM 接到狀態上。值變了自動改 DOM，不用寫 JS。這些屬性直接寫在 MiniJinja 樣板裡，或用元件的 `.attribute(...)` 加上去。

所有屬性都要放在允許對應動作的 [render 物件](./objects)裡。

## 屬性一覽

| 屬性 | 值格式 | 權限 | 作用 |
|---|---|---|---|
| `data-state-bind` | `key` | `state:write` | 欄位 ↔ 狀態雙向 |
| `data-state-text` | `[!]key` | `state:read` | 狀態 → `textContent` |
| `data-state-show` | `[!]key` | `state:read` | 狀態 → `hidden` |
| `data-state-class` | `[!]key:className` | `state:read` | 狀態 → `classList.toggle` |
| `data-state-is` | `key<運算子>值` | `state:read` | 比較結果 → `hidden` |
| `data-state-is-class` | `key<運算子>值:className[; …]` | `state:read` | 比較結果 → class |
| `data-state-set` | `key=值` | `state:write` | 點擊寫入 |
| `data-state-toggle` | `key` | `state:write` | 點擊翻面 |
| `data-state-init` | `k=v k=v` 或 JSON | `state:write` | 一次性初值 |

前綴：

- `!` —— 取反（只有 text / show / class 支援）。
- `@` —— 跳出命名空間走全域 key，可併用：`!@theme`。

## 從 Rust 加上去

`Button` 有兩個捷徑，跟 PHP 的 `stateSet()` / `stateToggle()` 一樣：

```rust
Button::new("圖表").state_set("tab", "chart");   // data-state-set="tab=&quot;chart&quot;"
Button::new("展開").state_toggle("open");         // data-state-toggle="open"
Button::new("開啟").opens_modal("editOpen");      // = state_set("editOpen", true)
```

`state_set` 的值會用 JSON 編碼（`"chart"` 帶引號），所以字串與數字讀回來型別正確。key 要符合 `^@?[A-Za-z][A-Za-z0-9_.-]*$`，不合法時 panic。

其他屬性用 `.attribute(name, value)`，或在樣板裡用 `attrs`：

```rust
Badge::new("0").attribute("data-state-text", "matchCount");
```

```jinja
{{ cg_button("清單", attrs={"data-state-set": "tab=list", "data-state-is-class": "tab=list:is-current"}) }}
```

## 初值：`data-state-init`

```html
<section{{ calc_attrs }} data-state-init="display=0 memory=0 showTape=false">
```

- 值先試 `JSON.parse`：`0` 是數字、`true` 是布林、`list` 是字串。
- **只在 key 不存在時寫入** —— 重新渲染不會蓋掉使用者操作過的值。
- 值要含空白就改 JSON：`data-state-init='{"title": "hello world"}'`。

從 Rust 帶伺服器的值進來時，用 serde 組 JSON 再跳脫進屬性，不要自己拼字串：

```rust
let init = serde_json::json!({ "title": order.title, "qty": order.qty }).to_string();
view("order", data! { state_init => init })   // 樣板：data-state-init="{{ state_init }}"（自動跳脫）
```

## 欄位雙向：`data-state-bind`

```html
<input name="name" data-state-bind="name" value="{{ customer.name }}">
```

優先序：**state 已有值 > HTML 的 value > 不動**。

- 第一次渲染：狀態是空的 → 收下伺服器給的 `value`。
- 之後重渲染：狀態有值 → 蓋回欄位，未存檔的編輯留著。
- 欄位有焦點時不會被寫回，打字不會跳游標。

| 元素 | 讀出型別 |
|---|---|
| checkbox | boolean |
| radio | 選中那顆的 `value`（同一組綁同一個 key） |
| number / range | number（空字串 → `null`） |
| `<select multiple>` | string[] |
| 其他 | string |

::: danger 不要綁 `type="file"`
會存到 `C:\fakepath\…`。這個樣板目前沒有上傳元件；檔案請走一般的 multipart 路由。
:::

## 比較：`data-state-is` / `data-state-is-class`

六個運算子：`=` `!=` `>` `>=` `<` `<=`，右邊只能是**字面值**。

```html
<div data-state-is="step=2">第二步</div>

<li data-state-is-class="step=2:is-current; step>2:is-done">付款</li>
```

分號串多條規則。`2` 與 `"2"` 視為相等；兩邊都能轉數字就比數字。

::: info 沒有算術
可以比較，不能運算：沒有 `a+b`、沒有 `step=max-1`。要算東西讓伺服器回值（Linker 的 `data`），或寫自己的 JS。
:::

## 範例：分頁（tab）

```html
<section{{ report_attrs }} data-state-init="tab=list">
    <nav>
        <button type="button" data-state-set="tab=list"  data-state-is-class="tab=list:is-current">清單</button>
        <button type="button" data-state-set="tab=chart" data-state-is-class="tab=chart:is-current">圖表</button>
    </nav>

    <div data-state-is="tab=list">…清單…</div>
    <div data-state-is="tab=chart">…圖表…</div>
</section>
```

```rust
.with_html("report_attrs", Html::raw(runtime::render_object("report", &[Allow::StateRead, Allow::StateWrite]).render(&[])))
```

## 什麼時候掃描

| 何時 | root |
|---|---|
| 頁面 boot（`site.js` 呼叫 `boot()`） | `document` |
| 每次片段插入後 | 插入點 |
| `dom.repeat` 貼上每一列後 | 那一列 |

順序固定：inline `<script>` → `CGEvent.bind()` → `bindState()` → `renderBladeAuto()`。

- 每個元素的每個 slot 只綁一次（`WeakMap`），不怕重複掃描。
- 節點被換掉後訂閱自動退掉，**呼叫端不用做任何事**。
- 自己用 `innerHTML` 插進去的 HTML **不會**被掃描 —— 一律經過片段渲染或 `dom.repeat`。
