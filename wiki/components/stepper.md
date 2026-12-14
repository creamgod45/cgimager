# Stepper

多步驟流程的進度條。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 狀態 | `cg_stepper` | `cg_component::Stepper` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#stepper{rust}

## 樣板用法

```jinja
{{ cg_stepper(steps=[{"key": "cart", "label": "購物車", "status": "complete"}, {"key": "pay", "label": "付款", "status": "current"}, {"key": "done", "label": "完成"}], active="pay") }}
```

函式簽名：

```text
cg_stepper(steps=[], label=, orientation=, active=, numbered=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<nav class="cg-stepper cg-stepper--horizontal" data-component="stepper" aria-label="流程進度">
  <ol class="cg-stepper__list">
    <li class="cg-step cg-step--complete" data-component="step" data-step="cart" data-status="complete">
      <span class="cg-step__content">
        <span class="cg-step__marker">
          <svg class="cg-icon cg-icon--sm" data-component="icon" data-icon="check" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" focusable="false" aria-hidden="true">
            <path d="M5 12.5l4 4L19 6.5" />
          </svg>
        </span>
        <span class="cg-step__text">
          <span class="cg-step__label">購物車</span>
        </span>
      </span>
      <span class="cg-step__connector" aria-hidden="true">
      </span>
    </li>
    <li class="cg-step cg-step--current" data-component="step" data-step="pay" data-status="current">
      <span class="cg-step__content" aria-current="step">
        <span class="cg-step__marker">2</span>
        <span class="cg-step__text">
          <span class="cg-step__label">付款</span>
        </span>
      </span>
      <span class="cg-step__connector" aria-hidden="true">
      </span>
    </li>
    <li class="cg-step cg-step--pending" data-component="step" data-step="done" data-status="pending">
      <span class="cg-step__content">
        <span class="cg-step__marker">3</span>
        <span class="cg-step__text">
          <span class="cg-step__label">完成</span>
        </span>
      </span>
    </li>
  </ol>
</nav>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `list` | `<ol class="cg-stepper__list">` |
| `step` | `<li class="cg-step">` |
| `marker` | `<span class="cg-step__marker">` |
| `dot` | `.cg-step__dot` （上方範例沒有輸出這一層） |
| `connector` | `<span class="cg-step__connector">` |
| `content` | `<span class="cg-step__content">` |
| `text` | `<span class="cg-step__text">` |
| `label` | `<span class="cg-step__label">` |
| `description` | `.cg-step__description` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#stepper-slots{rust}

```jinja
{{ cg_stepper(steps=[{"key": "cart", "label": "購物車", "status": "complete"}, {"key": "pay", "label": "付款", "status": "current"}, {"key": "done", "label": "完成"}], active="pay", slots={"list": "gap-3", "step": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Stepper::new()` |
| `.steps(steps: impl IntoIterator<Item = Step>)` |
| `.push(step: Step)` |
| `.label(label: impl Into<String>)` |
| `.orientation(orientation: &str)` |
| `.active(key: impl Into<String>)` |
| `.numbered(numbered: bool)` |

### Step

| 方法 |
|---|
| `Step::new(key: impl Into<String>, label: impl Into<Content>)` |
| `.description(description: impl Into<String>)` |
| `.url(url: impl Into<String>)` |
| `.status(status: StepStatus)` |
| `.complete()` |
| `.current()` |
| `.error()` |
| `.disabled(disabled: bool)` |
| `.icon(icon: impl Into<IconInput>)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
