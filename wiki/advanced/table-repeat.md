# 表格列與 dom.repeat

列表每一列都長一樣時，不必每次把整段 HTML 傳回來。做法是：

1. 頁面上放一列**隱藏的參考模板**（`data-linker-ref-dom`）。
2. Linker 方法回傳內建動作 **`dom.repeat`**，只帶資料。
3. 瀏覽器複製模板、把 `%欄位%` 填好、貼回 table。

```mermaid
flowchart LR
    T["隱藏模板列<br/>&lt;tr data-linker-ref-dom&gt;"] --> C["複製 × N"]
    D["dom.repeat<br/>{ ref, items }"] --> C
    C --> F["填 %欄位%<br/>（textContent / setAttribute）"]
    F --> P["貼回 tbody"]
    P --> B["派 cg:rendered → 綁定新列的 data-linker-call"]
```

在 Rust 版，這也是**依使用者而不同的列表**的標準作法：片段函式看不到使用者，Linker 方法看得到（`context.user`）。

## 完整範例：預算列表

### 樣板

```html
<div{{ budget_attrs }}>                                       <!-- 所有掛勾點都要在掛載點裡 -->
    <p>共 <span data-linker-ref-meta="budget:total">0</span> 筆，
       第 <span data-linker-ref-meta="budget:current_page">1</span> 頁</p>

    <table>
        <thead>
            <tr><th>年度</th><th>月份</th><th>金額</th><th></th></tr>
        </thead>
        <tbody>
            <!-- 1. 隱藏模板：不顯示、不綁事件 -->
            <tr class="hidden" data-linker-ref-dom="budget">
                <td>%year%</td>
                <td>%month%</td>
                <td class="amount">%amount%</td>
                <td>
                    <button data-linker-call="delete"
                            data-linker-args='{"id": %id%}'
                            data-linker-confirm="刪除這一筆？"
                            data-linker-confirm-danger>刪除</button>
                </td>
            </tr>

            <!-- 2. 空狀態（選用）。有資料就在伺服器端先加 hidden，避免閃爍 -->
            <tr data-linker-ref-empty="budget"{% if total > 0 %} class="hidden"{% endif %}>
                <td colspan="4">沒有資料</td>
            </tr>
        </tbody>
    </table>

    <button data-linker-call="show" data-linker-args='{"page": 2}'>下一頁</button>

    <!-- 3. 首屏資料：嵌在頁面裡，不用再多一次往返 -->
    {{ seed }}
</div>
```

### 元件

```rust
#[derive(Default, Serialize, Deserialize)]
pub struct BudgetList {
    page: u64,
}

impl LinkerComponent for BudgetList {
    const ALIAS: &'static str = "budget";
    const METHODS: &'static [&'static str] = &["show", "delete"];

    async fn call(&mut self, context: &LinkerContext, method: &str, args: Args) -> laravel::Result<LinkerResponse> {
        let user = User::find_or_fail(context.user.parse::<i64>()?).await?;

        match method {
            "show" => {
                let page = args.get("page").and_then(|v| v.as_str()?.parse().ok().or(v.as_u64())).unwrap_or(1);
                self.page = page.clamp(1, 10_000);
            }
            "delete" => {
                let Some(id) = args.get("id").and_then(Value::as_i64) else {
                    return Ok(LinkerResponse::validation([("id", "缺少編號。")]));
                };
                let budget = Budget::find_or_fail(id).await?;
                user.authorize(BudgetPolicy::delete, &budget).await?;
                budget.delete().await?;
            }
            _ => unreachable!("METHODS lists every method"),
        }

        let items = page(&user, self.page).await?;
        Ok(LinkerResponse::ok().then(
            Action::new("dom.repeat", json!({ "ref": "budget", "items": items, "mode": "replace" }))
                .map_err(laravel::Error::msg)?,
        ))
    }
}

/// 種子與 dom.repeat 共用，兩邊的資料形狀一定一樣。
pub async fn page(user: &User, page: u64) -> laravel::Result<Value> {
    const PER_PAGE: u64 = 20;
    let query = Budget::query().filter(Budget::user_id.eq(user.id));
    let total = query.clone().count().await?;
    let rows = query
        .order_by(Budget::year.desc())
        .offset((page - 1) * PER_PAGE)
        .limit(PER_PAGE)
        .get()
        .await?;

    Ok(json!({
        "data": rows.iter().map(|b| json!({ "id": b.id, "year": b.year, "month": b.month, "amount": b.amount })).collect::<Vec<_>>(),
        "total": total,
        "current_page": page,
        "last_page": total.div_ceil(PER_PAGE).max(1),
    }))
}
```

（`Budget`、`BudgetPolicy` 是示意；query builder 的寫法以 Laravel for Rust 文件為準。完整可跑的版本見[可搜尋清單教學](/tutorials/searchable-list)。）

### Handler

```rust
pub async fn index(user: Authenticated<User>) -> laravel::Result<View> {
    let mount = linker::mount::<BudgetList, User>(&user, linker::Args::new()).await?;
    let first = budget::page(&user, 1).await?;

    Ok(view("budget.index", data! { total => first["total"].as_u64().unwrap_or(0) })
        .with_html("budget_attrs", Html::raw(mount.html()))
        .with_html("seed", Html::raw(seed("budget", &first))))
}
```

`seed()` 見下一節。

## 首屏資料與種子

PHP 版有 `@linkerRefSeed`；Rust 版自己輸出同樣的標籤：

```rust
/// `<script type="application/json" data-linker-ref-seed>`：關不掉標籤的 JSON。
fn seed(name: &str, items: &impl serde::Serialize) -> String {
    let json = serde_json::to_string(items)
        .unwrap_or_else(|_| "null".into())
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026");

    format!(
        r#"<script type="application/json" data-linker-ref-seed="{}">{json}</script>"#,
        cg_component::escape(name)
    )
}
```

- 瀏覽器在掛載點綁定時讀這個 script，對同名模板跑一次 `dom.repeat`（只套用一次）。
- `<` `>` `&` 一定要換掉：資料裡的 `</script>` 會關掉標籤。
- 放在掛載點**裡面**。

## dom.repeat 參數

| 參數 | 型別 | 說明 |
|---|---|---|
| `items` | array | 陣列，或 paginator 形狀（`data` + `total` + `current_page`…） |
| `ref` | string? | 模板名稱，對應 `data-linker-ref-dom` |
| `mode` | string? | `replace`（預設）/ `append` / `prepend` |

- `replace` 會清掉同一層裡除了模板與空狀態以外的所有東西，**包含伺服器第一次渲染的列**。
- `append` 適合「載入更多」、無限捲動。
- 沒有 `Action::repeat` 捷徑，用 `Action::new("dom.repeat", json!({...}))`；參數型別在 Rust 端就會檢查。

## 標記一覽

| 標記 | 作用 |
|---|---|
| `data-linker-ref-dom="名稱"` | 模板。複製本會拿掉這個屬性、`hidden` 屬性與 `hidden` class，改標 `data-linker-ref-clone` |
| `data-linker-ref-empty="名稱"` | 0 筆時顯示、有資料時隱藏 |
| `data-linker-ref-meta="名稱:欄位"` | 填 items 頂層欄位（`total`、`current_page`、`last_page`…） |
| `data-linker-ref-allow="data-x aria-y"` | 額外允許填值的純文字屬性 |
| `data-linker-ref-seed="名稱"` | 首屏資料（JSON script，只套用一次） |
| `%欄位%`、`%a.b%` | 該列的值（可巢狀） |
| `%lang:群組.key%` | `window.trans` 的翻譯（`cg-lang.json`），`:欄位` 換成該列的值 |

## 佔位符能放哪

整個流程不經過 HTML 解析器。位置由白名單決定：

| 位置 | 檢查 |
|---|---|
| `td` `th` `span` `div` `p` `a` `button` `label` `li` `option` `h1`–`h6`… 的文字 | 當文字；`script` `style` `textarea` `svg` 裡的清空 |
| `title` `alt` `placeholder` `value` `label` `datetime` `aria-label`… | 純文字 |
| `colspan` `rowspan` `min` `max` `step` `aria-value*` | 不是數字就移除 |
| `class` | 每個字只能是英數與 `- _ : / . [ ]` |
| `href`（`<a>` `<area>`）、`src`（`<img>` `<source>` `<audio>` `<video>` `<track>`） | 只放行 http(s)、mailto、tel、相對網址 |
| `data-linker-args` | 值用 JSON 編碼，結果不是合法 JSON 就移除 |

其他屬性（`id`、`name`、`style`、`on*`、`data-linker-call`…）只要有佔位符，**整個屬性會被移除**並在 console 警告。

## 選 dom.repeat 還是片段

| | `dom.repeat` | `render.fragment` |
|---|---|---|
| 傳輸 | 只有 JSON 資料 | 整段 HTML |
| 列的結構 | 每列一樣 | 可以每列不同、可含條件區塊 |
| 依使用者而不同 | 可以（Linker 看得到使用者） | **不行**（片段函式看不到使用者） |
| 樣板邏輯（`{% if %}`） | 不能在列內用 | 可以 |
| 無 JS | 只看得到空狀態與伺服器渲染的列 | 首屏照常 |
| 適合 | 大表格、分頁、載入更多、即時更新、個人資料 | 結構複雜的公開卡片、說明區塊 |

## 常見錯誤

- **模板沒在掛載點裡** → `dom.repeat` 只在掛載點內找模板。
- **空狀態閃一下** → 伺服器端依 `total` 先加 `hidden`。
- **按鈕在複製列上沒反應** → `data-linker-call` 寫在模板上就好，貼上後會派 `cg:rendered` 自動綁定；不要寫在 `data-linker-ref-allow` 裡。
- **想用 `%id%` 當元素 id** → `id` 不在白名單，會被整個移除。改用 `data-*` 並加進 `data-linker-ref-allow`。
- **`Action::new` 回 `Err`** → `items` 不是陣列或物件、`mode` 不是字串，或多了不認得的參數。
