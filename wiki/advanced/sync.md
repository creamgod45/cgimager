# 跟 PHP 專案同步

PHP 專案是 HTML、CSS、JavaScript 與翻譯的**唯一來源**。這個 repo 裡從 PHP 搬來的檔案都不要手改 —— 改 PHP，再同步。

## 執行

```bash
python3 scripts/sync-php-assets.py /path/to/CGWebFramework
```

路徑預設是 `$CG_PHP_PATH`，再來是 `../CGWebFramework`（兩個 repo 放在同一層時不用給參數）。PHP repo 要有 `resources/css/app.css` 與 `tests/Snapshots/ComponentShowcase`，否則腳本直接結束。

## 做了什麼

| 產出 | 來源與做法 |
| --- | --- |
| `resources/css/cg-component.css` | 從 PHP `resources/css/app.css` 切出，跟 PHP 的 `ComponentPackageBuilder` 切 `components.css` 的方式相同：primary 色票 fallback、元件依賴的共用區段（notify、中心彈出視窗）、元件 marker 之後全部。元件規則原文照抄 |
| `resources/js/cg/` | **先整個刪掉**，再從 `components.js` 與 `runtime.js` 追 import（靜態與字面量動態 import），複製整個依賴樹；`linker/actions.js` 切在 `// make:linker-action`，只留內建動作。引用未宣告的 npm 套件會直接失敗 |
| `resources/js/cg-lang.json` | runtime 用到的翻譯：`lang/<locale>/linker.php` 整份、`view.php` 的 `notify` 與 `validation`。需要 `php` 指令 |
| `crates/cg-component/tests/fixtures/php/` | PHP 的視覺 snapshot（HTML 與 `manifest.json`） |
| `resources/js/filedrop/` | [FileDrop](/components/file-drop) 的前端：PHP `resources/js/FileDrop/` **先整個刪掉**再原樣複製 |
| `resources/css/filedrop.css` | PHP `app.css` 的 FileDrop 區段，加上它按鈕用到的 `.form-input-button.fit` 規則 |
| `crates/cg-component/resources/filedrop-lang.json` | FileDrop 的介面文字：每個語系的 `lang/<locale>/filedrop.php`。需要 `php` 指令 |

腳本最後檢查 CSS 元件區段的 sha256 有沒有出現在 snapshot manifest 裡，印出 `matches` 或 `DOES NOT MATCH (regenerate the PHP snapshots)`。後者表示 PHP 那邊改了 CSS 卻沒更新 snapshot —— 先回 PHP 專案重產 snapshot。

## 不會被同步、可以自己改的

| 檔案 | 用途 |
|---|---|
| `resources/js/site.js` | 伺服器渲染頁面的入口：import 翻譯、FileDrop、`boot()`、你自己的 `registerLinkerAction` 與事件監聽 |
| `resources/css/site.css` | Tailwind 入口：import `cg-component.css` 與 `filedrop.css`，再加你自己的樣式 |
| `resources/js/cg-translations.js` | 把 `cg-lang.json` 掛成 `window.trans` / `window.__` |
| `crates/cg-component/src/**` | Rust 元件與 runtime |
| `src/cg/**` | 你的片段與 Linker 元件 |

自訂 JS **不要放進 `resources/js/cg/` 或 `resources/js/filedrop/`**，下次同步會被刪掉。

## 同步完

```bash
cargo test --workspace
```

- `php_parity` 告訴你 Rust 元件的輸出有沒有跟上 snapshot。失敗 → 照 diff 改 `crates/cg-component/src/` 的 builder。
- `tests/runtime.rs` 檢查伺服器端的協定。PHP 改了協定（欄位、錯誤形狀、動作）→ 這裡會失敗或要補測試，Rust runtime 要跟著改。
- `BUILTIN_ACTIONS` 要跟 `actions.js` 對得上：見[動作稽核](./commands#稽核)。

```bash
npm run build
```

確認 Vite 能打包新的 JS（新增的 npm 依賴要 `npm install`）。

## 什麼時候要同步

- PHP 專案改了元件的 HTML 或 CSS。
- PHP 專案改了 `resources/js/` 裡 runtime 用到的模組（`state.js`、`linker.js`、`renderBlade.js`、元件 binder…）。
- PHP 專案新增了內建動作 → 同步後還要把規格加進 `BUILTIN_ACTIONS`。
- PHP 專案改了 runtime 的翻譯（`lang/*/linker.php` 等）。
- PHP 專案改了 FileDrop 的 JS、CSS 或 `lang/*/filedrop.php`。
- 新增或調整元件前（先確定 snapshot 是最新的）。

## 什麼東西不在同步範圍

- PHP 專案自己的業務 JS（`resources/js/Events/*` 裡的登入等）—— 只有 runtime 追得到的模組與 FileDrop 會搬。
- `// make:linker-action` 之後的動作（PHP 專案自己加的，例如 `ui.test`）。
- Blade view 與 PHP 程式 —— Rust 版要自己移植，snapshot 是對照標準。

::: tip npm 套件
runtime 的圖表模組會 import `chart.js`、`@amcharts/amcharts5` 等套件，所以 `package.json` 帶著 PHP 版的 npm peers。腳本只允許這份清單裡的套件；只在頁面用到圖表時才會載入。
:::
