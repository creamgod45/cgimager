# 前端與 XSS

## 已經做的

| 路徑 | 防線 |
|---|---|
| MiniJinja 樣板 | `.html` 樣板自動跳脫 `{{ }}`；只有 `|safe` 與 `with_html` 的值原樣輸出 |
| 元件 builder | 文字一律經過 `escape`（跟 PHP `e()` 相同的五個字元） |
| `attrs` / `Attributes` | 屬性值跳脫；屬性名稱要符合 `^[A-Za-z_:][A-Za-z0-9:._-]*$` |
| Icon | 只接受註冊過的名稱，註冊時只收 path 的 `d`，插不進任意 SVG |
| 欄位錯誤訊息 | `textContent` 寫入，訊息當資料處理 |
| `data-state-text` | `textContent` |
| `dom.repeat` | 不經過 HTML 解析器；佔位符位置白名單；URL 只放行 http(s)/mailto/tel/相對 |
| Linker 錯誤 toast | 固定文字（`APP_DEBUG=false` 時），不顯示伺服器例外 |
| 動作 | 沒有 eval；動作名必須已註冊（伺服器 `Action::new` 檢查，瀏覽器再檢查一次） |

## 你要注意的

### 1. 不要對使用者資料用 `|safe` 或 `Html::raw`

```jinja
{{ customer.name }}              {# ✅ 跳脫 #}
{{ customer.bio|safe }}          {# ❌ 使用者寫的 HTML 原樣輸出 #}
```

```rust
Badge::new(customer.name.as_str())                       // ✅ &str 會跳脫
Badge::new(Html::raw(customer.name.clone()))             // ❌
Html::raw(format!("<p>{}</p>", cg_component::escape(&name)))  // ✅ 自己組要自己跳脫
```

片段函式回的是 `Html`，規則跟一般頁面一樣：自己 `format!` 組 HTML 時，每個插值都要 `escape`。

### 2. `dom.repeat` 不要開放指令屬性

```html
<!-- ✅ 純文字屬性 -->
<tr data-linker-ref-dom="orders" data-linker-ref-allow="data-status aria-busy">

<!-- ❌ runtime 會拒絕，但也不要嘗試 -->
<tr data-linker-ref-dom="orders" data-linker-ref-allow="data-linker-call">
```

資料決定按鈕要呼叫哪個方法 = 資料能控制行為。`data-linker-*`、`data-state-*`、`data-render-*`、`data-cg-*`、`data-param-*` 永遠不能開。見[表格列與 dom.repeat](/advanced/table-repeat)。

### 3. 種子資料要用關不掉的 JSON

Rust 版沒有 `@linkerRefSeed`。自己輸出 `<script type="application/json" data-linker-ref-seed>` 時，`<`、`>`、`&` 要換成 `<`、`>`、`&`，否則資料裡的 `</script>` 會關掉標籤。[可搜尋清單教學](/tutorials/searchable-list)裡有可以直接拿去用的 helper。

### 4. 片段裡的 inline script

片段插入後，runtime 會執行其中的 `<script>`。所以**片段裡絕不能出現未跳脫的使用者資料**。需要邏輯請寫成 JS 模組，放在 `resources/js/` 的 bundle 裡，或註冊成[自訂動作](/advanced/actions#新增一支動作)。

### 5. 客戶端 state 不放敏感資料

純記憶體、不寫 storage，但同頁面的任何程式碼都讀得到（`cg:state` 事件誰都聽得到）。不放密碼、token、個資。

### 6. 自己寫 JS 時查 `permit()`

bundle 內部的程式碼直接 `import state` 不會被檢查。慣例是先查 render 物件的允許清單：

```js
import permit from './cg/renderObject.js';
import state from './cg/state.js';

const { ok, name } = permit(element, 'state:write');
if (!ok) return;
state.scope(name).set('x', 1);
```

這讓「樣板就是真相」這句話成立。

## CSP

因為沒有 eval 路徑，可以使用不含 `unsafe-eval` 的 CSP。若頁面片段含 inline script，則需要 nonce 或改寫成 bundle 裡的模組。

Laravel for Rust 沒有預設送 CSP 標頭；需要的話寫一個 web middleware 加上 `Content-Security-Policy`。
