# 情境食譜

## 展開列撐過重新整理列表

```rust
pub fn markup(orders: &[Order]) -> String {
    let mut html = String::new();
    for order in orders {
        let key = format!("open{}", order.id);
        html.push_str(&format!(
            r#"<button type="button" data-state-toggle="{key}">#{id}</button><div data-state-show="{key}">…明細…</div>"#,
            id = order.id,
        ));
    }
    html
}
```

```html
<section id="orders"{{ orders_attrs }}>   <!-- render_object("orders", &[Render, StateRead, StateWrite]) -->
    <div id="orders-list">{{ list }}</div>
    {{ refresh }}                         <!-- render_trigger("orders", Components, Some("#orders-list"), &[]) -->
</section>
```

列表被整段換掉，展開的那幾列依然展開。`open{id}` 只用數字 id 組成，不需要跳脫；含使用者文字的值一定要 `escape`。

## 表單：驗證失敗也不丟字

```html
<form{{ form_attrs }}>
    <input name="name"  data-state-bind="name"  value="{{ customer.name }}">
    <input name="email" data-state-bind="email" value="{{ customer.email }}">
    {{ cg_button("儲存", type="submit", attrs={"data-linker-call": "save", "data-linker-args": "form"}) }}
</form>
```

Linker 驗證失敗時表單不會被重畫，欄位上的錯誤由 runtime 畫。存檔成功那條路要清掉狀態，否則重畫後舊輸入會蓋掉伺服器回傳的新值：

```rust
Ok(LinkerResponse::ok()
    .then(Action::toast("success", "已儲存"))
    .then(Action::state_clear("customerForm"))
    .then(Action::new(
        "render.fragment",
        json!({ "target": "#customer-form", "name": "customer.form", "fresh": true }),
    ).map_err(laravel::Error::msg)?))
```

## 相依欄位

```html
<select name="method" data-state-bind="method">
    <option value="pickup">自取</option>
    <option value="delivery">宅配</option>
</select>

<div data-state-is="method=delivery">…地址欄…</div>
```

只是比較就用 `data-state-is`。需要真正的衍生計算（例如依金額決定運費），讓 Linker 算完回 `data`。

## 跨物件共用一個值

```html
<span data-state-text="@cartCount">0</span>
```

`@` 前綴走全域 key，權限仍以所在物件為準。少用，而且命名要讓人一眼看出是共用的。

`@` 只在 `data-state-*` 屬性裡有效。Linker 的 `data` 與 `state.set` 動作一律寫進某個命名空間（`.data("@cartCount", 3)` 會存成 `物件名稱:@cartCount`，不是全域的 `cartCount`），所以要由伺服器更新的共用值，請放在一個固定的物件名稱底下，用 `Action::state_set("cart", "count", 3)` 寫、在各處用 render 物件 `cart` 包起來讀。

## 同一頁放兩份計算機

```rust
let all = [Allow::Render, Allow::StateRead, Allow::StateWrite];
view("calc", data! {})
    .with_html("calc_a", Html::raw(runtime::render_object("calcA", &all).render(&[])))
    .with_html("calc_b", Html::raw(runtime::render_object("calcB", &all).render(&[])));
```

```html
<section{{ calc_a }}>{% include "partials/calculator.html" %}</section>
<section{{ calc_b }}>{% include "partials/calculator.html" %}</section>
```

## 片段裡放元件

片段函式回 `Html`，可以直接組元件：

```rust
pub async fn render(input: RenderInput) -> laravel::Result<Html> {
    let status = Badge::new("已付款").color(Color::Success).icon("check").render();
    let edit = Button::new("編輯")
        .variant(Variant::Outline)
        .attributes(runtime::render_trigger("order.form", RenderMethod::Components, Some("#detail"), &[]))
        .render();

    Ok(Html::raw(format!("<div class=\"flex gap-2\">{}{}</div>", status.as_str(), edit.as_str())))
}
```

範例專案的 `src/cg/clock.rs` 就是這樣在片段裡放一個 `Badge`。

## 用 toast 顯示伺服器訊息

```rust
runtime::render_trigger("clock", RenderMethod::Toast, None, &[])
```

`Toast` 每次長出一個新的通知節點，不需要 target。

## Code review 檢查表

- [ ] 每個用到 `data-state-*` / 片段渲染的區塊都在 render 物件裡
- [ ] 允許清單只給用得到的 `Allow`
- [ ] 送伺服器的 `params` 是明挑的，不是整包狀態
- [ ] 片段函式對每個 param 都自己驗過，插值都 `escape`
- [ ] 片段沒有輸出依使用者而定的私人資料
- [ ] 存檔成功路徑有清狀態
- [ ] 手寫的 `subscribe()` 有收 `off()`
- [ ] 沒有把密碼、檔案、金額放進狀態
