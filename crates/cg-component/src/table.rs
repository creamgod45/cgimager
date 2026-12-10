use std::collections::BTreeMap;
use std::fmt::Write;

use laravel::view::Html;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{Content, escape, safe_http_url};
use crate::pagination::Pagination;

#[derive(Clone, Debug)]
pub struct TableColumn {
    pub key: String,
    pub label: String,
    pub align: &'static str,
    pub wrap: bool,
    pub sortable: bool,
    pub sort_direction: Option<&'static str>,
    pub sort_url: Option<String>,
    pub visible_from: Option<&'static str>,
}

impl TableColumn {
    #[must_use]
    pub fn new(key: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            align: "start",
            wrap: true,
            sortable: false,
            sort_direction: None,
            sort_url: None,
            visible_from: None,
        }
    }

    /// # Panics
    ///
    /// Panics if `align` is not `start`, `center`, or `end`.
    #[must_use]
    pub fn align(mut self, align: &str) -> Self {
        self.align = match align {
            "start" => "start",
            "center" => "center",
            "end" => "end",
            _ => panic!("TableColumn align 只接受 start、center 或 end。"),
        };
        self
    }

    #[must_use]
    pub const fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    #[must_use]
    pub fn sortable(mut self, url: impl Into<String>, direction: Option<&str>) -> Self {
        let url = url.into();
        assert!(safe_http_url(&url), "TableColumn sort URL 不安全。");
        self.sortable = true;
        self.sort_url = Some(url);
        self.sort_direction = direction.map(|d| match d {
            "asc" => "asc",
            "desc" => "desc",
            _ => panic!("TableColumn sort direction 只接受 asc 或 desc。"),
        });
        self
    }
}

#[derive(Clone, Debug)]
pub struct TableRow {
    pub key: String,
    pub cells: BTreeMap<String, Content>,
}

impl TableRow {
    #[must_use]
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            cells: BTreeMap::new(),
        }
    }

    #[must_use]
    pub fn cell(mut self, column: impl Into<String>, value: impl Into<Content>) -> Self {
        self.cells.insert(column.into(), value.into());
        self
    }

    #[must_use]
    pub fn cell_component(mut self, column: impl Into<String>, component: impl Component) -> Self {
        self.cells.insert(column.into(), Content::Html(component.render()));
        self
    }
}

#[derive(Clone, Debug)]
pub struct Table {
    columns: Vec<TableColumn>,
    rows: Vec<TableRow>,
    caption: Option<Content>,
    accessible_label: String,
    empty_state: Content,
    striped: bool,
    hoverable: bool,
    compact: bool,
    sticky_header: bool,
    sticky_footer: bool,
    max_height: Option<&'static str>,
    stack_on: Option<&'static str>,
    pagination: Option<Pagination>,
    table_id: Option<String>,
    attributes: Attributes,
}

impl Default for Table {
    fn default() -> Self {
        Self::new()
    }
}

impl Table {
    #[must_use]
    pub fn new() -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
            caption: None,
            accessible_label: "資料表".to_owned(),
            empty_state: Content::from("沒有資料"),
            striped: false,
            hoverable: true,
            compact: false,
            sticky_header: false,
            sticky_footer: false,
            max_height: None,
            stack_on: None,
            pagination: None,
            table_id: None,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.columns = columns.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push_column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }

    #[must_use]
    pub fn rows(mut self, rows: impl IntoIterator<Item = TableRow>) -> Self {
        self.rows = rows.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push_row(mut self, row: TableRow) -> Self {
        self.rows.push(row);
        self
    }

    #[must_use]
    pub fn caption(mut self, caption: impl Into<Content>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.accessible_label = label.into();
        self
    }

    #[must_use]
    pub fn empty_state(mut self, content: impl Into<Content>) -> Self {
        self.empty_state = content.into();
        self
    }

    #[must_use]
    pub const fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    #[must_use]
    pub const fn hoverable(mut self, hoverable: bool) -> Self {
        self.hoverable = hoverable;
        self
    }

    #[must_use]
    pub const fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    #[must_use]
    pub const fn sticky_header(mut self, sticky: bool) -> Self {
        self.sticky_header = sticky;
        self
    }

    #[must_use]
    pub const fn sticky_footer(mut self, sticky: bool) -> Self {
        self.sticky_footer = sticky;
        self
    }

    /// # Panics
    ///
    /// Panics if `height` is unsupported.
    #[must_use]
    pub fn max_height(mut self, height: &str) -> Self {
        self.max_height = Some(match height {
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            "xl" => "xl",
            "screen" => "screen",
            _ => panic!("Table maxHeight 不受支援。"),
        });
        self
    }

    /// # Panics
    ///
    /// Panics if `breakpoint` is unsupported.
    #[must_use]
    pub fn stack_on(mut self, breakpoint: &str) -> Self {
        self.stack_on = Some(match breakpoint {
            "sm" => "sm",
            "md" => "md",
            "lg" => "lg",
            _ => panic!("Table stackOn 只接受 sm、md 或 lg。"),
        });
        self
    }

    #[must_use]
    pub fn pagination(mut self, pagination: Pagination) -> Self {
        self.pagination = Some(pagination);
        self
    }

    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.table_id = Some(id.into());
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

impl Component for Table {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Table {
    const NAME: &'static str = "Table";
    const ROOT: &'static str = "cg-table-shell";
    const SLOTS: &'static [crate::Slot] = &[
        ("table", "cg-table"),
        ("row", "cg-table__row"),
        ("heading", "cg-table__heading"),
        ("sort", "cg-table__sort"),
        ("cell", "cg-table__cell"),
        ("empty", "cg-table__empty"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Table {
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
        let seed = self
            .columns
            .iter()
            .map(|c| c.key.as_str())
            .collect::<Vec<_>>()
            .join(",");
        let table_id = self
            .table_id
            .clone()
            .unwrap_or_else(|| format!("cg-table-{}", &crate::runtime::render::fingerprint(&seed)[..10]));

        let mut table_classes = vec!["cg-table".to_owned()];
        if self.striped {
            table_classes.push("cg-table--striped".to_owned());
        }
        if self.hoverable {
            table_classes.push("cg-table--hoverable".to_owned());
        }
        if self.compact {
            table_classes.push("cg-table--compact".to_owned());
        }
        if self.sticky_header {
            table_classes.push("cg-table--sticky-header".to_owned());
        }
        if self.sticky_footer {
            table_classes.push("cg-table--sticky-footer".to_owned());
        }
        if let Some(stack) = self.stack_on {
            table_classes.push(format!("cg-table--stack-{stack}"));
        }

        let _ = write!(
            html,
            "<div{} data-component=\"table\" data-table-id=\"{}\" data-table-layout=\"standard\" data-table-order-name=\"order\" data-table-columns-name=\"columns\"><span class=\"cg-visually-hidden\" aria-live=\"polite\" data-table-live></span><div class=\"cg-table-scroll{}\"><table class=\"{}\">",
            self.attributes.render_except(&["cg-table-shell"], &["data-component"]),
            escape(&table_id),
            self.max_height
                .map_or_else(String::new, |h| format!(" cg-table-scroll--{h}")),
            table_classes.join(" ")
        );

        match &self.caption {
            Some(caption) => {
                let _ = write!(html, "<caption>{}</caption>", caption.to_markup());
            }
            None => {
                let _ = write!(
                    html,
                    "<caption class=\"cg-visually-hidden\">{}</caption>",
                    escape(&self.accessible_label)
                );
            }
        }

        html.push_str("<thead><tr>");
        for col in &self.columns {
            let mut cls = format!("cg-table__heading cg-table-cell--{}", col.align);
            if !col.wrap {
                cls.push_str(" cg-table-cell--nowrap");
            }
            if let Some(from) = col.visible_from {
                let _ = write!(cls, " cg-table-col--from-{from}");
            }
            let _ = write!(
                html,
                "<th scope=\"col\" class=\"{cls}\" data-column=\"{}\"",
                escape(&col.key)
            );
            if let Some(dir) = col.sort_direction {
                let aria = if dir == "asc" { "ascending" } else { "descending" };
                let _ = write!(html, " aria-sort=\"{aria}\"");
            }
            html.push('>');
            if col.sortable
                && let Some(url) = &col.sort_url
            {
                let arrow = match col.sort_direction {
                    Some("asc") => "↑",
                    Some("desc") => "↓",
                    _ => "↕",
                };
                let _ = write!(
                    html,
                    "<a class=\"cg-table__sort\" href=\"{}\"><span>{}</span><span aria-hidden=\"true\">{arrow}</span></a>",
                    escape(url),
                    escape(&col.label)
                );
            } else {
                html.push_str(&escape(&col.label));
            }
            html.push_str("</th>");
        }
        html.push_str("</tr></thead><tbody>");

        if self.rows.is_empty() {
            let colspan = self.columns.len().max(1);
            let _ = write!(
                html,
                "<tr><td class=\"cg-table__empty\" colspan=\"{colspan}\">{}</td></tr>",
                self.empty_state.to_markup()
            );
        } else {
            for (idx, row) in self.rows.iter().enumerate() {
                let row_cls = if idx % 2 == 1 {
                    "cg-table__row cg-table__row--even"
                } else {
                    "cg-table__row"
                };
                let _ = write!(html, "<tr class=\"{row_cls}\" data-row-key=\"{}\">", escape(&row.key));
                for col in &self.columns {
                    let mut cls = format!("cg-table__cell cg-table-cell--{}", col.align);
                    if !col.wrap {
                        cls.push_str(" cg-table-cell--nowrap");
                    }
                    let cell_html = row
                        .cells
                        .get(&col.key)
                        .map_or_else(|| Html::raw("").into_string(), |c| c.to_markup().into_owned());
                    let _ = write!(
                        html,
                        "<td class=\"{cls}\" data-column=\"{}\" data-label=\"{}\">{cell_html}</td>",
                        escape(&col.key),
                        escape(&col.label)
                    );
                }
                html.push_str("</tr>");
            }
        }
        html.push_str("</tbody></table></div>");

        if let Some(pagination) = &self.pagination {
            pagination.write_html(html);
        }
        html.push_str("</div>");
    }
}
