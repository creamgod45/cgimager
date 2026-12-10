//! Extra classes on a component's inner layers.
//!
//! `.class()` only reaches a component's root element. Each component also names its inner
//! layers ("slots"), such as a card's `header` or a modal's `panel`, and `.slot_class(slot,
//! classes)` appends classes (usually Tailwind utilities) to every element of that layer. The
//! classes are added after the component renders, by finding the layer's own class (for example
//! `cg-card__header`), so the markup stays exactly the PHP markup when no slot class is set.

use std::fmt::Write;

use crate::attributes::Attributes;
use crate::html::escape;

/// One inner layer: its slot name and the class that marks its elements.
pub type Slot = (&'static str, &'static str);

/// A component whose inner layers take extra classes.
pub trait Slotted: Sized {
    /// The component's name in error messages, for example `Card`.
    const NAME: &'static str;
    /// The root element's class. Elements inside a nested component with the same class (a card
    /// inside a card) are left alone. Empty when the component never nests.
    const ROOT: &'static str;
    /// The layers that take classes.
    const SLOTS: &'static [Slot];

    fn slot_attributes(&self) -> &Attributes;
    fn slot_attributes_mut(&mut self) -> &mut Attributes;

    /// Appends classes to one inner layer, or says which slots exist.
    ///
    /// # Errors
    ///
    /// Returns a message listing the available slots when `slot` isn't one of them.
    fn try_slot_class(mut self, slot: &str, classes: &str) -> Result<Self, String> {
        check::<Self>(slot)?;
        self.slot_attributes_mut().add_slot_classes(slot, classes);
        Ok(self)
    }

    /// Appends classes to one inner layer, for example `card.slot_class("header", "px-6")`.
    ///
    /// # Panics
    ///
    /// Panics when `slot` isn't one of the component's slots; the message lists them.
    #[must_use]
    fn slot_class(self, slot: &str, classes: &str) -> Self {
        self.try_slot_class(slot, classes)
            .unwrap_or_else(|message| panic!("{message}"))
    }
}

/// Checks a slot name against `T::SLOTS`.
///
/// # Errors
///
/// Returns a message listing the available slots.
pub fn check<T: Slotted>(slot: &str) -> Result<(), String> {
    if T::SLOTS.iter().any(|(name, _)| *name == slot) {
        return Ok(());
    }
    let available: Vec<&str> = T::SLOTS.iter().map(|(name, _)| *name).collect();
    Err(if available.is_empty() {
        format!("{} 沒有可加 class 的內層 [{slot}]；用 class 調整根元素。", T::NAME)
    } else {
        format!("{} 沒有內層 [{slot}]；可用：{}。", T::NAME, available.join(", "))
    })
}

/// The first slot `component` was given that it doesn't have, as an error message.
#[must_use]
pub fn unknown<T: Slotted>(component: &T) -> Option<String> {
    component
        .slot_attributes()
        .slot_classes()
        .iter()
        .find_map(|(slot, _)| check::<T>(slot).err())
}

/// Adds `component`'s slot classes to what it wrote into `html` from `start` on.
pub fn apply<T: Slotted>(component: &T, html: &mut String, start: usize) {
    let chosen = component.slot_attributes().slot_classes();
    if chosen.is_empty() || start >= html.len() {
        return;
    }
    let targets: Vec<(&str, &str)> = chosen
        .iter()
        .filter_map(|(slot, classes)| {
            T::SLOTS
                .iter()
                .find(|(name, _)| name == slot)
                .map(|(_, class)| (*class, classes.as_str()))
        })
        .collect();
    if targets.is_empty() {
        return;
    }
    let rewritten = rewrite(&html[start..], T::ROOT, &targets);
    html.truncate(start);
    html.push_str(&rewritten);
}

const VOID: [&str; 14] = [
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr",
];
const RAW_TEXT: [&str; 4] = ["script", "style", "textarea", "title"];

/// Appends `extra` classes to every opening tag whose class list holds a target class, skipping
/// the subtree of any element after the first that carries `root`.
fn rewrite(markup: &str, root: &str, targets: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(markup.len() + 64);
    let mut rest = markup;
    let mut first = true;
    let mut skipping: Option<(String, usize)> = None;

    while let Some(open) = rest.find('<') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];

        if rest.starts_with("<!--") {
            let end = rest.find("-->").map_or(rest.len(), |end| end + 3);
            out.push_str(&rest[..end]);
            rest = &rest[end..];
            continue;
        }

        let Some(end) = tag_end(rest) else {
            break;
        };
        let tag = &rest[..end];
        rest = &rest[end..];

        if let Some(name) = tag.strip_prefix("</") {
            let name = tag_name(name);
            if let Some((skip, depth)) = skipping.as_mut()
                && *skip == name
            {
                *depth -= 1;
                if *depth == 0 {
                    skipping = None;
                }
            }
            out.push_str(tag);
            continue;
        }

        let name = tag_name(&tag[1..]);
        let has_children = !VOID.contains(&name.as_str()) && !tag.ends_with("/>");

        match skipping.as_mut() {
            Some((skip, depth)) => {
                if has_children && *skip == name {
                    *depth += 1;
                }
                out.push_str(tag);
            }
            None => {
                let classes = class_value(tag);
                let nested = !first
                    && !root.is_empty()
                    && classes
                        .is_some_and(|(start, end)| tag[start..end].split_whitespace().any(|class| class == root));
                if nested {
                    if has_children {
                        skipping = Some((name.clone(), 1));
                    }
                    out.push_str(tag);
                } else {
                    write_tag(&mut out, tag, classes, targets);
                }
            }
        }
        first = false;

        if has_children && RAW_TEXT.contains(&name.as_str()) {
            let close = format!("</{name}");
            let body_end = rest.find(&close).unwrap_or(rest.len());
            out.push_str(&rest[..body_end]);
            rest = &rest[body_end..];
        }
    }
    out.push_str(rest);
    out
}

/// The index just past the tag's closing `>`, ignoring `>` inside quoted values.
fn tag_end(tag: &str) -> Option<usize> {
    let mut quote = None;
    for (index, character) in tag.char_indices().skip(1) {
        match (quote, character) {
            (None, '"' | '\'') => quote = Some(character),
            (Some(open), _) if open == character => quote = None,
            (None, '>') => return Some(index + 1),
            _ => {}
        }
    }
    None
}

fn tag_name(after_bracket: &str) -> String {
    after_bracket
        .chars()
        .take_while(|character| character.is_ascii_alphanumeric() || *character == '-')
        .collect::<String>()
        .to_ascii_lowercase()
}

/// The byte range of the `class` attribute's value inside an opening tag.
fn class_value(tag: &str) -> Option<(usize, usize)> {
    let mut search = 0;
    while let Some(found) = tag[search..].find("class=\"") {
        let at = search + found;
        let before = tag[..at].chars().next_back();
        if before.is_some_and(char::is_whitespace) {
            let start = at + "class=\"".len();
            let end = start + tag[start..].find('"')?;
            return Some((start, end));
        }
        search = at + 1;
    }
    None
}

fn write_tag(out: &mut String, tag: &str, classes: Option<(usize, usize)>, targets: &[(&str, &str)]) {
    let Some((start, end)) = classes else {
        out.push_str(tag);
        return;
    };
    let value = &tag[start..end];
    let own: Vec<&str> = value.split_whitespace().collect();
    let mut added: Vec<String> = Vec::new();
    for (target, extra) in targets {
        if !own.contains(target) {
            continue;
        }
        for class in extra.split_whitespace() {
            let class = escape(class).into_owned();
            if !own.contains(&class.as_str()) && !added.contains(&class) {
                added.push(class);
            }
        }
    }
    if added.is_empty() {
        out.push_str(tag);
        return;
    }
    out.push_str(&tag[..end]);
    let _ = write!(out, " {}", added.join(" "));
    out.push_str(&tag[end..]);
}

#[cfg(test)]
mod tests {
    use super::rewrite;

    #[test]
    fn appends_to_matching_layers_once() {
        let html = rewrite(
            r#"<article class="cg-card"><div class="cg-card__header x"><h3 class="cg-card__title">T</h3></div></article>"#,
            "cg-card",
            &[("cg-card__header", "px-6 x"), ("cg-card__title", "text-xl")],
        );
        assert_eq!(
            html,
            r#"<article class="cg-card"><div class="cg-card__header x px-6"><h3 class="cg-card__title text-xl">T</h3></div></article>"#
        );
    }

    #[test]
    fn leaves_nested_components_of_the_same_kind_alone() {
        let html = rewrite(
            r#"<article class="cg-card"><div class="cg-card__content"><article class="cg-card"><div class="cg-card__content"><div><br></div></div></article></div><p class="cg-card__content"></p></article>"#,
            "cg-card",
            &[("cg-card__content", "p-2")],
        );
        assert_eq!(
            html,
            r#"<article class="cg-card"><div class="cg-card__content p-2"><article class="cg-card"><div class="cg-card__content"><div><br></div></div></article></div><p class="cg-card__content p-2"></p></article>"#
        );
    }

    #[test]
    fn escapes_classes_and_skips_quoted_brackets_and_scripts() {
        let html = rewrite(
            r#"<div class="cg-a" data-x="a>b"><script>"<p class='cg-a__b'>"</script><p class="cg-a__b"></p></div>"#,
            "cg-a",
            &[("cg-a__b", "[&>svg]:size-4")],
        );
        assert_eq!(
            html,
            r#"<div class="cg-a" data-x="a>b"><script>"<p class='cg-a__b'>"</script><p class="cg-a__b [&amp;&gt;svg]:size-4"></p></div>"#
        );
    }
}
