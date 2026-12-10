use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_link_url};
use crate::icon::{Icon, IconInput};

#[derive(Clone, Debug)]
pub struct TreeNode {
    key: String,
    label: Content,
    description: Option<String>,
    icon: Option<Icon>,
    url: Option<String>,
    disabled: bool,
    selected: bool,
    expanded: bool,
    children: Vec<Self>,
    attributes: Attributes,
}

impl TreeNode {
    /// # Panics
    ///
    /// Panics if `key` is invalid.
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<Content>) -> Self {
        let key = key.into();
        let valid = key.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && key
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        assert!(valid, "TreeNode key 不合法 [{key}]。");
        Self {
            key,
            label: label.into(),
            description: None,
            icon: None,
            url: None,
            disabled: false,
            selected: false,
            expanded: false,
            children: Vec::new(),
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn icon(mut self, icon: impl Into<IconInput>) -> Self {
        self.icon = Some(icon.into().into_icon());
        self
    }

    #[must_use]
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    #[must_use]
    pub const fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }

    #[must_use]
    pub fn push(mut self, child: Self) -> Self {
        self.children.push(child);
        self
    }

    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = Self>) -> Self {
        self.children = children.into_iter().collect();
        self
    }

    #[must_use]
    pub fn attribute(mut self, name: &str, value: impl Into<AttributeValue>) -> Self {
        self.attributes.set(name, value);
        self
    }
}

#[derive(Clone, Debug)]
pub struct TreeView {
    nodes: Vec<TreeNode>,
    label: String,
    selection_mode: &'static str,
    selected_keys: Option<Vec<String>>,
    expanded_keys: Option<Vec<String>>,
    selection_state_key: String,
    expanded_state_key: String,
    scope: Option<String>,
    attributes: Attributes,
}

impl Default for TreeView {
    fn default() -> Self {
        Self::new()
    }
}

impl TreeView {
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            label: "樹狀導覽".to_owned(),
            selection_mode: "single",
            selected_keys: None,
            expanded_keys: None,
            selection_state_key: "selected".to_owned(),
            expanded_state_key: "expanded".to_owned(),
            scope: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn nodes(mut self, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        self.nodes = nodes.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push(mut self, node: TreeNode) -> Self {
        self.nodes.push(node);
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "TreeView accessible label 不可為空。");
        self.label = label;
        self
    }

    /// # Panics
    ///
    /// Panics if `mode` is not `none`, `single`, or `multiple`.
    #[must_use]
    pub fn selection(mut self, mode: &str) -> Self {
        self.selection_mode = match mode {
            "none" => "none",
            "single" => "single",
            "multiple" => "multiple",
            _ => panic!("TreeView selection 只接受 none、single 或 multiple。"),
        };
        self
    }

    #[must_use]
    pub fn selected(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.selected_keys = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    #[must_use]
    pub fn expanded(mut self, keys: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.expanded_keys = Some(keys.into_iter().map(Into::into).collect());
        self
    }

    /// # Panics
    ///
    /// Panics if `selection == expanded`.
    #[must_use]
    pub fn state_keys(mut self, selection: impl Into<String>, expanded: impl Into<String>) -> Self {
        let selection = selection.into();
        let expanded = expanded.into();
        assert!(
            selection != expanded,
            "TreeView selection 與 expanded state key 不可相同。"
        );
        self.selection_state_key = selection;
        self.expanded_state_key = expanded;
        self
    }

    #[must_use]
    pub fn scope(mut self, scope: impl Into<String>) -> Self {
        self.scope = Some(scope.into());
        self
    }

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
}

fn collect_meta(
    nodes: &[TreeNode],
    known: &mut HashMap<String, (bool, bool)>,
    default_selected: &mut Vec<String>,
    default_expanded: &mut Vec<String>,
) {
    for node in nodes {
        if let Some(url) = &node.url {
            assert!(safe_link_url(url), "TreeNode [{}] URL 不安全。", node.key);
        }
        assert!(
            known
                .insert(node.key.clone(), (node.disabled, !node.children.is_empty()))
                .is_none(),
            "TreeView 全樹有重複 node key [{}]。",
            node.key
        );
        if node.selected {
            default_selected.push(node.key.clone());
        }
        if node.expanded {
            default_expanded.push(node.key.clone());
        }
        collect_meta(&node.children, known, default_selected, default_expanded);
    }
}

fn expand_selected_paths(nodes: &[TreeNode], selected: &HashSet<String>, expanded: &mut HashSet<String>) -> bool {
    let mut contains = false;
    for node in nodes {
        let child_has = expand_selected_paths(&node.children, selected, expanded);
        if child_has && !node.children.is_empty() {
            expanded.insert(node.key.clone());
        }
        if selected.contains(&node.key) || child_has {
            contains = true;
        }
    }
    contains
}

fn first_enabled_key<'a>(nodes: &'a [TreeNode], expanded: &HashSet<String>) -> Option<&'a str> {
    for node in nodes {
        if !node.disabled {
            return Some(&node.key);
        }
        if expanded.contains(&node.key)
            && let Some(found) = first_enabled_key(&node.children, expanded)
        {
            return Some(found);
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn write_branch(
    html: &mut String,
    nodes: &[TreeNode],
    dom_id: &str,
    level: usize,
    focus_key: Option<&str>,
    selection_mode: &str,
    selected: &HashSet<String>,
    expanded: &HashSet<String>,
) {
    let size = nodes.len();
    for (idx, node) in nodes.iter().enumerate() {
        let has_children = !node.children.is_empty();
        let is_selected = selected.contains(&node.key);
        let is_expanded = expanded.contains(&node.key);
        let sel_cls = if is_selected { "is-selected" } else { "" };
        let dis_cls = if node.disabled { "is-disabled" } else { "" };

        let _ = write!(
            html,
            "<li{} id=\"{}-item-{}\" role=\"treeitem\" data-tree-item=\"{}\" aria-level=\"{level}\" aria-posinset=\"{}\" aria-setsize=\"{size}\" tabindex=\"{}\"",
            node.attributes.render_except(
                &["cg-tree__item", sel_cls, dis_cls],
                &[
                    "id",
                    "role",
                    "tabindex",
                    "data-tree-item",
                    "aria-level",
                    "aria-posinset",
                    "aria-setsize",
                    "aria-expanded",
                    "aria-selected",
                    "aria-disabled",
                ]
            ),
            escape(dom_id),
            escape(&node.key),
            escape(&node.key),
            idx + 1,
            if focus_key == Some(node.key.as_str()) {
                "0"
            } else {
                "-1"
            }
        );
        if has_children {
            let _ = write!(
                html,
                " aria-expanded=\"{}\"",
                if is_expanded { "true" } else { "false" }
            );
        }
        if selection_mode != "none" {
            let _ = write!(
                html,
                " aria-selected=\"{}\"",
                if is_selected { "true" } else { "false" }
            );
        }
        if node.disabled {
            html.push_str(" aria-disabled=\"true\"");
        }
        html.push_str("><div class=\"cg-tree__row\" data-tree-row>");

        if has_children {
            let _ = write!(
                html,
                "<button type=\"button\" class=\"cg-tree__toggle\" data-tree-toggle tabindex=\"-1\" aria-label=\"切換 {}\"{}><span aria-hidden=\"true\">›</span></button>",
                escape(node.label.as_text().unwrap_or(&node.key)),
                if node.disabled { " disabled" } else { "" }
            );
        } else {
            html.push_str("<span class=\"cg-tree__spacer\" aria-hidden=\"true\"></span>");
        }

        if let Some(icon) = &node.icon {
            icon.write_html(html);
        }
        if let Some(url) = node.url.as_deref().filter(|_| !node.disabled) {
            let _ = write!(
                html,
                "<a class=\"cg-tree__label\" href=\"{}\" tabindex=\"-1\" data-tree-link>{}</a>",
                escape(url),
                node.label.to_markup()
            );
        } else {
            let _ = write!(html, "<span class=\"cg-tree__label\">{}</span>", node.label.to_markup());
        }
        if let Some(desc) = &node.description {
            let _ = write!(html, "<span class=\"cg-tree__description\">{}</span>", escape(desc));
        }
        html.push_str("</div>");

        if has_children {
            let _ = write!(
                html,
                "<ul class=\"cg-tree__group\" role=\"group\" data-tree-group{}>",
                if is_expanded { "" } else { " hidden" }
            );
            write_branch(
                html,
                &node.children,
                dom_id,
                level + 1,
                focus_key,
                selection_mode,
                selected,
                expanded,
            );
            html.push_str("</ul>");
        }
        html.push_str("</li>");
    }
}

impl Component for TreeView {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for TreeView {
    const NAME: &'static str = "TreeView";
    const ROOT: &'static str = "cg-tree-shell";
    const SLOTS: &'static [crate::Slot] = &[
        ("tree", "cg-tree"),
        ("group", "cg-tree__group"),
        ("item", "cg-tree__item"),
        ("row", "cg-tree__row"),
        ("toggle", "cg-tree__toggle"),
        ("spacer", "cg-tree__spacer"),
        ("label", "cg-tree__label"),
        ("description", "cg-tree__description"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl TreeView {
    /// Appends classes (usually Tailwind utilities) to one inner layer; `Self::SLOTS` lists them.
    ///
    /// # Panics
    ///
    /// Panics when `slot` isn't one of this component's slots.
    #[must_use]
    pub fn slot_class(self, slot: &str, classes: &str) -> Self {
        crate::Slotted::slot_class(self, slot, classes)
    }

    fn write_layers(&self, html: &mut String) {
        let mut known = HashMap::new();
        let mut default_selected = Vec::new();
        let mut default_expanded = Vec::new();
        collect_meta(&self.nodes, &mut known, &mut default_selected, &mut default_expanded);

        let selected_list: Vec<String> = if self.selection_mode == "none" {
            Vec::new()
        } else {
            self.selected_keys.clone().unwrap_or(default_selected)
        };
        let expanded_raw: Vec<String> = self.expanded_keys.clone().unwrap_or(default_expanded);

        for key in selected_list.iter().chain(expanded_raw.iter()) {
            assert!(known.contains_key(key), "TreeView 狀態指向不存在的 node [{key}]。");
        }
        for key in &selected_list {
            assert!(!known[key].0, "TreeView 不可選取 disabled node [{key}]。");
        }
        if self.selection_mode == "single" {
            assert!(
                selected_list.len() <= 1,
                "TreeView single selection 只能有一個 selected node。"
            );
        }

        let selected_set: HashSet<String> = selected_list.iter().cloned().collect();
        let mut expanded_set: HashSet<String> = expanded_raw.into_iter().filter(|k| known[k].1).collect();
        expand_selected_paths(&self.nodes, &selected_set, &mut expanded_set);

        let mut expanded_sorted: Vec<&String> = expanded_set.iter().collect();
        expanded_sorted.sort();
        let selected_json = if self.selection_mode == "single" {
            serde_json::to_string(&selected_list.first()).unwrap_or_else(|_| "null".to_owned())
        } else {
            serde_json::to_string(&selected_list).unwrap_or_else(|_| "[]".to_owned())
        };
        let expanded_json = serde_json::to_string(&expanded_sorted).unwrap_or_else(|_| "[]".to_owned());

        let focus_key = selected_list
            .first()
            .map(String::as_str)
            .or_else(|| first_enabled_key(&self.nodes, &expanded_set));

        let scope = self
            .scope
            .clone()
            .unwrap_or_else(|| format!("tree-{}", &crate::runtime::render::fingerprint(&self.label)[..12]));
        let dom_id = format!("cg-tree-{scope}");

        let mut attrs = self.attributes.clone();
        attrs.set("data-render-blade-object", scope.as_str());
        attrs.set("data-render-allow", "state:read state:write");

        let _ = write!(
            html,
            "<div{} id=\"{}\" data-component=\"tree-view\" data-tree data-tree-selection=\"{}\" data-tree-selected=\"{}\" data-tree-expanded=\"{}\" data-tree-selection-key=\"{}\" data-tree-expanded-key=\"{}\"><ul class=\"cg-tree\" role=\"tree\" aria-label=\"{}\"{}>",
            attrs.render_except(
                &["cg-tree-shell"],
                &[
                    "id",
                    "data-component",
                    "data-tree",
                    "data-tree-selection",
                    "data-tree-selected",
                    "data-tree-expanded",
                    "data-tree-selection-key",
                    "data-tree-expanded-key",
                ]
            ),
            escape(&dom_id),
            self.selection_mode,
            escape(&selected_json),
            escape(&expanded_json),
            escape(&self.selection_state_key),
            escape(&self.expanded_state_key),
            escape(&self.label),
            if self.selection_mode == "multiple" {
                " aria-multiselectable=\"true\""
            } else {
                ""
            }
        );

        write_branch(
            html,
            &self.nodes,
            &dom_id,
            1,
            focus_key,
            self.selection_mode,
            &selected_set,
            &expanded_set,
        );
        html.push_str("</ul></div>");
    }
}
