use cg_component::{Badge, Button, ButtonType, Color, Component};
use laravel::view::minijinja::Environment;

fn render(template: &str) -> String {
    let mut environment = Environment::new();
    environment.set_auto_escape_callback(|_| laravel::view::minijinja::AutoEscape::Html);
    cg_component::jinja::add_functions(&mut environment);

    environment.render_str(template, ()).expect("template renders")
}

#[test]
fn template_functions_render_the_same_markup_as_the_builders() {
    assert_eq!(
        render(r#"{{ cg_badge("Draft", color="warning") }}"#),
        Badge::new("Draft").color(Color::Warning).render().into_string()
    );

    assert_eq!(
        render(r#"{{ cg_button("Save", icon="check", type="submit", attrs={"class": "w-full", "data-x": 1}) }}"#),
        Button::new("Save")
            .icon("check")
            .button_type(ButtonType::Submit)
            .class("w-full")
            .attribute("data-x", "1")
            .render()
            .into_string(),
    );
}

#[test]
fn template_labels_are_escaped_unless_marked_safe() {
    assert!(render(r#"{{ cg_badge("<b>x</b>") }}"#).contains("&lt;b&gt;x&lt;/b&gt;"));
    assert!(render(r#"{{ cg_badge("<b>x</b>"|safe) }}"#).contains("<b>x</b>"));
}

#[test]
fn invalid_options_fail_with_the_php_message() {
    let mut environment = Environment::new();
    cg_component::jinja::add_functions(&mut environment);

    let error = environment
        .render_str(r#"{{ cg_badge("x", color="pink") }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("color 不支援 [pink]"), "{error}");

    let error = environment
        .render_str(r#"{{ cg_button("x", icon_only=true) }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("iconOnly Action 必須設定 icon"), "{error}");

    let error = environment
        .render_str(r#"{{ cg_badge("x", colour="red") }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("colour"), "{error}");
}

#[test]
fn boolean_button_values_follow_php() {
    assert!(render(r#"{{ cg_button("x", name="flag", value=true) }}"#).contains(r#"name="flag" value="1""#));
}

#[test]
fn all_61_template_functions_render_from_minijinja() {
    let calls = [
        r#"{{ cg_badge("New") }}"#,
        r#"{{ cg_heading("Title", level=2) }}"#,
        r#"{{ cg_icon("check") }}"#,
        r#"{{ cg_image("/a.png", alt="A") }}"#,
        r#"{{ cg_label("Name", for="name") }}"#,
        r#"{{ cg_separator() }}"#,
        r#"{{ cg_stack(items=[cg_badge("A")]) }}"#,
        r#"{{ cg_button("Save") }}"#,
        r#"{{ cg_button_group(items=[cg_button("A")]) }}"#,
        r#"{{ cg_dropdown_menu("More", items=[cg_button("Edit")]) }}"#,
        r#"{{ cg_link("Docs", "/docs") }}"#,
        r#"{{ cg_checkbox("agree", label="Agree") }}"#,
        r#"{{ cg_color_picker("brand", label="Color") }}"#,
        r#"{{ cg_combobox("city", label="City", options=[{"value": "tpe", "label": "Taipei"}]) }}"#,
        r#"{{ cg_date_input("dob", label="Date") }}"#,
        r#"{{ cg_date_picker("due", label="Due") }}"#,
        r#"{{ cg_file_upload("avatar", label="Avatar") }}"#,
        r#"{{ cg_radio_button("plan", "pro", label="Pro") }}"#,
        r#"{{ cg_rating("score", label="Score", value=4) }}"#,
        r#"{{ cg_rich_text_editor("body", label="Body") }}"#,
        r#"{{ cg_search_input("q", label="Search") }}"#,
        r#"{{ cg_segmented_control("view", label="View", options=[{"value": "grid", "label": "Grid"}]) }}"#,
        r#"{{ cg_select("lang", label="Lang", options=[{"value": "zh", "label": "中文"}]) }}"#,
        r#"{{ cg_slider("vol", label="Volume", value=50) }}"#,
        r#"{{ cg_text_area("bio", label="Bio") }}"#,
        r#"{{ cg_text_input("email", label="Email") }}"#,
        r#"{{ cg_toggle("dark", label="Dark") }}"#,
        r#"{{ cg_accordion(items=[{"key": "q1", "label": "Q1", "content": "A1"}]) }}"#,
        r#"{{ cg_chart("sales", series=[{"field": "rev", "label": "Revenue"}]) }}"#,
        r#"{{ cg_item_list(items=[{"key": "i1", "label": "Item 1"}]) }}"#,
        r#"{{ cg_table(columns=[{"key": "name", "label": "Name"}], rows=[{"key": "r1", "name": "Alice"}]) }}"#,
        r#"{{ cg_tabs(tabs=[{"key": "t1", "label": "Tab 1", "content": "Body"}]) }}"#,
        r#"{{ cg_tree_view(nodes=[{"key": "n1", "label": "Root"}]) }}"#,
        r#"{{ cg_alert("Saved", type="success") }}"#,
        r#"{{ cg_callout("Tip", type="info") }}"#,
        r#"{{ cg_toast("Done", type="success") }}"#,
        r#"{{ cg_breadcrumbs(items=[{"key": "home", "label": "Home", "url": "/"}]) }}"#,
        r#"{{ cg_navigation(items=[{"key": "home", "label": "Home", "url": "/"}]) }}"#,
        r#"{{ cg_pagination(1, 3, "/items") }}"#,
        r#"{{ cg_progress_bar("Upload", value=60) }}"#,
        r#"{{ cg_progress_indicator("Sync", value=75) }}"#,
        r#"{{ cg_skeleton() }}"#,
        r#"{{ cg_spinner() }}"#,
        r#"{{ cg_stepper(steps=[{"key": "s1", "label": "Step 1"}]) }}"#,
        r#"{{ cg_avatar("Alice") }}"#,
        r#"{{ cg_card(title="Card", body="Hello") }}"#,
        r#"{{ cg_carousel(slides=[{"key": "s1", "content": "Slide 1"}]) }}"#,
        r#"{{ cg_file("report.pdf", "/files/report.pdf") }}"#,
        r#"{{ cg_quote("Keep it simple.") }}"#,
        r#"{{ cg_sound("/audio/demo.mp3") }}"#,
        r#"{{ cg_video("/video/demo.mp4") }}"#,
        r#"{{ cg_drawer("filters", title="Filters") }}"#,
        r#"{{ cg_modal("confirm", title="Confirm") }}"#,
        r#"{{ cg_popover(cg_button("Open"), "Details", title="Info") }}"#,
        r#"{{ cg_tooltip(cg_button("Info"), "Helpful hint") }}"#,
        r#"{{ cg_field_set("Account", items=[cg_text_input("user")]) }}"#,
        r#"{{ cg_footer(copyright="© 2026") }}"#,
        r#"{{ cg_header(brand="CG", brand_url="/") }}"#,
        r#"{{ cg_hero("Welcome") }}"#,
        r#"{{ cg_skip_link("main") }}"#,
        r#"{{ cg_visually_hidden("Hidden") }}"#,
    ];

    assert_eq!(calls.len(), 61);
    for tpl in calls {
        let out = render(tpl);
        assert!(out.starts_with('<'), "template `{tpl}` rendered: {out}");
    }
}

#[test]
fn schema_page_and_cluster_templates_match_the_builders() {
    use cg_component::{Cluster, Page, Schema};

    let built = Cluster::new("Admin")
        .page(Page::new("Users").schema(Schema::entries().push(Badge::new("New"))))
        .page(Page::new("Settings"))
        .active_page("users")
        .render()
        .into_string();

    let templated = render(
        r#"{{ cg_cluster(label="Admin", pages=[
            {"title": "Users", "schemas": [cg_schema(items=[cg_badge("New")])]},
            {"title": "Settings"},
        ], active="users") }}"#,
    );

    assert_eq!(templated, built);
}

#[test]
fn structure_layers_compose_with_other_components() {
    use cg_component::{Alert, Card, Cluster, Page, Schema, Select, Stack, Table, TableColumn, TableRow, TextInput};

    let form = Schema::form()
        .method("POST")
        .action("/users")
        .csrf(Some("tok"))
        .push(TextInput::new("name", Some("姓名".into())))
        .push(Select::new("role", Some("角色".into())))
        .push(Button::new("儲存").button_type(ButtonType::Submit));
    let table = Table::default()
        .columns([TableColumn::new("id", "ID")])
        .rows([TableRow::new("1").cell("id", "1")]);
    let html = Cluster::new("後台")
        .page(
            Page::new("使用者")
                .schema(Schema::entries().push(Alert::new("hi")).push(Card::new()).push(&table))
                .schema(Schema::actions().push(Stack::new().push(Badge::new("x"))))
                .schema(form),
        )
        .active_page("使用者")
        .render()
        .into_string();

    for needle in [
        "cg-alert",
        "cg-card",
        "cg-table",
        "cg-stack",
        "cg-badge",
        r#"name="name""#,
        r#"name="role""#,
        "cg-button",
    ] {
        assert!(html.contains(needle), "missing {needle} in {html}");
    }
}

#[test]
fn containers_take_several_components_by_value() {
    use cg_component::{Checkbox, Schema, TextInput};

    let one_by_one = Schema::entries()
        .push(Badge::new("a"))
        .push(Button::new("b"))
        .render()
        .into_string();
    let tuple = Schema::entries()
        .push((Badge::new("a"), Button::new("b")))
        .render()
        .into_string();
    assert_eq!(tuple, one_by_one);

    let badges = Schema::entries()
        .push([Badge::new("a"), Badge::new("b")])
        .push(vec![Badge::new("c")])
        .push(None::<Badge>)
        .render()
        .into_string();
    assert_eq!(badges.matches("cg-badge__label").count(), 3);

    assert_eq!(
        TextInput::new("name", "姓名").render().into_string(),
        TextInput::new("name", Some("姓名".into())).render().into_string(),
    );
    assert!(!Checkbox::new("agree", None).render().as_str().contains("<label"));
}

#[test]
fn render_object_matches_the_runtime_attributes() {
    use cg_component::runtime::{self, Allow};

    let expected = runtime::render_object("tickets", &[Allow::StateRead, Allow::StateWrite]).render(&[]);
    assert_eq!(
        render(r#"<section{{ cg_render_object("tickets", ["state:read", "state:write"]) }}>"#),
        format!("<section{expected}>")
    );
    assert_eq!(
        render(r#"{{ cg_render_object("tickets", allow=["state:read", "state:write"]) }}"#),
        expected
    );
    assert_eq!(
        render(r#"{{ cg_render_object("clock") }}"#),
        r#" data-render-blade-object="clock""#
    );
}

#[test]
fn render_object_rejects_unknown_permissions() {
    let mut environment = Environment::new();
    cg_component::jinja::add_functions(&mut environment);

    let error = environment
        .render_str(r#"{{ cg_render_object("x", ["state:delete"]) }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("state:delete"), "{error}");

    let error = environment
        .render_str(r#"{{ cg_render_object("x", ["render"], allow=["render"]) }}"#, ())
        .unwrap_err();
    assert!(error.to_string().contains("只能給一次"), "{error}");
}

#[test]
fn buttons_and_links_take_interaction_keywords() {
    use cg_component::{Link, LinkerCall};

    assert_eq!(
        render(r##"{{ cg_button("開新工單", opens="newTicket") }}"##),
        Button::new("開新工單").opens_modal("newTicket").render().into_string()
    );
    assert_eq!(
        render(r##"{{ cg_link("取消", "#", closes="newTicket", toggles="hint") }}"##),
        Link::new("取消", "#")
            .closes_modal("newTicket")
            .state_toggle("hint")
            .render()
            .into_string()
    );
    assert_eq!(
        render(r##"{{ cg_button("明細", state_set={"tab": "detail"}) }}"##),
        Button::new("明細").state_set("tab", "detail").render().into_string()
    );
    assert_eq!(
        render(r##"{{ cg_button("刪除", linker_call={"call": "destroy", "args": "id", "confirm": "確定？"}) }}"##),
        Button::new("刪除")
            .linker_call(LinkerCall::new("destroy").args("id").confirm("確定？"))
            .render()
            .into_string()
    );
    assert_eq!(
        render(r##"{{ cg_link("重新整理", "/r", linker_call="refresh") }}"##),
        Link::new("重新整理", "/r")
            .linker_call("refresh")
            .render()
            .into_string()
    );
}

#[test]
fn interaction_keywords_reject_conflicts_and_bad_calls() {
    let mut environment = Environment::new();
    cg_component::jinja::add_functions(&mut environment);
    let error = |template: &str| environment.render_str(template, ()).unwrap_err().to_string();

    assert!(error(r##"{{ cg_button("x", opens="a", closes="a") }}"##).contains("只能擇一"));
    assert!(error(r##"{{ cg_button("x", opens="1bad") }}"##).contains("不合法的 state key"));
    assert!(error(r##"{{ cg_button("x", linker_call="bad-name") }}"##).contains("call 不合法"));
    assert!(error(r##"{{ cg_link("x", "#", linker_call={"call": "a", "when": 1}) }}"##).contains("when"));
    assert!(error(r##"{{ cg_button("x", linker_call="a", linker_bind=[{"call": "b"}]) }}"##).contains("只能擇一"));
}

#[test]
fn linker_bind_template_helper_and_field_builders_match() {
    use cg_component::{Combobox, ComboboxOption, LinkerCall, Select, TextInput};

    assert_eq!(
        render(
            r#"<input name="keyword"{{ cg_linker_bind([
                {"on": "input", "call": "preview", "debounce": 300, "args": "keyword"},
                {"on": "blur", "call": "commit", "args": "form"},
            ]) }}>"#
        ),
        r#"<input name="keyword" data-linker-bind="[{&quot;call&quot;:&quot;preview&quot;,&quot;on&quot;:&quot;input&quot;,&quot;args&quot;:&quot;keyword&quot;,&quot;debounce&quot;:300},{&quot;call&quot;:&quot;commit&quot;,&quot;on&quot;:&quot;blur&quot;,&quot;args&quot;:&quot;form&quot;}]">"#
    );

    assert_eq!(
        render(
            r#"{{ cg_text_input("keyword", label="關鍵字", linker_bind=[
                {"on": "input", "call": "preview", "debounce": 300, "args": "keyword"},
                {"on": "blur", "call": "commit", "args": "form"},
            ]) }}"#
        ),
        TextInput::new("keyword", "關鍵字")
            .linker_bind([
                LinkerCall::new("preview").on("input").debounce(300).args("keyword"),
                LinkerCall::new("commit").on("blur").args("form"),
            ])
            .render()
            .into_string()
    );

    assert_eq!(
        render(
            r#"{{ cg_select("user", label="負責人", options=[{"value": "1", "label": "Alice"}], linker_call={"call": "assign", "value": "user", "extra": {"ticket": 7}}) }}"#
        ),
        Select::new("user", "負責人")
            .options([("1", "Alice")])
            .linker_call(LinkerCall::new("assign").value("user").extra("ticket", 7))
            .render()
            .into_string()
    );

    assert_eq!(
        render(
            r#"{{ cg_button("送出", linker_bind=[
                {"on": "click", "call": "save", "args": "form"},
                {"on": "dblclick", "call": "forceSave", "confirm": "確定強制儲存？"},
            ]) }}"#
        ),
        Button::new("送出")
            .linker_bind([
                LinkerCall::new("save").on("click").args("form"),
                LinkerCall::new("forceSave").on("dblclick").confirm("確定強制儲存？"),
            ])
            .render()
            .into_string()
    );

    // Combobox forwards data-linker-bind to its hidden value input.
    let combo = Combobox::new("owner", "負責人")
        .options([ComboboxOption::new("1", "Alice")])
        .linker_bind([LinkerCall::new("assign").value("owner")])
        .render()
        .into_string();
    assert!(combo.contains(r#"type="hidden" name="owner" value="" data-combobox-value data-linker-bind="[{&quot;call&quot;:&quot;assign&quot;,&quot;value&quot;:&quot;owner&quot;}]""#));
}

#[test]
fn linker_bind_rejects_invalid_specs() {
    let mut environment = Environment::new();
    cg_component::jinja::add_functions(&mut environment);
    let error = |template: &str| environment.render_str(template, ()).unwrap_err().to_string();

    assert!(error(r#"{{ cg_linker_bind([]) }}"#).contains("至少需要一組"));
    assert!(error(r#"{{ cg_linker_bind("preview") }}"#).contains("需要陣列"));
    assert!(error(r#"{{ cg_linker_bind([{"on": "input"}]) }}"#).contains("需要 call"));
    assert!(error(r#"{{ cg_linker_bind([{"call": "bad-name"}]) }}"#).contains("call 不合法"));
    assert!(error(r#"{{ cg_linker_bind([{"call": "ok", "when": 1}]) }}"#).contains("when"));
    assert!(error(r#"{{ cg_linker_bind([{"call": "ok", "confirm": {"msg": "x"}}]) }}"#).contains("msg"));
    assert!(error(r#"{{ cg_text_input("q", linker_call="a", linker_bind=[{"call": "b"}]) }}"#).contains("只能擇一"));
}

#[test]
fn render_object_lists_the_permissions_it_accepts() {
    let mut environment = Environment::new();
    cg_component::jinja::add_functions(&mut environment);
    let error = environment
        .render_str(r#"{{ cg_render_object("x", allow=["Render"]) }}"#, ())
        .unwrap_err();
    assert!(
        error
            .to_string()
            .contains("不認得的權限：Render；可用：render, state:read, state:write"),
        "{error}"
    );
}
