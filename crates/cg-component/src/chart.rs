use std::collections::BTreeMap;
use std::fmt::Write;

use serde::Serialize;
use serde_json::{Value, json};

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::escape;

#[derive(Clone, Debug, Serialize)]
pub struct ChartSeries {
    pub field: String,
    pub label: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub axis: Option<u8>,
}

impl ChartSeries {
    #[must_use]
    pub fn new(field: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            label: label.into(),
            r#type: None,
            color: None,
            axis: None,
        }
    }

    #[must_use]
    pub fn chart_type(mut self, kind: impl Into<String>) -> Self {
        self.r#type = Some(kind.into());
        self
    }

    #[must_use]
    pub fn color(mut self, color: impl Into<String>) -> Self {
        self.color = Some(color.into());
        self
    }

    #[must_use]
    pub const fn y2(mut self) -> Self {
        self.axis = Some(1);
        self
    }
}

#[derive(Clone, Debug)]
pub struct Chart {
    name: String,
    chart_type: &'static str,
    label: String,
    height: String,
    category_field: Option<String>,
    date_field: Option<String>,
    series: Vec<ChartSeries>,
    rows: Vec<Value>,
    title: Option<String>,
    subtitle: Option<String>,
    empty_text: String,
    empty_hint: Option<String>,
    cursor: &'static str,
    theme: &'static str,
    legend: bool,
    ranges: Vec<String>,
    granularity: Vec<String>,
    export_formats: Vec<String>,
    source: Option<String>,
    source_args: BTreeMap<String, Value>,
    driver: Option<String>,
    attributes: Attributes,
}

impl Chart {
    pub const TYPES: &'static [&'static str] = &[
        "line", "area", "step", "column", "bar", "scatter", "pie", "donut", "gantt", "raw",
    ];

    /// # Panics
    ///
    /// Panics if `name` is invalid.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        let name = name.into();
        let valid = name.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-'));
        assert!(valid, "Chart name 不合法 [{name}]。");
        Self {
            name,
            chart_type: "line",
            label: "圖表".to_owned(),
            height: "420px".to_owned(),
            category_field: None,
            date_field: None,
            series: Vec::new(),
            rows: Vec::new(),
            title: None,
            subtitle: None,
            empty_text: "目前沒有可顯示的資料".to_owned(),
            empty_hint: None,
            cursor: "cross",
            theme: "animated",
            legend: true,
            ranges: Vec::new(),
            granularity: Vec::new(),
            export_formats: Vec::new(),
            source: None,
            source_args: BTreeMap::new(),
            driver: None,
            attributes: Attributes::default(),
        }
    }

    /// # Panics
    ///
    /// Panics if `kind` is not in [`Self::TYPES`].
    #[must_use]
    pub fn chart_type(mut self, kind: &str) -> Self {
        self.chart_type = Self::TYPES
            .iter()
            .copied()
            .find(|t| *t == kind)
            .unwrap_or_else(|| panic!("Chart type 只接受 {}。", Self::TYPES.join("、")));
        self
    }

    #[must_use]
    pub fn line(self) -> Self {
        self.chart_type("line")
    }

    #[must_use]
    pub fn bar(self) -> Self {
        self.chart_type("bar")
    }

    #[must_use]
    pub fn column(self) -> Self {
        self.chart_type("column")
    }

    #[must_use]
    pub fn pie(self) -> Self {
        self.chart_type("pie")
    }

    #[must_use]
    pub fn donut(self) -> Self {
        self.chart_type("donut")
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    #[must_use]
    pub fn height(mut self, height: impl Into<String>) -> Self {
        self.height = height.into();
        self
    }

    #[must_use]
    pub fn category_field(mut self, field: impl Into<String>) -> Self {
        self.category_field = Some(field.into());
        self
    }

    #[must_use]
    pub fn date_field(mut self, field: impl Into<String>) -> Self {
        self.date_field = Some(field.into());
        self
    }

    #[must_use]
    pub fn series(mut self, series: impl IntoIterator<Item = ChartSeries>) -> Self {
        self.series = series.into_iter().collect();
        self
    }

    #[must_use]
    pub fn push_series(mut self, s: ChartSeries) -> Self {
        self.series.push(s);
        self
    }

    #[must_use]
    pub fn data(mut self, rows: impl IntoIterator<Item = Value>) -> Self {
        self.rows = rows.into_iter().collect();
        self
    }

    #[must_use]
    pub fn source(mut self, method: impl Into<String>) -> Self {
        self.source = Some(method.into());
        self
    }

    #[must_use]
    pub fn driver(mut self, driver: impl Into<String>) -> Self {
        self.driver = Some(driver.into());
        self
    }

    #[must_use]
    pub fn exportable(mut self, formats: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.export_formats = formats.into_iter().map(Into::into).collect();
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

fn safe_json_for_script(value: &impl Serialize) -> String {
    serde_json::to_string(value)
        .unwrap_or_else(|_| "[]".to_owned())
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
}

impl Component for Chart {
    fn write_html(&self, html: &mut String) {
        let start = html.len();
        self.write_layers(html);
        crate::slots::apply(self, html, start);
    }

    fn slot_error(&self) -> Option<String> {
        crate::slots::unknown(self)
    }
}

impl crate::Slotted for Chart {
    const NAME: &'static str = "Chart";
    const ROOT: &'static str = "cg-chart";
    const SLOTS: &'static [crate::Slot] = &[
        ("header", "cg-chart__header"),
        ("title", "cg-chart__title"),
        ("subtitle", "cg-chart__subtitle"),
        ("toolbar", "cg-chart__toolbar"),
        ("group", "cg-chart__group"),
        ("button", "cg-chart__button"),
        ("menu", "cg-chart__menu"),
        ("menu-list", "cg-chart__menu-list"),
        ("menu-item", "cg-chart__menu-item"),
        ("stage", "cg-chart__stage"),
        ("canvas", "cg-chart__canvas"),
        ("empty", "cg-chart__empty"),
        ("status", "cg-chart__status"),
    ];

    fn slot_attributes(&self) -> &crate::Attributes {
        &self.attributes
    }

    fn slot_attributes_mut(&mut self) -> &mut crate::Attributes {
        &mut self.attributes
    }
}

impl Chart {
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
        let dom_id = format!("cg-chart-{}", self.name);
        let mut spec = json!({
            "type": self.chart_type,
            "theme": self.theme,
            "cursor": self.cursor,
            "legend": self.legend,
            "series": self.series,
        });
        if let Some(cat) = &self.category_field {
            spec["categoryField"] = json!(cat);
        }
        if let Some(date) = &self.date_field {
            spec["dateField"] = json!(date);
        }
        if let Some(source) = &self.source {
            spec["source"] = json!(source);
        }
        if let Some(driver) = &self.driver {
            spec["driver"] = json!(driver);
        }

        let spec_json = serde_json::to_string(&spec).unwrap_or_else(|_| "{}".to_owned());
        let type_cls = format!("cg-chart--{}", self.chart_type);

        let _ = write!(
            html,
            "<section{} id=\"{}\" data-component=\"chart\" data-chart=\"{}\"",
            self.attributes.render_except(
                &["cg-chart", &type_cls],
                &[
                    "id",
                    "data-component",
                    "data-chart",
                    "data-chart-source",
                    "data-chart-source-args",
                    "role",
                    "aria-label",
                    "style",
                ]
            ),
            escape(&dom_id),
            escape(&spec_json)
        );
        if let Some(source) = &self.source {
            let _ = write!(html, " data-chart-source=\"{}\"", escape(source));
        }
        if !self.source_args.is_empty() {
            let args_json = serde_json::to_string(&self.source_args).unwrap_or_else(|_| "{}".to_owned());
            let _ = write!(html, " data-chart-source-args=\"{}\"", escape(&args_json));
        }
        let _ = write!(
            html,
            " role=\"figure\" aria-label=\"{}\" style=\"--cg-chart-height: {};\">",
            escape(&self.label),
            escape(&self.height)
        );

        if let Some(title) = &self.title {
            let _ = write!(
                html,
                "<header class=\"cg-chart__header\"><h3 class=\"cg-chart__title\">{}</h3>",
                escape(title)
            );
            if let Some(sub) = &self.subtitle {
                let _ = write!(html, "<p class=\"cg-chart__subtitle\">{}</p>", escape(sub));
            }
            html.push_str("</header>");
        }

        let can_refresh = self.source.is_some();
        if !self.ranges.is_empty() || !self.granularity.is_empty() || !self.export_formats.is_empty() || can_refresh {
            html.push_str("<div class=\"cg-chart__toolbar\" role=\"toolbar\" aria-label=\"Chart tools\">");
            if !self.ranges.is_empty() {
                html.push_str("<div class=\"cg-chart__group\" role=\"group\" aria-label=\"Time range\">");
                for range in &self.ranges {
                    let text = if range == "all" { "All" } else { range.as_str() };
                    let _ = write!(
                        html,
                        "<button type=\"button\" class=\"cg-chart__button\" data-chart-range=\"{}\">{}</button>",
                        escape(range),
                        escape(text)
                    );
                }
                html.push_str("</div>");
            }
            html.push_str("<div class=\"cg-chart__group cg-chart__group--end\">");
            if !matches!(self.chart_type, "pie" | "donut" | "gantt" | "raw") {
                html.push_str(
                    "<button type=\"button\" class=\"cg-chart__button\" data-chart-reset>Reset zoom</button>",
                );
            }
            if can_refresh {
                html.push_str("<button type=\"button\" class=\"cg-chart__button\" data-chart-reload>Refresh</button>");
            }
            if !self.export_formats.is_empty() {
                html.push_str("<details class=\"cg-chart__menu\"><summary class=\"cg-chart__button\">Export</summary><div class=\"cg-chart__menu-list\" role=\"menu\">");
                for format in &self.export_formats {
                    let label = if format == "html" {
                        "HTML（互動）".to_owned()
                    } else {
                        format.to_uppercase()
                    };
                    let _ = write!(
                        html,
                        "<button type=\"button\" role=\"menuitem\" class=\"cg-chart__menu-item\" data-chart-export=\"{}\">{}</button>",
                        escape(format),
                        escape(&label)
                    );
                }
                html.push_str("</div></details>");
            }
            html.push_str("</div></div>");
        }

        let empty_hidden = !self.rows.is_empty() || self.source.is_some();
        let _ = write!(
            html,
            "<div class=\"cg-chart__stage\"><div class=\"cg-chart__canvas\" data-chart-canvas></div><div class=\"cg-chart__empty\" data-chart-empty role=\"status\"{}><strong>{}</strong>",
            if empty_hidden { " hidden" } else { "" },
            escape(&self.empty_text)
        );
        if let Some(hint) = &self.empty_hint {
            let _ = write!(html, "<span>{}</span>", escape(hint));
        }
        html.push_str("</div></div><div class=\"cg-chart__status\" data-chart-status role=\"status\" hidden></div>");
        let _ = write!(
            html,
            "<script type=\"application/json\" data-chart-data>{}</script></section>",
            safe_json_for_script(&self.rows)
        );
    }
}
