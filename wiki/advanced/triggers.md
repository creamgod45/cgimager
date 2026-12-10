# 動作監聽與觸發

「使用者做了什麼 → 哪支方法被呼叫 → 呼叫完之後誰聽得到」。這一頁全部是瀏覽器端的行為，跟 PHP 版完全相同；只有產生屬性的方式不同。

## 觸發事件

| 元素 | 預設事件 |
|---|---|
| 按鈕、連結等 | `click` |
| `input` / `select` / `textarea` | `change` |

用 `data-linker-on` 改：

```html
<input name="keyword" data-linker-call="search" data-linker-on="input" data-linker-debounce="400" data-linker-args="keyword">

<!-- 多個時機呼叫同一支方法 -->
<input name="qty" data-linker-call="quote" data-linker-on="change,blur" data-linker-args="qty">

<!-- 表單送出 -->
<form data-linker-call="save" data-linker-on="submit" data-linker-args="form">…</form>
```

`prevent`（擋預設行為）只預設給 `click` 與 `submit`。綁在 `submit` 上會擋掉瀏覽器原生送出，不會送兩次。

## 一個元素、不同時機、不同方法：`data-linker-bind`

PHP 版的 `@linkerBind` 在 Rust 是 `linker::bind`，回傳屬性名與值：

```rust
use cg_component::runtime::linker;
use serde_json::json;

let (name, value) = linker::bind(&json!([
    { "on": "input", "call": "checkEmail", "debounce": 300, "args": "email" },
    { "on": "blur",  "call": "saveDraft",  "args": "form" },
]))
.map_err(laravel::Error::msg)?;

let mut input_attrs = Attributes::default();
input_attrs.set(&name, value);   // data-linker-bind='[{"on":"input",…}]'
```

樣板裡也可以直接寫（注意 JSON 要放在單引號屬性裡）：

```html
<input name="email" data-linker-bind='[{"on":"input","call":"checkEmail","debounce":300,"args":"email"},{"on":"blur","call":"saveDraft","args":"form"}]'>
```

| 規則 | 行為 |
|---|---|
| 後來的取消先前的 | 新觸發清掉同元素還在等的 debounce（`blur` 進來時，還沒送出的 `input` 作廢） |
| timer 是 per-binding | 掛在元素上，兩顆呼叫同方法的按鈕不會互相取消 |
| 允許的 key | `on` `call` `args` `value` `extra` `debounce` `prevent` `confirm`；`confirm` 裡是 `message` `title` `label` `target` `danger` |
| 打錯 key | `linker::bind` 回 `Err` |

PHP 版還會檢查事件名、方法名、`debounce` 型別與重複的「同事件同方法」；Rust 版只檢查 key，其餘由瀏覽器端忽略或警告。

## 節流與防連點

| 機制 | 單位 | 行為 |
|---|---|---|
| `data-linker-debounce="400"` | 元素 | 停止輸入 400ms 後才送 |
| 互動最低間隔（`data-linker-min-delay`，Rust 固定 800ms） | 元素 | 按鈕掛載後先 disabled，滿間隔才可按；送出後鎖住直到「工作做完且已滿間隔」 |
| 請求中 busy | 元素 | 請求期間 disabled，結束後還原 |

被鎖住時：**按鈕類觸發直接丟棄**；**輸入欄位只保留最後一次，解鎖時補送** —— 否則伺服器永遠不知道使用者最後選了什麼。

`data-linker-min-delay` 由 `linker::mount` 寫在掛載點上，值是 `MIN_DELAY_MS`。

## 送出前確認

```rust
Button::new("封存")
    .attribute("data-linker-call", "archive")
    .attribute("data-linker-args", r#"{"id": 7}"#)
    .attribute("data-linker-confirm", "封存後列表不再顯示")
    .attribute("data-linker-confirm-title", "封存")
    .attribute("data-linker-confirm-label", "封存")
```

加 `data-linker-confirm-danger`：danger 樣式 + 要按兩次。也可以由伺服器在 pipeline 裡問（`Action::confirm`），見[時序執行方式](./timing)。

## 恢復連線時重抓

```html
<button data-linker-call="show" data-linker-args='{"page":1}' data-linker-refresh-on-reconnect>重新整理</button>
```

只給**讀取**用：寫入不會自動重送（斷線那次可能其實已寫入）。參數只吃 JSON 物件；帶 `data-linker-confirm` 的元素標了也不跑。

## 表單 guard

`data-linker-args="form"` 送出前會先對 form 派一次**可取消的** `submit` 事件。上傳元件這類 guard 會在未完成時取消它，Linker 就**靜默不送**。所以 form 上不要掛 `onsubmit="return false"`。

## 監聽：呼叫完之後誰聽得到

runtime 不在 `window` 掛 API，對外只派 DOM 事件：

| 事件 | 時機 | `detail` |
|---|---|---|
| `cg:state` | 每次客戶端 state 寫入（含 Linker 回傳的 `data`） | `{ key, value, previous }` |
| `cg:rendered` | 片段插入、`dom.repeat` 貼上之後 | `{ root, … }` |
| `cg:error` | 渲染或訂閱者例外 | 例外資訊 |

```js
// resources/js/site.js 或它 import 的檔案
document.addEventListener('cg:state', (e) => {
    if (e.detail.key === 'orderPanel:total') {
        console.log('total', e.detail.previous, '→', e.detail.value);
    }
});

document.addEventListener('cg:rendered', (e) => {
    // 第三方套件要在新節點上初始化時
    e.detail.root.querySelectorAll('[data-tooltip]').forEach(initTooltip);
});
```

宣告式的監聽就是 `data-state-*`：值一變，綁定自動重畫，不必寫監聽器。

## 從 JS 呼叫

需要從自己的 JS 呼叫 Linker 方法時，用 `runtime.js` 匯出的 `callLinker`：

```js
import { callLinker } from './cg/runtime.js';

callLinker(element, 'search', { keyword: 'acme' });   // element 要在某個掛載點裡
```

它走同一條佇列、同一套錯誤處理與 pipeline。

## 鏈式觸發：一次呼叫、接連做事

伺服器一次回多個動作，依序執行：

```rust
Ok(LinkerResponse::ok()
    .data("saved", true)
    .then(Action::toast("success", "已儲存"))
    .then(Action::state_clear("orderForm"))
    .then(Action::new("render.fragment", json!({ "target": "#orders", "name": "orders.list", "fresh": true }))
        .map_err(laravel::Error::msg)?)
    .then(Action::scroll_to("#orders")))
```

不需要前端串 Promise；執行規則見[時序執行方式](./timing)。
