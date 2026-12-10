use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape};
use crate::icon::{Icon, IconInput};
use crate::options::{ButtonType, Color, IconPosition, Size, Variant};

/// A `<button>` action, rendering like `Button/ButtonView.blade.php` (which builds on `Action`).
///
/// ```
/// use cg_component::{Button, ButtonType, Component};
///
/// let html = Button::new("Save").icon("check").button_type(ButtonType::Submit).render();
/// assert!(html.as_str().starts_with("<button class=\"cg-action cg-button"));
/// ```
#[derive(Clone, Debug)]
pub struct Button {
    label: Content,
    color: Color,
    size: Size,
    variant: Variant,
    icon: Option<Icon>,
    icon_position: IconPosition,
    disabled: bool,
    icon_only: bool,
    accessible_label: Option<String>,
    button_type: ButtonType,
    name: Option<String>,
    value: Option<ButtonValue>,
    attributes: Attributes,
}

impl Button {
    #[must_use]
    pub fn new(label: impl Into<Content>) -> Self {
        Self {
            label: label.into(),
            color: Color::Primary,
            size: Size::Md,
            variant: Variant::Solid,
            icon: None,
            icon_position: IconPosition::Before,
            disabled: false,
            icon_only: false,
            accessible_label: None,
            button_type: ButtonType::Button,
            name: None,
            value: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub const fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    #[must_use]
    pub const fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    #[must_use]
    pub const fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// A registered icon name (rendered small, as in PHP) or a configured [`Icon`].
    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    #[must_use]
    pub const fn icon_position(mut self, position: IconPosition) -> Self {
        self.icon_position = position;
        self
    }

    /// Shows only the icon and hides the label visually. The accessible label defaults to the
    /// text label; an `Html` label needs an explicit one.
    #[must_use]
    pub fn icon_only(mut self, accessible_label: Option<&str>) -> Self {
        self.icon_only = true;
        self.accessible_label = accessible_label.map(str::to_owned);
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn button_type(mut self, button_type: ButtonType) -> Self {
        self.button_type = button_type;
        self
    }

    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    #[must_use]
    pub fn value(mut self, value: impl Into<ButtonValue>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Sets a client state key when clicked (`data-state-set="key=<json>"`), as PHP's `stateSet`.
    ///
    /// # Panics
    ///
    /// Panics when the key isn't a valid state key.
    #[must_use]
    pub fn state_set(self, key: &str, value: impl Into<serde_json::Value>) -> Self {
        assert_state_key(key);
        let encoded = format!("{key}={}", value.into());
        self.attribute("data-state-set", encoded)
    }

    /// Toggles a boolean client state key when clicked.
    ///
    /// # Panics
    ///
    /// Panics when the key isn't a valid state key.
    #[must_use]
    pub fn state_toggle(self, key: &str) -> Self {
        assert_state_key(key);
        self.attribute("data-state-toggle", key)
    }

    #[must_use]
    pub fn opens_modal(self, key: &str) -> Self {
        self.state_set(key, true)
    }

    #[must_use]
    pub fn closes_modal(self, key: &str) -> Self {
        self.state_set(key, false)
    }

    /// Calls a method on the nearest Linker host when clicked, as PHP's `linkerCall`.
    ///
    /// # Panics
    ///
    /// Panics when the call breaks PHP's `@linkerBind` rules.
    #[must_use]
    pub fn linker_call(self, call: impl Into<LinkerCall>) -> Self {
        let value = call
            .into()
            .attribute_value()
            .unwrap_or_else(|message| panic!("{message}"));
        self.attribute("data-linker-bind", value)
    }

    /// Binds one or more Linker calls on this button (`data-linker-bind`, PHP `@linkerBind`).
    ///
    /// # Panics
    ///
    /// Panics when the list is empty or any binding breaks PHP's `@linkerBind` rules.
    #[must_use]
    pub fn linker_bind(self, bindings: impl IntoIterator<Item = impl Into<LinkerCall>>) -> Self {
        let calls: Vec<LinkerCall> = bindings.into_iter().map(Into::into).collect();
        let value = LinkerCall::encode_bindings(&calls).unwrap_or_else(|message| panic!("{message}"));
        self.attribute("data-linker-bind", value)
    }

    /// Merges a set of extra attributes, as PHP's `attributes([...])`.
    #[must_use]
    pub fn attributes(mut self, attributes: Attributes) -> Self {
        self.attributes.merge(attributes);
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }

    #[must_use]
    pub fn class(mut self, classes: &str) -> Self {
        self.attributes.add_classes(classes.split_whitespace());
        self
    }

    /// Checks the rules PHP enforces when rendering: an icon-only button needs an icon and a
    /// plain-text accessible label.
    ///
    /// # Errors
    ///
    /// Returns the PHP version's message for the broken rule.
    pub fn validate(&self) -> Result<(), String> {
        if self.icon_only && self.icon.is_none() {
            return Err("iconOnly Action 必須設定 icon。".to_owned());
        }

        if self.icon_only && self.resolved_accessible_label().is_none() {
            return Err("iconOnly Action 需要純文字 accessible label。".to_owned());
        }

        Ok(())
    }

    fn resolved_accessible_label(&self) -> Option<&str> {
        self.accessible_label
            .as_deref()
            .or_else(|| self.label.as_text())
            .filter(|label| !label.trim().is_empty())
    }
}

impl Component for Button {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Button {
    const NAME: &'static str = "Button";
    const ROOT: &'static str = "cg-button";
    const SLOTS: &'static [crate::Slot] = &[("label", "cg-action__label"), ("icon", "cg-icon")];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Button {
    /// Appends classes (usually Tailwind utilities) to one inner layer; `Self::SLOTS` lists them.
    ///
    /// # Panics
    ///
    /// Panics when `slot` isn't one of this component's slots.
    #[must_use]
    pub fn slot_class(self, slot: &str, classes: &str) -> Self {
        crate::Slotted::slot_class(self, slot, classes)
    }

    /// # Panics
    ///
    /// Panics when [`validate`](Button::validate) fails, as the PHP view throws.
    fn write_layers(&self, html: &mut String) {
        if let Err(message) = self.validate() {
            panic!("{message}");
        }

        let variant = format!("cg-action--{}", self.variant);
        let color = format!("cg-action--{}", self.color);
        let size = format!("cg-action--{}", self.size);
        let icon_only = if self.icon_only { "cg-action--icon-only" } else { "" };

        html.push_str("<button");
        html.push_str(
            &self
                .attributes
                .render(&["cg-action", "cg-button", &variant, &color, &size, icon_only]),
        );
        let _ = write!(html, " data-component=\"button\" type=\"{}\"", self.button_type);

        if let Some(name) = &self.name {
            let _ = write!(html, " name=\"{}\"", escape(name));
        }
        if let Some(value) = &self.value {
            let _ = write!(html, " value=\"{}\"", escape(&value.0));
        }
        if self.disabled {
            html.push_str(" disabled aria-disabled=\"true\"");
        }
        if self.icon_only {
            let label = self.resolved_accessible_label().unwrap_or_default();
            let _ = write!(html, " aria-label=\"{}\"", escape(label));
        }
        html.push('>');

        if let Some(icon) = self
            .icon
            .as_ref()
            .filter(|_| self.icon_position == IconPosition::Before)
        {
            icon.write_html(html);
        }

        let label_class = if self.icon_only {
            "cg-action__label cg-visually-hidden"
        } else {
            "cg-action__label"
        };
        let _ = write!(html, "<span class=\"{label_class}\">{}</span>", self.label.to_markup());

        if let Some(icon) = self.icon.as_ref().filter(|_| self.icon_position == IconPosition::After) {
            icon.write_html(html);
        }

        html.push_str("</button>");
    }
}

/// A button's submitted `value`. Booleans become `1` / `0`, as in the PHP template.
#[derive(Clone, Debug)]
pub struct ButtonValue(String);

impl From<&str> for ButtonValue {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for ButtonValue {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<bool> for ButtonValue {
    fn from(value: bool) -> Self {
        Self(if value { "1" } else { "0" }.to_owned())
    }
}

impl From<i64> for ButtonValue {
    fn from(value: i64) -> Self {
        Self(value.to_string())
    }
}

impl From<f64> for ButtonValue {
    fn from(value: f64) -> Self {
        Self(value.to_string())
    }
}

/// One `data-linker-bind` entry, built like PHP's `linkerCall` / `@linkerBind`.
///
/// ```
/// use cg_component::{Button, Component, LinkerCall, TextInput};
///
/// let html = Button::new("Delete")
///     .linker_call(LinkerCall::new("destroy").args("id").confirm("確定要刪除？"))
///     .render();
/// assert!(html.as_str().contains("data-linker-bind="));
///
/// let input = TextInput::new("keyword", "關鍵字")
///     .linker_bind([
///         LinkerCall::new("preview").on("input").debounce(300).args("keyword"),
///         LinkerCall::new("commit").on("blur").args("form"),
///     ])
///     .render();
/// assert!(input.as_str().contains("data-linker-bind="));
/// ```
#[derive(Clone, Debug)]
pub struct LinkerCall {
    method: String,
    args: Option<serde_json::Value>,
    value: Option<String>,
    extra: serde_json::Map<String, serde_json::Value>,
    confirm: Option<serde_json::Value>,
    on: Option<String>,
    debounce: Option<u64>,
    prevent: Option<bool>,
}

impl LinkerCall {
    #[must_use]
    pub fn new(method: impl Into<String>) -> Self {
        Self {
            method: method.into(),
            args: None,
            value: None,
            extra: serde_json::Map::new(),
            confirm: None,
            on: None,
            debounce: None,
            prevent: None,
        }
    }

    /// `"form"`, `"a,b"`, or a list / object of values.
    #[must_use]
    pub fn args(mut self, args: impl Into<serde_json::Value>) -> Self {
        self.args = Some(args.into());
        self
    }

    /// Merges the element's own value into the call arguments under `key` (`data-linker-value`).
    #[must_use]
    pub fn value(mut self, key: impl Into<String>) -> Self {
        self.value = Some(key.into());
        self
    }

    #[must_use]
    pub fn extra(mut self, key: impl Into<String>, value: impl Into<serde_json::Value>) -> Self {
        self.extra.insert(key.into(), value.into());
        self
    }

    /// A message, or an object with `message`, `title`, `label`, `target`, `danger`.
    #[must_use]
    pub fn confirm(mut self, confirm: impl Into<serde_json::Value>) -> Self {
        self.confirm = Some(confirm.into());
        self
    }

    #[must_use]
    pub fn on(mut self, event: impl Into<String>) -> Self {
        self.on = Some(event.into());
        self
    }

    #[must_use]
    pub fn debounce(mut self, milliseconds: u64) -> Self {
        self.debounce = Some(milliseconds);
        self
    }

    #[must_use]
    pub fn prevent(mut self, prevent: bool) -> Self {
        self.prevent = Some(prevent);
        self
    }

    /// Parses one binding from a method name or object, validating allowed keys and value types.
    pub(crate) fn from_json(value: &serde_json::Value, index: usize) -> Result<Self, String> {
        const KEYS: &[&str] = &["on", "call", "args", "value", "extra", "debounce", "prevent", "confirm"];
        if let Some(method) = value.as_str() {
            return Ok(Self::new(method));
        }
        let object = value
            .as_object()
            .ok_or_else(|| format!("@linkerBind 第 {index} 組要是方法名稱或物件"))?;
        if let Some(bad) = object.keys().find(|key| !KEYS.contains(&key.as_str())) {
            return Err(format!(
                "@linkerBind 第 {index} 組不認得 {bad}（可用：{}）",
                KEYS.join(", ")
            ));
        }
        let method = object
            .get("call")
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| format!("@linkerBind 第 {index} 組需要 call"))?;
        let mut call = Self::new(method);
        if let Some(args) = object.get("args") {
            call = call.args(args.clone());
        }
        if let Some(val) = object.get("value") {
            let key = val
                .as_str()
                .ok_or_else(|| format!("@linkerBind 第 {index} 組的 value 要是字串"))?;
            call = call.value(key);
        }
        if let Some(extra) = object.get("extra") {
            let extra = extra
                .as_object()
                .ok_or_else(|| format!("@linkerBind 第 {index} 組的 extra 要是物件"))?;
            for (key, val) in extra {
                call = call.extra(key.clone(), val.clone());
            }
        }
        if let Some(confirm) = object.get("confirm") {
            call = call.confirm(confirm.clone());
        }
        if let Some(on) = object.get("on") {
            let event = on
                .as_str()
                .ok_or_else(|| format!("@linkerBind 第 {index} 組的 on 要是字串"))?;
            call = call.on(event);
        }
        if let Some(debounce) = object.get("debounce") {
            let ms = debounce
                .as_u64()
                .ok_or_else(|| format!("@linkerBind 第 {index} 組的 debounce 要是非負整數"))?;
            call = call.debounce(ms);
        }
        if let Some(prevent) = object.get("prevent") {
            let flag = prevent
                .as_bool()
                .ok_or_else(|| format!("@linkerBind 第 {index} 組的 prevent 要是布林"))?;
            call = call.prevent(flag);
        }
        Ok(call)
    }

    /// The `data-linker-bind` value for an action (`Button` / `Link`), defaulting to `on: "click"`
    /// and `prevent: true`, in the key order PHP's `LinkerAttributes::bindingValue` writes.
    pub(crate) fn attribute_value(&self) -> Result<String, String> {
        let entry = self.encode_entry(0, true)?;
        Ok(format!("[{entry}]"))
    }

    /// Encodes one or more bindings for `data-linker-bind` without forcing action defaults, so
    /// `linker.js` picks `change` / `prevent: false` on form fields and `click` / `prevent: true`
    /// on buttons unless explicitly set.
    pub(crate) fn encode_bindings(calls: &[Self]) -> Result<String, String> {
        if calls.is_empty() {
            return Err("@linkerBind 至少需要一組綁定。".to_owned());
        }
        let mut out = String::from("[");
        for (index, call) in calls.iter().enumerate() {
            if index > 0 {
                out.push(',');
            }
            out.push_str(&call.encode_entry(index, false)?);
        }
        out.push(']');
        Ok(out)
    }

    fn encode_entry(&self, index: usize, default_action: bool) -> Result<String, String> {
        use serde_json::Value;

        let word = |text: &str, extra: &[char]| {
            let mut characters = text.chars();
            characters.next().is_some_and(|c| c.is_ascii_alphabetic())
                && characters.all(|c| c.is_ascii_alphanumeric() || extra.contains(&c))
        };
        if !word(&self.method, &[]) {
            return Err(format!("@linkerBind 第 {index} 組的 call 不合法：{}", self.method));
        }
        let on = self.on.as_deref().or(if default_action { Some("click") } else { None });
        if let Some(event) = on
            && !word(event, &[':', '.', '_', '-'])
        {
            return Err(format!("@linkerBind 第 {index} 組的 on 不合法：{event}"));
        }
        if let Some(args) = &self.args
            && !matches!(args, Value::String(_) | Value::Array(_) | Value::Object(_))
        {
            return Err(format!("@linkerBind 第 {index} 組的 args 要是字串或陣列"));
        }
        if let Some(value) = &self.value
            && value.trim().is_empty()
        {
            return Err(format!("@linkerBind 第 {index} 組的 value 不可為空"));
        }

        let json = |value: &Value| value.to_string();
        let mut out = format!("{{\"call\":{}", json(&self.method.clone().into()));
        if let Some(event) = on {
            let _ = write!(out, ",\"on\":{}", json(&event.into()));
        }
        if let Some(args) = &self.args {
            let _ = write!(out, ",\"args\":{}", json(args));
        }
        if let Some(value) = &self.value {
            let _ = write!(out, ",\"value\":{}", json(&value.clone().into()));
        }
        if !self.extra.is_empty() {
            let _ = write!(out, ",\"extra\":{}", json(&Value::Object(self.extra.clone())));
        }
        if let Some(debounce) = self.debounce {
            let _ = write!(out, ",\"debounce\":{debounce}");
        }
        let prevent = self.prevent.or(if default_action { Some(true) } else { None });
        if let Some(prevent) = prevent {
            let _ = write!(out, ",\"prevent\":{prevent}");
        }
        if let Some(confirm) = &self.confirm {
            let _ = write!(out, ",\"confirm\":{}", json(&confirm_value(confirm, index)?));
        }
        out.push('}');
        Ok(out)
    }
}

impl From<&str> for LinkerCall {
    fn from(method: &str) -> Self {
        Self::new(method)
    }
}

impl From<String> for LinkerCall {
    fn from(method: String) -> Self {
        Self::new(method)
    }
}

fn confirm_value(confirm: &serde_json::Value, index: usize) -> Result<serde_json::Value, String> {
    const KEYS: &[&str] = &["message", "title", "label", "target", "danger"];
    let confirm = match confirm {
        serde_json::Value::String(message) => serde_json::json!({ "message": message }),
        serde_json::Value::Object(object) => {
            if let Some(bad) = object.keys().find(|key| !KEYS.contains(&key.as_str())) {
                return Err(format!(
                    "@linkerBind 第 {index} 組的 confirm 有認不得的 key：{bad}（可用：{}）",
                    KEYS.join(", ")
                ));
            }
            confirm.clone()
        }
        _ => return Err(format!("@linkerBind 第 {index} 組的 confirm 要是字串或陣列")),
    };
    if confirm
        .get("message")
        .and_then(serde_json::Value::as_str)
        .unwrap_or_default()
        .is_empty()
    {
        return Err(format!("@linkerBind 第 {index} 組的 confirm 需要 message"));
    }
    Ok(confirm)
}

pub(crate) fn assert_state_key(key: &str) {
    if let Err(message) = validate_state_key(key) {
        panic!("{message}");
    }
}

/// Accepts PHP's state keys: `^@?[A-Za-z][A-Za-z0-9_.-]*$`.
pub(crate) fn validate_state_key(key: &str) -> Result<(), String> {
    let body = key.strip_prefix('@').unwrap_or(key);
    let mut characters = body.chars();

    let valid = characters.next().is_some_and(|first| first.is_ascii_alphabetic())
        && characters.all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));

    if valid {
        Ok(())
    } else {
        Err(format!("不合法的 state key [{key}]。"))
    }
}
