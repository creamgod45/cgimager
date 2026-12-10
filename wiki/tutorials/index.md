# 實作教學

從零做出完整模組，每一步都說明為什麼這樣寫。兩篇的程式碼都走過 `cargo clippy` 與 HTTP 功能測試（`app.post(endpoints::linker_url())…`），照抄可以跑。

| 教學 | 會用到 | 時間 |
|---|---|---|
| [可搜尋的客戶列表](./searchable-list) | Model + policy、Stateful Linker、state、`dom.repeat` 與首屏種子、二次確認 | 25 分鐘 |
| [多步驟精靈](./wizard) | Stateful Linker、伺服器步驟 guard、`data-state-is-class`、`catch` pipeline | 25 分鐘 |

開始前請先讀完[心智模型](/guide/mental-model)，並確認 `laravel dev` 跑得起來、`/runtime` 的示範能用。

兩篇都需要登入的使用者（Linker 端點一律要登入）。本機可以先用 `/runtime` 的「用示範帳號登入」。

做完可以對照專案裡的範例：

- `/runtime` —— `src/cg/counter.rs`（Stateful）、`src/cg/greeter.rs`（Stateless）、`src/cg/clock.rs`（片段）
- `tests/runtime.rs` —— 這些範例的 HTTP 測試，寫自己的測試時照這個樣子
