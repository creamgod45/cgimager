# 疑難排解

先看 console 與 Network。這套東西被拒絕時**一定**會留下訊息，不會安靜失敗。

## console 訊息

| 訊息開頭 | 意思 | 修法 |
|---|---|---|
| `端點設定缺失` / `端點設定格式錯誤` | 頁面缺少端點 meta，或 `<html>` 沒有 `data-cg-endpoints` | 版型要有 `<html{{ cg_html_attrs() }}>` 與 `{{ cg_head() }}`；web 中介層要有 `share_head` |
| `…被拒絕 —— 這個元素不在任何 data-render-blade-object 裡面` | 祖先鏈上找不到物件 | 用 `runtime::render_object` 包起來 |
| `…被拒絕 —— 物件 "X" 的 data-render-allow 只有 [...]` | 沒給這個動作 | 顯示要 `StateRead`、寫入要 `StateWrite`、渲染要 `Render` |
| `data-render-blade-object 需要名稱` | 值是空字串 | `render_object` 給名稱 |
| `data-render-allow 有不認得的動作 X` | 手寫屬性打錯字 | 用 `render_object` 產生，或只寫 `render`、`state:read`、`state:write` |
| `data-state-class 需要 "key:class" 格式` | 少了冒號 | `data-state-class="advanced:is-open"` |
| `data-state-init：JSON 格式錯誤` | 以 `{` 開頭但不是合法 JSON | 檢查引號，或改用 `k=v`；從 Rust 帶值用 `serde_json` 組 |
| `…無法序列化，略過` | 值裡有函式、DOM 節點或循環參照 | 只放能 JSON 化的資料 |
| `renderBladeAuto：容器需要 id` | `render_auto` 的容器沒有 `id` | 加 `id` |

## Network 狀態碼

| `POST /{prefix}/render` 回 | 原因 | 修法 |
|---|---|---|
| 404 | 前綴不對：頁面與伺服器的 `APP_KEY` 不同，或頁面是舊的 | 重新整理；多台伺服器確認 `APP_KEY` 一致 |
| 419 | render token 用過了或不在 session | 通常是 session 過期或 cookie 被擋；重新整理。自己呼叫端點時記得每次換上回應裡的 `key` |
| 422 `name: The selected name is invalid.` | 名稱沒註冊 | `src/cg/mod.rs` 的 `register()` 有沒有 `render::register(...)`；`data-render-name` 有沒有拼錯 |
| 422 `params.x …` | param 太長或不是字串 | 一個 param 最多 2048 字 |
| 500 | 片段函式回 `Err` | 看伺服器 log |

## 按鈕按了完全沒反應

1. console 有沒有「被拒絕」→ 照上表處理
2. `data-cg-event` 有沒有拼錯（`renderBlade` 大小寫敏感）；用 `render_trigger` 產生就不會錯
3. `resources/js/site.js` 有沒有載入（版型裡的 `{{ vite("resources/js/site.js") }}`）
4. 這段 HTML 是不是自己用 `innerHTML` 插進去的 → 沒經過片段渲染就不會重新綁定
5. Vite 有沒有在跑 / 有沒有 build

## 值存進去了，畫面沒動

- 改的是**取回來的拷貝**：`s.get('o').x = 1` 不會通知，要 `s.merge('o', { x: 1 })`。
- 陣列同理：要 `s.update('list', (l = []) => l.concat(x))`。
- 顯示端與寫入端**不在同一個命名空間**。不同物件下的同名 key 是兩個東西。
- Linker 的 `data` 沒寫進去：觸發元素最近的 render 物件沒有 `StateWrite`。

## 文字一載入就變空白

`data-state-text` 在 key 沒有值時會退回模板裡寫的文字。真的變空白通常是：

- 模板本來就沒寫初值 → 用 `data-state-init="display=0"`
- 有人 `set(key, '')` —— 那是真的設成空字串
- Linker 回了 `.data("x", None::<String>)` → `null`

## 重新渲染後狀態不見了

- 按了 F5？重新整理一定歸零，這是規格。
- 換到另一個分頁？兩個分頁 = 兩份狀態。
- 走了整頁導頁？`pagehide` 會清掉。
- `Page` 模式換頁**不會**清 —— 這種情況也不見了才是真的有問題。

## 片段永遠不會 unchanged

- 片段裡是不是掛了 Linker（`linker::mount` 的屬性）？它每次都產生新 uuid。把掛載點移到外層。
- 片段裡有時間、亂數、CSRF token 之類每次都不同的值？
- 只有 `Components` 模式有指紋。

## 升級後端點回 404

Network 面板確認路徑。若還是舊路徑，重新整理讓頁面與 JS 取得同一版端點設定；多節點部署要確認 `APP_KEY` 一致。

```bash
laravel route:list
```

會列出 `POST /{prefix}/render` 等路由。實際前綴是 `APP_KEY` 的 HMAC，可以在測試裡用 `cg_component::runtime::endpoints::prefix()` 取得。
