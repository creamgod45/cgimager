# Validation Errors & Old Input

When a form fails validation, Laravel redirects back and stores the errors and the submitted input in the session. cg-component's form fields read both **on their own**, like the PHP `Field`: the error message appears under the field and the control is filled with what the user sent, without calling `.error()` or `.value()` on each field.

## How it works

`CgServiceProvider` adds `cg_component::share_form_state` to the `web` middleware group. It copies the session's `errors` and old input into the request's context, so every field rendered during that request finds them. That covers fields built with Rust in a handler and fields drawn with `cg_*` functions in a template.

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
    Redirect::back().with("status", format!("Received {}", contact.name))
}

pub async fn show() -> laravel::Result<View> {
    // No .error() / .value(): back on this page after a failed store, the fields pick them up.
    let contact = Schema::form()
        .action("/contact")
        .csrf(Some(&laravel::session::csrf_token()?))
        .push((
            TextInput::new("name", "Name").required(true),
            TextInput::new("email", "Email").input_type("email"),
            Button::new("Send").button_type(ButtonType::Submit),
        ));
    Ok(view("contact", ()).with_html("contact", contact.render()))
}
```

Templates work the same way:

```jinja
<form method="POST" action="/contact" novalidate>
    {{ csrf_field() }}
    {{ cg_text_input("name", label="Name") }}
    {{ cg_text_input("email", label="Email", type="email") }}
    {{ cg_button("Send", type="submit") }}
</form>
```

After a failed submission the `name` field renders:

```html
<div class="cg-field has-error" data-field="name">
  …
  <input … aria-invalid="true" aria-describedby="cg-field-name-error">
  <p id="cg-field-name-error" class="cg-field__error" role="alert">…</p>
</div>
```

## Rules

- **Explicit wins**: a non-empty `.error("…")` (template `error="…"`) is used as is; only without one is the session read. Old input, as in PHP, replaces the default given with `.value()` whenever it was submitted.
- **Field names**: HTML names are looked up in dot notation, so `user[email]` reads `user.email` and `tags[]` reads `tags`.
- **Several forms on one page**: `.error_bag("login")` (template `error_bag="login"`) reads that named form's errors. Without it, the default form is used.
- **Passwords aren't refilled**: a `TextInput` with `input_type("password")` ignores old input, which Laravel doesn't store anyway.
- **Fields that refill old input**: TextInput, TextArea, DateInput, DatePicker, Select (including multiple), Combobox, SegmentedControl, Slider, Rating, ColorPicker. RichTextEditor shows errors but doesn't refill: its input is HTML, and the Rust port has no sanitizer like PHP's yet, so it can't be echoed back. Checkbox, Toggle and RadioButton don't refill, as in PHP.
- **Routes without a session** (such as the `api` group) and code outside a request (unit tests, background jobs) read nothing, and fields render as configured.

## Testing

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
