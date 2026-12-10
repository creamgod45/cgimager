# vs PHP 版 CGWebFramework

這個 starter 是 PHP 專案的 **Rust 實作**：瀏覽器端的 JavaScript、CSS、元件 HTML 是同一份（由[同步腳本](/advanced/sync)搬過來），伺服器端的協定（端點、欄位、錯誤形狀、動作名稱）照 PHP 版重寫。所以已經會 PHP 版的人，大部分知識可以直接搬過來；差異集中在「PHP 用屬性（attribute）宣告的東西，Rust 寫在程式裡」。

## 一張表看完

| | PHP 版 | Rust starter |
|---|---|---|
| 後端框架 | Laravel | Laravel for Rust 0.1.4（beta） |
| 樣板 | Blade（`@renderObject`、`@linker`…） | MiniJinja + Rust builder；runtime 屬性由 handler 產生 |
| 元件 | 數十個（Badge、Button、Modal、Table、Chart、FileDrop…） | 64 個內建元件（含 Schema、Page、Cluster） |
| 片段白名單 | 用了 `CanRenderCallSafely` 的 Controller | `render::register("名稱", async fn)` 註冊的名稱 |
| Linker 方法白名單 | `#[Computable]` | `METHODS` 常數 |
| 參數驗證 | `#[Validate([...])]`，未宣告的鍵拒絕 | 在 `call` 裡自己讀、自己驗；`args` 是整包 map |
| 登入 | `#[RequiresAuth]`，可匿名 | **一律要登入**（沒有使用者回 401） |
| Email 驗證 | `#[RequiresVerified]` | 在 `call` 裡檢查，回 `LinkerResponse::policy(messages::UNVERIFIED)` |
| 授權 | `#[Authorize('view', Model::class, arg: 'id')]` | `user.authorize(Policy::view, &model).await?` |
| Referer 白名單 | `allowsRefererUrls()`：路徑或路由名稱；`require_referer` 可設定 | `ALLOWS_REFERER_URLS`：只有路徑樣式；沒有 Referer 一律放行 |
| 期限設定 | `config/linker.php` + 環境變數 | 常數：閒置 30 分、續期 90 秒、最長 8 小時、最低間隔 0.8 秒 |
| 實例鎖 | 可設定租期與等待 | 固定 60 秒租期、等 3 秒 |
| 快取方法結果 | `#[Computable(cache: true)]` | 沒有；需要就自己用 `cache::remember`，key 一定要含使用者 |
| 片段指紋 | xxh128 | SHA-256（取前 16 bytes）；瀏覽器只比字串，行為相同 |
| 端點 meta | 絕對網址 | 相對路徑；同源使用沒差別 |
| 分頁 rebase、HTML 壓縮 | 有 | 沒有 |
| `dump()` / `dd()` 除錯面板 | 有 | 沒有；用 `eprintln!` 或 `tracing` |
| `@renderInline` | 有 | 沒有；在 handler 裡直接呼叫你的 render 函式，把 HTML 放進樣板 |
| 新增動作 | `make:linker-action` 產生 PHP + JS 兩邊 | `Action::new("名稱", 參數)` + 在 JS 註冊；見[動作](/advanced/actions) |
| CLI 稽核 | `php artisan linker:list` | 沒有；見[常用指令](/advanced/commands)的 grep 稽核 |

## 沒變的

- **瀏覽器端完全相同。** `data-render-*`、`data-state-*`、`data-linker-*` 的語意、`state.js`、`linker.js`、動作表的 JS 實作，都是 PHP 專案的原檔。
- **錯誤種類相同。** `validation`、`policy`、`expired`、`conflict`、`service`、`fatal`，前端一份 handler。
- **兩種模式相同。** Stateful（伺服器存實例，前端只有 uuid + rev）與 Stateless（簽章 URL）。
- **渲染 token 與指紋協定相同。** 一次性 token、池大小 16、內容沒變回 `unchanged`。
- **端點前綴相同的衍生方式。** 用 `APP_KEY` 做 HMAC-SHA256，PHP 與 Rust 用同一把 key 會得到同一個前綴。

## 同一個 Linker 兩種寫法

PHP：

```php
#[RequiresAuth]
class CounterLinker extends LinkerComponent
{
    public static string $alias = 'counter';

    #[Computable]
    #[Validate(['step' => 'required|integer|between:1,100'])]
    public function setStep(array $args): LinkerResponse
    {
        $this->set('step', (int) $args['step']);

        return $this->ok(['step' => $this->get('step')]);
    }
}
```

Rust：

```rust
#[derive(Default, Serialize, Deserialize)]
pub struct Counter {
    pub count: i64,
    pub step: i64,
}

impl LinkerComponent for Counter {
    const ALIAS: &'static str = "counter";
    const METHODS: &'static [&'static str] = &["increment", "reset", "setStep"];

    async fn call(&mut self, _: &LinkerContext, method: &str, args: Args) -> laravel::Result<LinkerResponse> {
        match method {
            "setStep" => {
                let step = args
                    .get("step")
                    .and_then(|v| v.as_str()?.parse::<i64>().ok().or(v.as_i64()));
                match step {
                    Some(step) if (1..=100).contains(&step) => self.step = step,
                    _ => return Ok(LinkerResponse::validation([("step", "步長必須是 1 到 100 的整數。")])),
                }
            }
            // …
            _ => unreachable!("METHODS lists every method"),
        }
        Ok(LinkerResponse::ok().data("step", self.step))
    }
}
```

差異：

- 狀態是 struct 的欄位（`Serialize + Deserialize`），不是 `$this->set()` 的 key-value。
- `METHODS` 取代 `#[Computable]`；不在清單裡的方法在 `call` 之前就被擋掉，所以 `match` 的 `_` 分支可以 `unreachable!`。
- 驗證在方法裡，失敗回 `LinkerResponse::validation`，錯誤訊息自己寫。

## 選哪一個

- 團隊主力是 PHP、需要完整元件庫 → PHP 版。
- 後端已經是 Rust、只需要少數元件、願意自己移植缺的 → 這個 starter。
- 兩邊共用畫面：同一份 snapshot 是兩邊的唯一真相，Rust 的 [parity 測試](/advanced/testing#php-parity)會告訴你有沒有對齊。
