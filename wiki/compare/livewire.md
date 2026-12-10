# vs Livewire

Livewire 是 PHP 版設計時最直接的參照對象；Rust starter 繼承了同樣的答案。兩者都讓你只寫後端就有互動，但對「狀態」與「暴露面」的答案不同。

## 核心差異

| | Livewire | Linker（Rust） |
|---|---|---|
| 狀態 | 隨每次請求往返（snapshot + 簽章校驗） | **只在伺服器**（序列化後存 Cache），前端拿 uuid + rev |
| 暴露面 | 元件的 public 方法與 public 屬性 | **只有 `METHODS` 列出的方法**；struct 欄位根本不送到前端 |
| 參數 | 方法參數 + 綁定屬性 | `call` 收到整包 `args`，你挑需要的鍵來驗 |
| 回傳 | 重新渲染元件 HTML，morph 進 DOM | `data` + 具名動作；要 HTML 就用 `Action::render_fragment` |
| 伺服器叫瀏覽器 | `$this->js()`、dispatch 事件 | 動作表（`ui.toast`、`render.fragment`…），沒有任意 JS |
| 錯誤 | 驗證錯誤內建；其他自訂 | 固定 kind，前端一份 handler |
| 綁定 | `wire:model` 雙向綁到伺服器屬性 | `data-state-bind` 綁到**客戶端** state；伺服器只在你呼叫時收到值 |
| 語言 | PHP | Rust；欄位型別由編譯器檢查 |

## 同一個功能兩種寫法

### Livewire 風格

```php
class TicketWizard extends Component
{
    public int $step = 1;
    public string $subject = '';

    public function next()
    {
        $this->validate(['subject' => 'required|max:120']);
        $this->step = 2;
    }
}
```

```blade
<input wire:model="subject">
<button wire:click="next">下一步</button>
@if ($step === 2) … @endif
```

### Linker 風格

```rust
#[derive(Default, Serialize, Deserialize)]
pub struct TicketWizard {
    step: u8,
    subject: String,
}

impl LinkerComponent for TicketWizard {
    const ALIAS: &'static str = "ticketWizard";
    const METHODS: &'static [&'static str] = &["saveSubject"];

    async fn mount(&mut self, _: &LinkerContext, _: &Args) -> laravel::Result<()> {
        self.step = 1;
        Ok(())
    }

    async fn call(&mut self, _: &LinkerContext, method: &str, args: Args) -> laravel::Result<LinkerResponse> {
        match method {
            "saveSubject" => {
                let subject = args.get("subject").and_then(Value::as_str).unwrap_or_default().trim();
                if subject.is_empty() || subject.chars().count() > 120 {
                    return Ok(LinkerResponse::validation([("subject", "主旨必填，最多 120 字。")]));
                }
                self.subject = subject.to_owned();
                self.step = 2;
                Ok(LinkerResponse::ok().data("step", self.step))
            }
            _ => unreachable!("METHODS lists every method"),
        }
    }
}
```

```html
<div{{ wizard_attrs }} data-state-init="step=1">
    <form data-state-is="step=1">
        <input name="subject" data-state-bind="subject">
        {{ cg_button("下一步", type="submit", attrs={"data-linker-call": "saveSubject", "data-linker-args": "form"}) }}
    </form>
    <div data-state-is="step=2">…</div>
</div>
```

`wizard_attrs` 是 handler 組好的 `linker::mount::<TicketWizard, User>` 掛載屬性加上 render 物件屬性。完整版見[多步驟精靈教學](/tutorials/wizard)。

## 差異帶來什麼

**Linker 比較安全的地方**

- `step` 不在前端。不需要靠「鎖定屬性」或簽章防止竄改 —— 竄改的對象不存在。
- 新增一個 `pub fn` 不會意外變成端點；忘了加進 `METHODS` 的後果是「功能不會動」（`policy`）。
- 沒有 eval 路徑，CSP 不需要 `unsafe-eval`。

**Livewire 比較方便的地方**

- 生態系、文件、社群、第三方元件。
- 伺服器屬性直接就是樣板變數，不需要區分「伺服器狀態」與「客戶端顯示值」。
- morph 會盡量保留 DOM，不必刻意切片段大小。
- 宣告式驗證；Rust 版每個方法要自己寫驗證。

**取捨**

- Stateful 實例要存 Cache；多台機器要共用 Redis（或資料庫 cache store）。
- 重新整理後實例消失。要續填請寫 DB 草稿。
- 狀態 struct 改欄位後，舊實例反序列化失敗會回 `expired`，使用者重新整理即可 —— 部署時要知道這件事。
