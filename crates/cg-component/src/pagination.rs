use std::fmt::Write;

use crate::Component;
use crate::attributes::{AttributeValue, Attributes};
use crate::html::{escape, safe_http_url};

/// Server-rendered pagination controls matching `Pagination/PaginationView.blade.php`.
#[derive(Clone, Debug)]
pub struct Pagination {
    current_page: u64,
    last_page: Option<u64>,
    total: Option<u64>,
    from: Option<u64>,
    to: Option<u64>,
    base_url: String,
    page_param: String,
    on_each_side: u64,
    label: String,
    show_summary: bool,
    hide_when_single_page: bool,
    attributes: Attributes,
}

impl Pagination {
    /// Creates a length-aware paginator (`current_page`, `last_page`) with URLs built from `base_url`.
    #[must_use]
    pub fn new(current_page: u64, last_page: u64, base_url: impl Into<String>) -> Self {
        Self {
            current_page: current_page.max(1),
            last_page: Some(last_page.max(1)),
            total: None,
            from: None,
            to: None,
            base_url: base_url.into(),
            page_param: "page".to_owned(),
            on_each_side: 2,
            label: "分頁導覽".to_owned(),
            show_summary: true,
            hide_when_single_page: true,
            attributes: Attributes::default(),
        }
    }

    #[must_use]
    pub const fn summary(mut self, from: u64, to: u64, total: u64) -> Self {
        self.from = Some(from);
        self.to = Some(to);
        self.total = Some(total);
        self
    }

    #[must_use]
    pub fn page_param(mut self, param: impl Into<String>) -> Self {
        self.page_param = param.into();
        self
    }

    /// # Panics
    ///
    /// Panics if `pages > 10`.
    #[must_use]
    pub fn on_each_side(mut self, pages: u64) -> Self {
        assert!(pages <= 10, "Pagination onEachSide 必須介於 0 到 10。");
        self.on_each_side = pages;
        self
    }

    /// # Panics
    ///
    /// Panics if `label` is empty.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        let label = label.into();
        assert!(!label.trim().is_empty(), "Pagination accessible label 不可為空。");
        self.label = label;
        self
    }

    #[must_use]
    pub const fn show_summary(mut self, show: bool) -> Self {
        self.show_summary = show;
        self
    }

    #[must_use]
    pub const fn hide_when_single_page(mut self, hide: bool) -> Self {
        self.hide_when_single_page = hide;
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

    fn page_url(&self, page: u64) -> String {
        assert!(safe_http_url(&self.base_url), "Pagination 產生了不安全的 URL。");
        let sep = if self.base_url.contains('?') { '&' } else { '?' };
        format!("{}{sep}{}={page}", self.base_url, self.page_param)
    }

    fn page_range(&self, last: u64) -> Vec<Option<u64>> {
        let start = self.current_page.saturating_sub(self.on_each_side).max(1);
        let end = (self.current_page + self.on_each_side).min(last);
        let mut numbers = vec![1, last];
        numbers.extend(start..=end);
        numbers.sort_unstable();
        numbers.dedup();

        let mut items = Vec::new();
        let mut prev: Option<u64> = None;
        for page in numbers {
            if let Some(p) = prev
                && page - p > 1
            {
                items.push(None);
            }
            items.push(Some(page));
            prev = Some(page);
        }
        items
    }
}

impl Component for Pagination {
    fn write_html(&self, html: &mut String) {
        let prev_page = (self.current_page > 1).then(|| self.current_page - 1);
        let next_page = self
            .last_page
            .and_then(|last| (self.current_page < last).then(|| self.current_page + 1));
        let has_pages = prev_page.is_some() || next_page.is_some();

        if self.hide_when_single_page && !has_pages {
            return;
        }

        let _ = write!(
            html,
            "<nav{} data-component=\"pagination\" role=\"navigation\" aria-label=\"{}\">",
            self.attributes
                .render_except(&["cg-pagination"], &["data-component", "role", "aria-label"]),
            escape(&self.label)
        );

        match prev_page {
            None => {
                html.push_str("<span class=\"cg-pagination__step is-disabled\" aria-disabled=\"true\">上一頁</span>")
            }
            Some(page) => {
                let _ = write!(
                    html,
                    "<a class=\"cg-pagination__step\" href=\"{}\" rel=\"prev\">上一頁</a>",
                    escape(&self.page_url(page))
                );
            }
        }

        if let Some(last) = self.last_page {
            html.push_str("<span class=\"cg-pagination__pages\">");
            for item in self.page_range(last) {
                match item {
                    None => html.push_str("<span class=\"cg-pagination__ellipsis\" aria-hidden=\"true\">…</span>"),
                    Some(page) if page == self.current_page => {
                        let _ = write!(
                            html,
                            "<span class=\"cg-pagination__page is-current\" aria-current=\"page\">{page}</span>"
                        );
                    }
                    Some(page) => {
                        let _ = write!(
                            html,
                            "<a class=\"cg-pagination__page\" href=\"{}\">{page}</a>",
                            escape(&self.page_url(page))
                        );
                    }
                }
            }
            html.push_str("</span>");
        } else {
            let _ = write!(
                html,
                "<span class=\"cg-pagination__page is-current\" aria-current=\"page\">{}</span>",
                self.current_page
            );
        }

        if self.show_summary {
            html.push_str("<span class=\"cg-pagination__summary\">");
            if let Some(total) = self.total {
                let _ = write!(html, "{}–{} / {total}", self.from.unwrap_or(0), self.to.unwrap_or(0));
            } else {
                let _ = write!(html, "第 {} 頁", self.current_page);
            }
            html.push_str("</span>");
        }

        match next_page {
            None => {
                html.push_str("<span class=\"cg-pagination__step is-disabled\" aria-disabled=\"true\">下一頁</span>")
            }
            Some(page) => {
                let _ = write!(
                    html,
                    "<a class=\"cg-pagination__step\" href=\"{}\" rel=\"next\">下一頁</a>",
                    escape(&self.page_url(page))
                );
            }
        }

        html.push_str("</nav>");
    }
}
