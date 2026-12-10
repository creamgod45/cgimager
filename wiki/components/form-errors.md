# 驗證錯誤與舊值

表單驗證失敗時，Laravel 會把使用者導回原頁，並把錯誤與送出的內容存進 session。cg-component 的表單欄位會**自己**讀這兩樣東西，跟 PHP 版 `Field` 一樣：欄位底下出現錯誤訊息，輸入框填回剛才送出的值，不必在每個欄位手動呼叫 `.error()` 或 `.value()`。

## 運作方式

`CgServiceProvider` 會在 `web` 中介層群組加上 `cg_component::share_form_state`。它把 session 裡的 `errors` 與舊值放進這次請求的 context，所以同一個請求裡算出來的欄位都讀得到。不管是 handler 裡用 Rust 組的，還是樣板裡用 `cg_*` 函式畫的，都一樣。

```rust
#[laravel::input]
#[validate(anyone)]
pub struct StoreContact {
    #[validate(required, max_length(50))]
    name: String,
    #[validate(required, email)]
    email: String,
}

pub async fn store(Valid(contact): Valid<StoreContact>) -> Redirect {
    Redirect::back().with("status", format!("已收到 {}", contact.name))
}

pub async fn show() -> laravel::Result<View> {
    // 不用 .error() / .value()：驗證失敗回到這頁時，欄位會自己帶上錯誤與舊值。
    let contact = Schema::form()
        .action("/contact")
        .csrf(Some(&laravel::session::csrf_token()?))
        .push((
            TextInput::new("name", "姓名").required(true),
            TextInput::new("email", "Email").input_type("email"),
            Button::new("送出").button_type(ButtonType::Submit),
        ));
    Ok(view("contact", ()).with_html("contact", contact.render()))
}
```

樣板也一樣：

```jinja
<form method="POST" action="/contact" novalidate>
    {{ csrf_field() }}
    {{ cg_text_input("name", label="姓名") }}
    {{ cg_text_input("email", label="Email", type="email") }}
    {{ cg_button("送出", type="submit") }}
</form>
```

驗證失敗後，`name` 欄位會輸出：

```html
<div class="cg-field has-error" data-field="name">
  …
  <input … aria-invalid="true" aria-describedby="cg-field-name-error">
  <p id="cg-field-name-error" class="cg-field__error" role="alert">…</p>
</div>
```

## 規則

- **明確指定的優先**：`.error("…")`（樣板 `error="…"`）有值就用它，沒有才讀 session。舊值則跟 PHP 一樣，有送出過就蓋掉 `.value()` 給的預設值。
- **欄位名稱**：HTML 名稱會換成驗證用的點記法去查，`user[email]` 查 `user.email`，`tags[]` 查 `tags`。
- **同一頁多個表單**：用 `.error_bag("login")`（樣板 `error_bag="login"`）讀指定表單的錯誤，對應驗證時的表單名稱。沒指定時讀預設表單。
- **密碼不回填**：`input_type("password")` 的 TextInput 不讀舊值，Laravel 本來也不會存密碼。
- **會回填舊值的欄位**：TextInput、TextArea、DateInput、DatePicker、Select（含多選）、Combobox、SegmentedControl、Slider、Rating、ColorPicker。RichTextEditor 只顯示錯誤、不回填舊值：送出的是 HTML，Rust 版還沒有 PHP 那樣的消毒器，不能原樣輸出。Checkbox、Toggle、RadioButton 跟 PHP 一樣不回填。
- **沒有 session 的路由**（例如 `api` 群組）或請求以外的地方（單元測試、背景工作）不會讀到任何東西，欄位照原本設定輸出。

## 測試

```rust
#[laravel::test]
async fn fields_show_errors_and_old_input(app: Application) {
    app.post("/contact")
        .from("/contact")
        .form([("name", ""), ("email", "not-an-email")])
        .follow_redirects()
        .await
        .assert_ok()
        .assert_see_html(r#"<p id="cg-field-name-error" class="cg-field__error" role="alert">"#)
        .assert_see_html(r#"value="not-an-email""#);
}
```
