//! Explicit component catalog and auditor, ported from PHP `App\Component\Catalog`.
//!
//! Every public component is registered explicitly so adding a source file never silently
//! publishes a new API. `component:list` reads this catalog, `component:lint` audits it against
//! the source tree, and `make:component` inserts new entries above the `// make:component` marker.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;
use std::str::FromStr;
use std::sync::{OnceLock, RwLock};

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ComponentCategory {
    Primitive,
    Action,
    Field,
    Data,
    Feedback,
    Navigation,
    Status,
    Content,
    Overlay,
    Structure,
    Accessibility,
}

impl ComponentCategory {
    pub const ALL: &'static [Self] = &[
        Self::Primitive,
        Self::Action,
        Self::Field,
        Self::Data,
        Self::Feedback,
        Self::Navigation,
        Self::Status,
        Self::Content,
        Self::Overlay,
        Self::Structure,
        Self::Accessibility,
    ];

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Primitive => "primitive",
            Self::Action => "action",
            Self::Field => "field",
            Self::Data => "data",
            Self::Feedback => "feedback",
            Self::Navigation => "navigation",
            Self::Status => "status",
            Self::Content => "content",
            Self::Overlay => "overlay",
            Self::Structure => "structure",
            Self::Accessibility => "accessibility",
        }
    }

    #[must_use]
    pub const fn variant_name(self) -> &'static str {
        match self {
            Self::Primitive => "Primitive",
            Self::Action => "Action",
            Self::Field => "Field",
            Self::Data => "Data",
            Self::Feedback => "Feedback",
            Self::Navigation => "Navigation",
            Self::Status => "Status",
            Self::Content => "Content",
            Self::Overlay => "Overlay",
            Self::Structure => "Structure",
            Self::Accessibility => "Accessibility",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Primitive => "基礎呈現",
            Self::Action => "動作",
            Self::Field => "輸入欄位",
            Self::Data => "資料組合",
            Self::Feedback => "回饋",
            Self::Navigation => "導覽",
            Self::Status => "狀態與流程",
            Self::Content => "內容與媒體",
            Self::Overlay => "浮動介面",
            Self::Structure => "頁面結構",
            Self::Accessibility => "可及性",
        }
    }
}

impl fmt::Display for ComponentCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ComponentCategory {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .iter()
            .copied()
            .find(|category| category.as_str() == value)
            .ok_or_else(|| format!("未知的 Component category [{value}]。"))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ComponentContract {
    Component,
    Action,
    Field,
}

impl ComponentContract {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Component => "component",
            Self::Action => "action",
            Self::Field => "field",
        }
    }

    #[must_use]
    pub const fn variant_name(self) -> &'static str {
        match self {
            Self::Component => "Component",
            Self::Action => "Action",
            Self::Field => "Field",
        }
    }
}

impl FromStr for ComponentContract {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_ascii_lowercase().as_str() {
            "component" => Ok(Self::Component),
            "action" => Ok(Self::Action),
            "field" => Ok(Self::Field),
            _ => Err("Component type 只接受 component、field 或 action。".to_owned()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ComponentDefinition {
    pub id: String,
    pub struct_name: String,
    pub module: String,
    pub template_fn: String,
    pub label: String,
    pub category: ComponentCategory,
    pub contract: ComponentContract,
    pub description: String,
    pub tags: Vec<String>,
    pub package: String,
    pub since: String,
}

struct BuiltinSpec {
    id: &'static str,
    struct_name: &'static str,
    module: &'static str,
    template_fn: &'static str,
    label: &'static str,
    category: ComponentCategory,
    contract: ComponentContract,
    description: &'static str,
    tags: &'static [&'static str],
    since: &'static str,
}

macro_rules! builtin {
    ($id:literal, $struct:literal, $module:literal, $tpl:literal, $label:literal, $cat:ident, $contract:ident, $desc:literal, $tags:expr) => {
        BuiltinSpec {
            id: $id,
            struct_name: $struct,
            module: $module,
            template_fn: $tpl,
            label: $label,
            category: ComponentCategory::$cat,
            contract: ComponentContract::$contract,
            description: $desc,
            tags: $tags,
            since: "0.1.0",
        }
    };
}

const BUILTIN_COMPONENTS: &[BuiltinSpec] = &[
    // Primitive
    builtin!(
        "icon",
        "Icon",
        "icon",
        "cg_icon",
        "Icon",
        Primitive,
        Component,
        "SVG 圖示元件。",
        &["svg", "symbol"]
    ),
    builtin!(
        "heading",
        "Heading",
        "heading",
        "cg_heading",
        "Heading",
        Primitive,
        Component,
        "標題與說明群組。",
        &["title", "typography"]
    ),
    builtin!(
        "image",
        "Image",
        "image",
        "cg_image",
        "Image",
        Primitive,
        Component,
        "響應式圖片元件。",
        &["media", "picture"]
    ),
    builtin!(
        "badge",
        "Badge",
        "badge",
        "cg_badge",
        "Badge",
        Primitive,
        Component,
        "狀態與分類標籤。",
        &["tag", "label"]
    ),
    builtin!(
        "label",
        "Label",
        "label",
        "cg_label",
        "Label",
        Primitive,
        Component,
        "表單欄位標籤。",
        &["form"]
    ),
    builtin!(
        "separator",
        "Separator",
        "separator",
        "cg_separator",
        "Separator",
        Primitive,
        Component,
        "水平或垂直分隔線。",
        &["divider"]
    ),
    builtin!(
        "stack",
        "Stack",
        "stack",
        "cg_stack",
        "Stack",
        Primitive,
        Component,
        "彈性排列容器。",
        &["layout"]
    ),
    // Action
    builtin!(
        "button",
        "Button",
        "button",
        "cg_button",
        "Button",
        Action,
        Action,
        "互動按鈕元件。",
        &["action", "submit"]
    ),
    builtin!(
        "button-group",
        "ButtonGroup",
        "button_group",
        "cg_button_group",
        "ButtonGroup",
        Action,
        Action,
        "按鈕群組容器。",
        &["group"]
    ),
    builtin!(
        "dropdown-menu",
        "DropdownMenu",
        "dropdown_menu",
        "cg_dropdown_menu",
        "DropdownMenu",
        Action,
        Action,
        "原生 details 下拉選單。",
        &["menu"]
    ),
    builtin!(
        "link",
        "Link",
        "link",
        "cg_link",
        "Link",
        Action,
        Action,
        "動作樣式超連結。",
        &["anchor"]
    ),
    // Field
    builtin!(
        "checkbox",
        "Checkbox",
        "checkbox",
        "cg_checkbox",
        "Checkbox",
        Field,
        Field,
        "核取方塊欄位。",
        &["form"]
    ),
    builtin!(
        "color-picker",
        "ColorPicker",
        "color_picker",
        "cg_color_picker",
        "ColorPicker",
        Field,
        Field,
        "色彩選擇器欄位。",
        &["color"]
    ),
    builtin!(
        "combobox",
        "Combobox",
        "combobox",
        "cg_combobox",
        "Combobox",
        Field,
        Field,
        "可搜尋下拉選單欄位。",
        &["autocomplete"]
    ),
    builtin!(
        "date-input",
        "DateInput",
        "date_input",
        "cg_date_input",
        "DateInput",
        Field,
        Field,
        "原生日期與時間輸入欄位。",
        &["date", "time"]
    ),
    builtin!(
        "date-picker",
        "DatePicker",
        "date_picker",
        "cg_date_picker",
        "DatePicker",
        Field,
        Field,
        "附月曆彈窗的日期選擇器。",
        &["calendar"]
    ),
    builtin!(
        "file-upload",
        "FileUpload",
        "file_upload",
        "cg_file_upload",
        "FileUpload",
        Field,
        Field,
        "檔案上傳欄位。",
        &["upload"]
    ),
    builtin!(
        "file-drop",
        "FileDrop",
        "file_drop",
        "cg_file_drop",
        "FileDrop",
        Field,
        Component,
        "分塊上傳、可續傳的拖放上傳區，完成的檔案 id 隨表單送出。",
        &["upload", "dropzone", "chunked"]
    ),
    builtin!(
        "radio-button",
        "RadioButton",
        "radio_button",
        "cg_radio_button",
        "RadioButton",
        Field,
        Field,
        "單選按鈕欄位。",
        &["radio"]
    ),
    builtin!(
        "rating",
        "Rating",
        "rating",
        "cg_rating",
        "Rating",
        Field,
        Field,
        "星級評分欄位。",
        &["stars"]
    ),
    builtin!(
        "rich-text-editor",
        "RichTextEditor",
        "rich_text_editor",
        "cg_rich_text_editor",
        "RichTextEditor",
        Field,
        Field,
        "富文字編輯器欄位。",
        &["editor", "wysiwyg"]
    ),
    builtin!(
        "search-input",
        "SearchInput",
        "search_input",
        "cg_search_input",
        "SearchInput",
        Field,
        Field,
        "搜尋輸入框欄位。",
        &["search"]
    ),
    builtin!(
        "segmented-control",
        "SegmentedControl",
        "segmented_control",
        "cg_segmented_control",
        "SegmentedControl",
        Field,
        Field,
        "分段單選控制項。",
        &["segmented"]
    ),
    builtin!(
        "select",
        "Select",
        "select",
        "cg_select",
        "Select",
        Field,
        Field,
        "原生下拉選擇欄位。",
        &["dropdown"]
    ),
    builtin!(
        "slider",
        "Slider",
        "slider",
        "cg_slider",
        "Slider",
        Field,
        Field,
        "數值範圍滑桿欄位。",
        &["range"]
    ),
    builtin!(
        "text-area",
        "TextArea",
        "text_area",
        "cg_text_area",
        "TextArea",
        Field,
        Field,
        "多行文字輸入欄位。",
        &["textarea"]
    ),
    builtin!(
        "text-input",
        "TextInput",
        "text_input",
        "cg_text_input",
        "TextInput",
        Field,
        Field,
        "單行文字輸入欄位。",
        &["input"]
    ),
    builtin!(
        "toggle",
        "Toggle",
        "toggle",
        "cg_toggle",
        "Toggle",
        Field,
        Field,
        "開關切換欄位。",
        &["switch"]
    ),
    // Data
    builtin!(
        "chart",
        "Chart",
        "chart",
        "cg_chart",
        "Chart",
        Data,
        Component,
        "圖表元件（amCharts / Chart.js）。",
        &["amcharts", "graph", "gantt", "pie", "dashboard"]
    ),
    builtin!(
        "accordion",
        "Accordion",
        "accordion",
        "cg_accordion",
        "Accordion",
        Data,
        Component,
        "原生 details 手風琴折疊面板。",
        &["collapse"]
    ),
    builtin!(
        "item-list",
        "ItemList",
        "item_list",
        "cg_item_list",
        "ItemList",
        Data,
        Component,
        "結構化項目清單。",
        &["list"]
    ),
    builtin!(
        "table",
        "Table",
        "table",
        "cg_table",
        "Table",
        Data,
        Component,
        "資料表元件。",
        &["grid"]
    ),
    builtin!(
        "tabs",
        "Tabs",
        "tabs",
        "cg_tabs",
        "Tabs",
        Data,
        Component,
        "頁籤切換元件。",
        &["tabpanel"]
    ),
    builtin!(
        "tree-view",
        "TreeView",
        "tree_view",
        "cg_tree_view",
        "TreeView",
        Data,
        Component,
        "階層樹狀導覽元件。",
        &["tree"]
    ),
    // Feedback
    builtin!(
        "alert",
        "Alert",
        "alert",
        "cg_alert",
        "Alert",
        Feedback,
        Component,
        "內嵌警示與狀態訊息。",
        &["notice"]
    ),
    builtin!(
        "callout",
        "Callout",
        "callout",
        "cg_callout",
        "Callout",
        Feedback,
        Component,
        "側邊補充說明提示區塊。",
        &["aside"]
    ),
    builtin!(
        "toast",
        "Toast",
        "toast",
        "cg_toast",
        "Toast",
        Feedback,
        Component,
        "浮動通知訊息元件。",
        &["notification"]
    ),
    // Navigation
    builtin!(
        "breadcrumbs",
        "Breadcrumbs",
        "breadcrumbs",
        "cg_breadcrumbs",
        "Breadcrumbs",
        Navigation,
        Component,
        "麵包屑路徑導覽。",
        &["trail"]
    ),
    builtin!(
        "navigation",
        "Navigation",
        "navigation",
        "cg_navigation",
        "Navigation",
        Navigation,
        Component,
        "階層式主導覽選單。",
        &["menu"]
    ),
    builtin!(
        "pagination",
        "Pagination",
        "pagination",
        "cg_pagination",
        "Pagination",
        Navigation,
        Component,
        "分頁導覽控制項。",
        &["pager"]
    ),
    // Status
    builtin!(
        "progress-bar",
        "ProgressBar",
        "progress_bar",
        "cg_progress_bar",
        "ProgressBar",
        Status,
        Component,
        "線性進度條。",
        &["progress"]
    ),
    builtin!(
        "progress-indicator",
        "ProgressIndicator",
        "progress_indicator",
        "cg_progress_indicator",
        "ProgressIndicator",
        Status,
        Component,
        "環形進度指示器。",
        &["circular"]
    ),
    builtin!(
        "skeleton",
        "Skeleton",
        "skeleton",
        "cg_skeleton",
        "Skeleton",
        Status,
        Component,
        "載入骨架佔位符。",
        &["loading"]
    ),
    builtin!(
        "spinner",
        "Spinner",
        "spinner",
        "cg_spinner",
        "Spinner",
        Status,
        Component,
        "旋轉載入指示器。",
        &["loading"]
    ),
    builtin!(
        "stepper",
        "Stepper",
        "stepper",
        "cg_stepper",
        "Stepper",
        Status,
        Component,
        "多步驟流程進度條。",
        &["workflow"]
    ),
    // Content
    builtin!(
        "avatar",
        "Avatar",
        "avatar",
        "cg_avatar",
        "Avatar",
        Content,
        Component,
        "使用者頭像與狀態徽章。",
        &["profile"]
    ),
    builtin!(
        "card",
        "Card",
        "card",
        "cg_card",
        "Card",
        Content,
        Component,
        "卡片容器元件。",
        &["panel"]
    ),
    builtin!(
        "carousel",
        "Carousel",
        "carousel",
        "cg_carousel",
        "Carousel",
        Content,
        Component,
        "多媒體輪播元件。",
        &["slider"]
    ),
    builtin!(
        "file",
        "File",
        "file",
        "cg_file",
        "File",
        Content,
        Component,
        "檔案下載資訊卡。",
        &["download"]
    ),
    builtin!(
        "quote",
        "Quote",
        "quote",
        "cg_quote",
        "Quote",
        Content,
        Component,
        "引言區塊與出處。",
        &["blockquote"]
    ),
    builtin!(
        "sound",
        "Sound",
        "sound",
        "cg_sound",
        "Sound",
        Content,
        Component,
        "音訊播放器與逐字稿。",
        &["audio"]
    ),
    builtin!(
        "video",
        "Video",
        "video",
        "cg_video",
        "Video",
        Content,
        Component,
        "影片播放器與字幕軌。",
        &["media"]
    ),
    // Overlay
    builtin!(
        "drawer",
        "Drawer",
        "drawer",
        "cg_drawer",
        "Drawer",
        Overlay,
        Component,
        "左右側邊抽屜視窗。",
        &["sheet"]
    ),
    builtin!(
        "modal",
        "Modal",
        "modal",
        "cg_modal",
        "Modal",
        Overlay,
        Component,
        "彈出對話視窗。",
        &["dialog"]
    ),
    builtin!(
        "popover",
        "Popover",
        "popover",
        "cg_popover",
        "Popover",
        Overlay,
        Component,
        "定位浮動內容面板。",
        &["floating"]
    ),
    builtin!(
        "tooltip",
        "Tooltip",
        "tooltip",
        "cg_tooltip",
        "Tooltip",
        Overlay,
        Component,
        "懸停與聚焦提示氣泡。",
        &["hint"]
    ),
    // Structure
    builtin!(
        "schema",
        "Schema",
        "structure",
        "cg_schema",
        "Schema",
        Structure,
        Component,
        "元件群組：entries、actions 或 form（含 CSRF 與方法偽裝）。",
        &["layout", "form", "admin"]
    ),
    builtin!(
        "page",
        "Page",
        "structure",
        "cg_page",
        "Page",
        Structure,
        Component,
        "帶標題的頁面，由多個 Schema 組成。",
        &["layout", "admin"]
    ),
    builtin!(
        "cluster",
        "Cluster",
        "structure",
        "cg_cluster",
        "Cluster",
        Structure,
        Component,
        "多個 Page 共用一組導覽並顯示作用中的頁面。",
        &["layout", "navigation", "admin"]
    ),
    builtin!(
        "field-set",
        "FieldSet",
        "field_set",
        "cg_field_set",
        "FieldSet",
        Structure,
        Component,
        "表單欄位群組容器。",
        &["fieldset"]
    ),
    builtin!(
        "footer",
        "Footer",
        "footer",
        "cg_footer",
        "Footer",
        Structure,
        Component,
        "頁面頁尾區塊。",
        &["layout"]
    ),
    builtin!(
        "header",
        "Header",
        "header",
        "cg_header",
        "Header",
        Structure,
        Component,
        "頁面頁首導覽列。",
        &["layout"]
    ),
    builtin!(
        "hero",
        "Hero",
        "hero",
        "cg_hero",
        "Hero",
        Structure,
        Component,
        "首頁主視覺區塊。",
        &["banner"]
    ),
    // Accessibility
    builtin!(
        "skip-link",
        "SkipLink",
        "skip_link",
        "cg_skip_link",
        "SkipLink",
        Accessibility,
        Component,
        "鍵盤跳至主內容無障礙連結。",
        &["a11y"]
    ),
    builtin!(
        "visually-hidden",
        "VisuallyHidden",
        "visually_hidden",
        "cg_visually_hidden",
        "VisuallyHidden",
        Accessibility,
        Component,
        "僅供螢幕閱讀器讀取的隱藏文字。",
        &["a11y", "sr-only"]
    ),
    // make:component
];

fn custom_components() -> &'static RwLock<BTreeMap<String, ComponentDefinition>> {
    static REGISTRY: OnceLock<RwLock<BTreeMap<String, ComponentDefinition>>> = OnceLock::new();
    REGISTRY.get_or_init(Default::default)
}

/// Registers an application-defined component into the catalog.
///
/// # Panics
///
/// Panics if `definition.id` is not valid kebab-case.
pub fn register(definition: ComponentDefinition) {
    assert!(is_valid_id(&definition.id), "Component id 不合法 [{}]。", definition.id);
    custom_components()
        .write()
        .expect("component catalog")
        .insert(definition.id.clone(), definition);
}

/// Returns every explicitly registered component (built-in + custom).
#[must_use]
pub fn all() -> Vec<ComponentDefinition> {
    let mut out: Vec<ComponentDefinition> = BUILTIN_COMPONENTS
        .iter()
        .map(|spec| ComponentDefinition {
            id: spec.id.to_owned(),
            struct_name: spec.struct_name.to_owned(),
            module: spec.module.to_owned(),
            template_fn: spec.template_fn.to_owned(),
            label: spec.label.to_owned(),
            category: spec.category,
            contract: spec.contract,
            description: spec.description.to_owned(),
            tags: spec.tags.iter().map(|tag| (*tag).to_owned()).collect(),
            package: "cg-component".to_owned(),
            since: spec.since.to_owned(),
        })
        .collect();

    for custom in custom_components().read().expect("component catalog").values() {
        if let Some(slot) = out.iter_mut().find(|existing| existing.id == custom.id) {
            *slot = custom.clone();
        } else {
            out.push(custom.clone());
        }
    }

    out
}

/// Searches components by id, label, struct name, template function, description, or tags.
#[must_use]
pub fn search(query: &str) -> Vec<ComponentDefinition> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return all();
    }
    all()
        .into_iter()
        .filter(|def| {
            def.id.to_ascii_lowercase().contains(&needle)
                || def.label.to_ascii_lowercase().contains(&needle)
                || def.struct_name.to_ascii_lowercase().contains(&needle)
                || def.template_fn.to_ascii_lowercase().contains(&needle)
                || def.description.to_ascii_lowercase().contains(&needle)
                || def.tags.iter().any(|tag| tag.to_ascii_lowercase().contains(&needle))
        })
        .collect()
}

/// Validates a stable kebab-case component id (`^[a-z][a-z0-9]*(?:-[a-z0-9]+)*$`).
#[must_use]
pub fn is_valid_id(id: &str) -> bool {
    let mut segments = id.split('-');
    let Some(first) = segments.next() else {
        return false;
    };
    if !first.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        || !first.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    {
        return false;
    }
    segments.all(|segment| !segment.is_empty() && segment.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit()))
}

/// Validates a SemVer version string (`MAJOR.MINOR.PATCH[-pre][+build]`).
#[must_use]
pub fn is_valid_semver(version: &str) -> bool {
    let core = version
        .split_once('+')
        .map_or(version, |(before, _)| before)
        .split_once('-')
        .map_or_else(|| version.split_once('+').map_or(version, |(b, _)| b), |(b, _)| b);
    let parts: Vec<&str> = core.split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    parts.into_iter().all(|part| {
        !part.is_empty() && part.chars().all(|c| c.is_ascii_digit()) && (part == "0" || !part.starts_with('0'))
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AuditStats {
    pub registered: usize,
    pub discovered: usize,
    pub errors: usize,
    pub warnings: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct AuditReport {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub stats: AuditStats,
}

/// Audits the catalog against the workspace's `crates/cg-component/src` directory.
#[must_use]
pub fn audit(base_path: &Path) -> AuditReport {
    let definitions = all();
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut seen_ids = BTreeSet::new();

    let crate_src = base_path.join("crates/cg-component/src");
    let has_crate_src = crate_src.is_dir();
    let jinja_source = if has_crate_src {
        fs::read_to_string(crate_src.join("jinja.rs")).ok()
    } else {
        None
    };
    let lib_source = if has_crate_src {
        fs::read_to_string(crate_src.join("lib.rs")).ok()
    } else {
        None
    };

    let mut registered_structs = BTreeSet::new();

    for def in &definitions {
        if !seen_ids.insert(def.id.clone()) {
            errors.push(format!("Catalog [{}] 重複註冊。", def.id));
        }
        if !is_valid_id(&def.id) {
            errors.push(format!("Catalog [{}] id 不合法。", def.id));
        }
        if !is_valid_semver(&def.since) {
            errors.push(format!("Catalog [{}] since 不是 SemVer [{}]。", def.id, def.since));
        }
        if def.contract == ComponentContract::Field && def.category != ComponentCategory::Field {
            errors.push(format!("Catalog [{}] 標記為 field 但 category 不是 field。", def.id));
        }
        if def.contract == ComponentContract::Action && def.category != ComponentCategory::Action {
            errors.push(format!("Catalog [{}] 標記為 action 但 category 不是 action。", def.id));
        }

        registered_structs.insert(def.struct_name.clone());

        if def.package == "cg-component" && has_crate_src {
            let source_path = crate_src.join(format!("{}.rs", def.module));
            match fs::read_to_string(&source_path) {
                Ok(source) => {
                    let impl_sig = format!("impl Component for {}", def.struct_name);
                    if !source.contains(&impl_sig) {
                        errors.push(format!(
                            "Catalog [{}] 檔案 crates/cg-component/src/{}.rs 缺少 `{impl_sig}`。",
                            def.id, def.module
                        ));
                    }
                }
                Err(_) => {
                    errors.push(format!(
                        "Catalog [{}] 原始檔不存在：crates/cg-component/src/{}.rs。",
                        def.id, def.module
                    ));
                }
            }

            if let Some(lib) = &lib_source {
                let mod_decl = format!("mod {};", def.module);
                if !lib.contains(&mod_decl) {
                    errors.push(format!(
                        "Catalog [{}] 未在 crates/cg-component/src/lib.rs 宣告 `{mod_decl}`。",
                        def.id
                    ));
                }
            }

            if let Some(jinja) = &jinja_source {
                let fn_decl = format!("add_function(\"{}\"", def.template_fn);
                let cached_decl = format!("cache(environment, \"{}\"", def.template_fn);
                if !jinja.contains(&fn_decl) && !jinja.contains(&cached_decl) {
                    warnings.push(format!(
                        "Catalog [{}] 尚未在 crates/cg-component/src/jinja.rs 註冊樣板函式 `{}`。",
                        def.id, def.template_fn
                    ));
                }
            }
        }
    }

    let discovered = if has_crate_src {
        discover_components(&crate_src)
    } else {
        Vec::new()
    };

    for name in &discovered {
        if !registered_structs.contains(name) {
            errors.push(format!("Top-level Component [{name}] 未註冊到 Catalog。"));
        }
    }

    errors.sort();
    warnings.sort();

    let stats = AuditStats {
        registered: definitions.len(),
        discovered: discovered.len(),
        errors: errors.len(),
        warnings: warnings.len(),
    };

    AuditReport {
        errors,
        warnings,
        stats,
    }
}

fn discover_components(src_dir: &Path) -> Vec<String> {
    let mut found = Vec::new();
    let Ok(entries) = fs::read_dir(src_dir) else {
        return found;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let Ok(contents) = fs::read_to_string(&path) else {
            continue;
        };
        for line in contents.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("impl Component for ") {
                let name: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                    .collect();
                if !name.is_empty() && contents.contains(&format!("pub struct {name}")) {
                    found.push(name);
                }
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ids_and_semver() {
        assert!(is_valid_id("badge"));
        assert!(is_valid_id("metric-card"));
        assert!(!is_valid_id("MetricCard"));
        assert!(!is_valid_id("bad--id"));
        assert!(is_valid_semver("0.1.0"));
        assert!(is_valid_semver("1.2.3-beta.1+exp"));
        assert!(!is_valid_semver("01.0.0"));
        assert!(!is_valid_semver("1.0"));
    }

    #[test]
    fn search_matches_tags_and_names() {
        assert!(search("svg").iter().any(|c| c.id == "icon"));
        assert!(search("cg_button").iter().any(|c| c.id == "button"));
        assert!(search("tag").iter().any(|c| c.id == "badge"));
    }
}
