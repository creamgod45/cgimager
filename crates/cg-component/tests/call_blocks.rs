use laravel::view::minijinja::{AutoEscape, Environment};

fn environment() -> Environment<'static> {
    let mut environment = Environment::new();
    environment.set_auto_escape_callback(|_| AutoEscape::Html);
    cg_component::jinja::add_functions(&mut environment);
    environment
}

fn render(template: &str) -> String {
    environment().render_str(template, ()).expect("template renders")
}

fn error(template: &str) -> String {
    environment().render_str(template, ()).unwrap_err().to_string()
}

#[test]
fn a_call_block_renders_like_the_body_keyword() {
    let fields = r#"{{ cg_text_input("q", label="關鍵字") }}<p>a &amp; b</p>"#;
    assert_eq!(
        render(&format!(
            r#"{{% call cg_drawer("f", title="篩選") %}}{fields}{{% endcall %}}"#
        )),
        render(&format!(
            r#"{{% set b %}}{fields}{{% endset %}}{{{{ cg_drawer("f", title="篩選", body=b) }}}}"#
        )),
    );
    assert_eq!(
        render(&format!(r#"{{% call cg_card(title="T") %}}{fields}{{% endcall %}}"#)),
        render(&format!(
            r#"{{% set b %}}{fields}{{% endset %}}{{{{ cg_card(title="T", body=b) }}}}"#
        )),
    );
}

#[test]
fn named_slots_fill_the_footer_and_actions() {
    let block = render(
        r#"{% call cg_modal("m", title="篩選") %}
            {{ cg_text_input("q", label="關鍵字") }}
            {% call cg_slot("footer") %}{{ cg_button("取消") }}{% endcall %}
            {% call cg_slot("footer") %}{{ cg_button("套用") }}{% endcall %}
        {% endcall %}"#,
    );
    let keyword = render(
        r#"{% set actions %}{{ cg_button("取消") }}{{ cg_button("套用") }}{% endset %}
           {%- call cg_modal("m", title="篩選", footer=actions) %}
            {{ cg_text_input("q", label="關鍵字") }}
        {% endcall %}"#,
    );
    let foot = |html: &str| html[html.find("<footer").expect("footer")..].to_owned();
    assert_eq!(foot(&block), foot(&keyword));
    assert!(block.contains(r#"<footer class="cg-modal-foot">"#), "{block}");
    assert!(!block[..block.find("<footer").unwrap()].contains("套用"), "{block}");

    let card = render(
        r#"{% call cg_card(title="T") %}內容{% call cg_slot("actions") %}{{ cg_button("編輯") }}{% endcall %}{% endcall %}"#,
    );
    assert!(card.contains(r#"<footer class="cg-card__actions">"#), "{card}");
}

#[test]
fn slots_go_to_the_innermost_container() {
    let html = render(
        r#"{% call cg_drawer("d", title="外") %}
            {% call cg_card(title="內") %}卡片{% call cg_slot("actions") %}<i>card</i>{% endcall %}{% endcall %}
            {% call cg_slot("footer") %}<i>drawer</i>{% endcall %}
        {% endcall %}"#,
    );
    let card = &html[html.find("cg-card__actions").unwrap()..];
    assert!(
        card.starts_with(r#"cg-card__actions">"#) && card.contains("<i>card</i>"),
        "{html}"
    );
    let foot = &html[html.find("cg-modal-foot").unwrap()..];
    assert!(
        foot.contains("<i>drawer</i>") && !foot.contains("<i>card</i>"),
        "{html}"
    );
}

#[test]
fn positional_content_can_come_from_the_block() {
    assert!(render(r#"{% call cg_alert(title="注意") %}<b>已儲存</b>{% call cg_slot("actions") %}{{ cg_button("復原") }}{% endcall %}{% endcall %}"#)
        .contains("<b>已儲存</b>"));
    assert!(
        render(r#"{% call cg_popover("<button>?</button>"|safe, title="說明") %}說明文字{% endcall %}"#)
            .contains("說明文字")
    );
    assert!(
        render(r#"{% call cg_stack(gap="sm") %}<span>a</span><span>b</span>{% endcall %}"#)
            .contains("<span>a</span><span>b</span>")
    );
    assert!(
        render(r#"{% call cg_field_set("聯絡") %}{{ cg_text_input("tel", label="電話") }}{% endcall %}"#)
            .contains("cg-fieldset__content")
    );
    assert!(
        render(r#"{% call cg_schema(kind="form", action="/x") %}{{ cg_text_input("a", label="A") }}{% endcall %}"#)
            .contains("<form")
    );
}

#[test]
fn ambiguous_or_misplaced_blocks_are_errors() {
    assert!(
        error(r#"{% call cg_drawer("f", title="x", body="a") %}b{% endcall %}"#)
            .contains("cg_drawer 的 body= 和 {% call %} 區塊內容只能擇一")
    );
    assert!(
        error(r#"{% call cg_alert("a") %}b{% endcall %}"#)
            .contains("cg_alert 的 message 和 {% call %} 區塊內容只能擇一")
    );
    assert!(
        error(r#"{% call cg_drawer("f", title="x") %}{% call cg_slot("fotter") %}b{% endcall %}{% endcall %}"#)
            .contains("cg_drawer 沒有 slot [fotter]；可用：footer")
    );
    assert!(
        error(r#"{% call cg_stack() %}{% call cg_slot("footer") %}b{% endcall %}{% endcall %}"#)
            .contains("cg_stack 沒有具名 slot [footer]")
    );
    assert!(
        error(r#"{% call cg_slot("footer") %}b{% endcall %}"#).contains("cg_slot 只能放在元件的 {% call %} 區塊裡")
    );
    assert!(error(r#"{{ cg_slot("footer") }}"#).contains(r#"cg_slot 要寫成 {% call cg_slot("footer") %}"#));
    assert!(error(r#"{% call cg_badge("x") %}b{% endcall %}"#).contains("這個樣板函式不接受 {% call %} 區塊"));
    assert!(error(r#"{{ cg_alert() }}"#).contains("cg_alert 需要 message 或 {% call %} 區塊內容"));
}

#[test]
fn a_block_with_only_named_slots_has_no_body() {
    // 只放 footer 時 body 仍可用 body= 給
    let html = render(
        r#"{% call cg_modal("m", title="x", body="內容") %}
        {% call cg_slot("footer") %}{{ cg_button("OK") }}{% endcall %}
    {% endcall %}"#,
    );
    assert!(html.contains("內容") && html.contains("cg-modal-foot"), "{html}");
}
