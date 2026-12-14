# 模板屬性

觸發屬性跟 PHP 版完全相同（同一份 `linker.js`），說明也在 `resources/js/cg/linker.js` 開頭。所有觸發元素都必須在某個 Linker 掛載點**裡面**。

## 屬性一覽

| 屬性 | 作用 |
|---|---|
| `data-linker="alias"` 等 | 掛載點，由 `linker::mount(...).html()` 產生，不要手寫 |
| `data-linker-call="method"` | 呼叫哪一支方法（要在 `METHODS` 裡） |
| `data-linker-args='{"id":3}'` | 參數：JSON 字面值 |
| `data-linker-args="form"` | 參數：最近的 `<form>` 全部欄位（不含檔案位元組），`name[]` 收成陣列 |
| `data-linker-args="keyword,tab"` | 參數：具名，先找同名欄位再找客戶端狀態 |
| `data-linker-value="user"` | 把**這個元素自己的值**併進參數的這個 key |
| `data-linker-extra='{"id":12}'` | 固定值，最後併上去，不會被同名欄位蓋掉 |
| `data-linker-on="input"` | 觸發事件。預設按鈕 `click`、表單元素 `change`；逗號分隔可多個 |
| `data-linker-debounce="400"` | 節流（毫秒） |
| `data-linker-confirm="確定？"` | 送出前二次確認 |
| `data-linker-confirm-danger` | 破壞性：danger 樣式 + 要按兩次 |
| `data-linker-confirm-title` / `-label` | callout 標題與確認鈕文字 |
| `data-linker-confirm-target="#host"` | callout 插在哪個容器 |
| `data-linker-refresh-on-reconnect` | 恢復連線時重抓（只給讀取） |
| `data-linker-bind='[…]'` | 一個元素多組觸發，見下方 |

掛載點上的屬性（`linker::mount` 產生）：

| 屬性 | Stateful | Stateless |
|---|---|---|
| `data-linker` | alias | alias |
| `data-linker-instance` | uuid | — |
| `data-linker-rev` | `0` | — |
| `data-linker-mode` | — | `stateless` |
| `data-linker-url` | — | 簽章網址 |
| `data-linker-min-delay` | `800` | `800` |

## 在 Rust 與樣板裡加上去

```rust
// 元件的 builder
Button::new("+1").attribute("data-linker-call", "increment");

Button::new("刪除")
    .color(Color::Danger)
    .attribute("data-linker-call", "delete")
    .attribute("data-linker-args", json!({ "id": customer.id }).to_string())
    .attribute("data-linker-confirm", "刪除後無法復原")
    .attribute("data-linker-confirm-danger", true);   // true → 輸出 data-linker-confirm-danger=""
```

```jinja
{# 樣板函式的 attrs #}
{{ cg_button("儲存", type="submit", attrs={"data-linker-call": "save", "data-linker-args": "form"}) }}
```

```html
<!-- 或直接寫在一般元素上 -->
<input name="keyword" data-linker-call="search" data-linker-on="input" data-linker-debounce="400" data-linker-args="keyword">
```

JSON 參數用 `serde_json` 組，不要自己拼字串：屬性值會被跳脫成 `{&quot;id&quot;:3}`，瀏覽器讀屬性時還原。

## 參數怎麼組

```html
<!-- 1. 固定 JSON -->
<button data-linker-call="show" data-linker-args='{"page":2}'>第 2 頁</button>

<!-- 2. 整張表單（放在送出鈕上） -->
<form><input name="name">
    <button type="submit" data-linker-call="save" data-linker-args="form">儲存</button>
</form>

<!-- 3. 具名欄位 -->
<input name="keyword" data-linker-call="search" data-linker-on="input"
       data-linker-debounce="400" data-linker-args="keyword">

<!-- 4. 整張表單 + 伺服器已知的 id -->
<button data-linker-call="update" data-linker-args="form" data-linker-extra='{"id": 12}'>更新</button>

<!-- 5. 下拉選單送自己的值 -->
<select data-linker-call="assign" data-linker-value="user" data-linker-extra='{"ticket": 7}'>…</select>
```

Rust 那邊收到的是 `Args`（`serde_json::Map<String, Value>`）：

```rust
let id = args.get("id").and_then(Value::as_i64);
let keyword = args.get("keyword").and_then(Value::as_str).unwrap_or_default();
```

表單欄位送來一律是**字串**（`"5"` 不是 `5`），JSON 字面值才會保留型別。兩種都要收時，照範例專案 `Counter::setStep` 的寫法：

```rust
let step = args.get("step").and_then(|v| v.as_str()?.parse::<i64>().ok().or(v.as_i64()));
```

想一次收成 struct，可以 `serde_json::from_value::<MyArgs>(Value::Object(args))`，失敗時回 `LinkerResponse::validation`。

::: tip extra 不是授權
`data-linker-extra` 裡的 id 一樣是使用者可改的輸入。伺服器要用 policy 檢查，見[存取控制](./access-control)。
:::

## 收整張表單

`data-linker-args="form"` 放在**送出鈕**上，不要放在 `<form>` 本身。

收集表單時 runtime 會先對 form 派一個**可取消的** `submit` 事件，讓上傳元件這類 guard 有機會擋下。綁在 form 的 `submit` 上的 Linker 觸發會被自己派的事件擋掉 —— 範例專案 `runtime_demo.rs` 的註解就是在說這件事。

送出鈕用 `type="submit"`：click 的預設行為會被擋下（`prevent` 對 `click` 預設為真），沒有 JS 時則照常送出表單，達到漸進增強。

## 二次確認

```html
<button data-linker-call="delete"
        data-linker-args='{"id": 12}'
        data-linker-confirm="刪除後無法復原"
        data-linker-confirm-title="刪除客戶"
        data-linker-confirm-label="刪除"
        data-linker-confirm-danger>刪除</button>
```

## 一個元素掛多組觸發：`data-linker-bind`

「打字時預查、離開欄位才送出」兩個時機要走不同方法。PHP 用 `@linkerBind`；Rust 可以在樣板用 `cg_linker_bind`、在表單或按鈕元件上用 `.linker_bind([...])`（或 `.linker_call(...)`），也可以用低階的 `linker::bind`：

```jinja
{# 樣板直接掛在任意元素上 #}
<input name="keyword"{{ cg_linker_bind([
    {"on": "input", "call": "preview", "debounce": 300, "args": "keyword"},
    {"on": "blur",  "call": "commit",  "args": "form"},
]) }}>

{# 或直接傳給表單／按鈕樣板函式 #}
{{ cg_text_input("keyword", label="關鍵字", linker_bind=[
    {"on": "input", "call": "preview", "debounce": 300, "args": "keyword"},
    {"on": "blur",  "call": "commit",  "args": "form"},
]) }}
```

```rust
// Rust builder（所有表單元件、Button、Link 皆支援）
TextInput::new("keyword", "關鍵字").linker_bind([
    LinkerCall::new("preview").on("input").debounce(300).args("keyword"),
    LinkerCall::new("commit").on("blur").args("form"),
]);

// 單組呼叫也可以用 .linker_call(...)；Select 預設 on="change"
Select::new("user", "負責人")
    .options([("1", "Alice")])
    .linker_call(LinkerCall::new("assign").value("user").extra("ticket", 7));
```

```rust
// 或低階 API：檢查 key 後回傳屬性名與值
let (name, value) = linker::bind(&json!([
    { "on": "input", "call": "preview", "debounce": 300, "args": "keyword" },
    { "on": "blur",  "call": "commit",  "args": "form" },
]))
.map_err(laravel::Error::msg)?;

let input_attrs = { let mut a = Attributes::default(); a.set(&name, value); a };
```

每組可以有 `on` / `call` / `args` / `value` / `extra` / `debounce` / `prevent` / `confirm`；`confirm` 是物件時只接受 `message` / `title` / `label` / `target` / `danger`。不認得的 key 回 `Err`。

| 規則 | 行為 |
|---|---|
| 後來的取消先前的 | 新觸發清掉同元素還在等的 debounce |
| timer 是 per-binding | 掛在元素上，不會互相取消 |
| `prevent` 只預設給 `click` 與 `submit` | 其餘事件不擋預設行為 |

::: warning 純前端的預處理不要走 Linker
格式化、算字數、預覽是 `data-state-*` 的工作。第二組綁定留給真的需要伺服器的預查（查重、算金額）。否則 Linker 會變成 keyup handler。
:::

## 掛載點與物件是兩件事

```rust
let attrs = mount.html() + &runtime::render_object("customerPanel", &[Allow::Render, Allow::StateRead, Allow::StateWrite]).render(&[]);
```

- `linker::mount` 決定「呼叫哪個元件」
- `render_object` 決定「這塊 DOM 能不能讀寫 state、能不能 render」

元件回傳的 `data` 要寫進 state、要用 `data-state-text` 顯示，就需要對應權限。**兩個都要包到。**

::: warning 兩個常見錯誤
- 觸發元素要放在掛載點**裡面**：`data-linker-call` 只綁掛載點的子孫元素，掛載點本身不算。
- 掛載點不要放在會被片段渲染重畫的區塊裡：每次重畫都會丟掉舊實例。
:::
