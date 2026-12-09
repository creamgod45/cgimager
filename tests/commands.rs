//! Feature tests for the `cg-component` package CLI commands registered via `CgServiceProvider`.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use laravel::testing::prelude::*;

struct TempWorkspace {
    root: PathBuf,
}

impl TempWorkspace {
    fn new(label: &str) -> Self {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("cg-cmd-{label}-{nanos}"));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn write(&self, relative: &str, contents: &str) {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, contents).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        fs::read_to_string(self.root.join(relative)).unwrap()
    }

    fn app(&self) -> Application {
        let root = self.root.clone();
        app::testing::configure()
            .with_env("DATABASE_URL", "sqlite::memory:")
            .with_config(move |config, _| {
                config.app.base_path = root.clone();
            })
            .create()
    }
}

impl Drop for TempWorkspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[laravel::test]
async fn linker_list_reports_components_fragments_and_passes_action_parity(app: Application) {
    app.command("linker:list --methods --health --health-user 1")
        .await
        .assert_successful()
        .assert_output_contains("counter")
        .assert_output_contains("greeter")
        .assert_output_contains("increment, reset, setStep")
        .assert_output_contains("ui.toast")
        .assert_output_contains("Cache read/write")
        .assert_output_contains("Atomic lock")
        .assert_error_output_contains("Rust 與 JS 的動作表一對一");
}

#[laravel::test]
async fn linker_list_emits_json_and_guards_health_flags(app: Application) {
    let output = app.command("linker:list --json").await;
    output.assert_successful();
    let parsed: serde_json::Value = serde_json::from_str(output.output()).unwrap();
    assert!(parsed["missing_in_js"].as_array().unwrap().is_empty());
    assert!(parsed["missing_in_rust"].as_array().unwrap().is_empty());
    assert!(parsed["fragments"].as_array().unwrap().iter().any(|v| v == "clock"));

    app.command("linker:list --health-user 1")
        .await
        .assert_failed()
        .assert_error_output_contains("--health");
}

#[laravel::test]
async fn component_list_filters_by_category_and_search(app: Application) {
    app.command("component:list")
        .await
        .assert_successful()
        .assert_output_contains("badge")
        .assert_output_contains("button")
        .assert_output_contains("icon");

    app.command("component:list --category action")
        .await
        .assert_successful()
        .assert_output_contains("button")
        .assert_output_missing("badge");

    let json_out = app.command("component:list --search svg --json").await;
    json_out.assert_successful();
    let list: serde_json::Value = serde_json::from_str(json_out.output()).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 1);
    assert_eq!(list[0]["id"], "icon");

    app.command("component:list --category unknown").await.assert_failed();
}

#[laravel::test]
async fn component_lint_passes_on_the_workspace(app: Application) {
    let output = app.command("component:lint --json").await;
    output.assert_successful();
    let report: serde_json::Value = serde_json::from_str(output.output()).unwrap();
    assert_eq!(report["stats"]["errors"], 0);
    assert_eq!(report["stats"]["warnings"], 0);
    assert_eq!(report["stats"]["registered"], 65);
    assert_eq!(report["stats"]["discovered"], 65);
}

#[laravel::test]
async fn make_linker_scaffolds_and_registers_in_isolated_workspace() {
    let temp = TempWorkspace::new("make-linker");
    temp.write(
        "src/cg/mod.rs",
        "mod counter;\n// make:linker:mod\n\npub use counter::Counter;\n// make:linker:use\n\npub fn register() {\n    cg_component::runtime::linker::register::<Counter>();\n    // make:linker\n}\n",
    );
    let app = temp.app();

    app.command("make:linker Order --dry-run")
        .await
        .assert_successful()
        .assert_output_contains("src/cg/order.rs");
    assert!(!temp.root.join("src/cg/order.rs").exists());

    app.command("make:linker Order --alias purchaseOrder --methods save,delete --stateless")
        .await
        .assert_successful();

    let source = temp.read("src/cg/order.rs");
    assert!(source.contains("pub struct Order;"));
    assert!(source.contains("const ALIAS: &'static str = \"purchaseOrder\";"));
    assert!(source.contains("const MODE: LinkerMode = LinkerMode::Stateless;"));
    assert!(source.contains("const METHODS: &'static [&'static str] = &[\"save\", \"delete\"];"));

    let mod_rs = temp.read("src/cg/mod.rs");
    assert!(mod_rs.contains("mod order;\n// make:linker:mod"));
    assert!(mod_rs.contains("pub use order::Order;\n// make:linker:use"));
    assert!(mod_rs.contains("cg_component::runtime::linker::register::<Order>();\n    // make:linker"));

    // Existing file without --force fails.
    app.command("make:linker Order")
        .await
        .assert_failed()
        .assert_error_output_contains("--force");
}

#[laravel::test]
async fn make_linker_action_updates_rust_and_js_together() {
    let temp = TempWorkspace::new("make-action");
    temp.write(
        "src/cg/actions.rs",
        "use cg_component::runtime::linker::{Action, define_action};\n\npub fn register() {\n    // make:linker-action:register\n}\n\n// make:linker-action\n",
    );
    temp.write(
        "resources/js/cg-linker-actions.js",
        "import { registerLinkerAction } from './cg/runtime.js';\n\n// make:linker-action\n",
    );
    let app = temp.app();

    app.command("make:linker-action BadName target:string")
        .await
        .assert_failed();
    app.command("make:linker-action app.spinner target:badtype")
        .await
        .assert_failed();

    app.command("make:linker-action app.spinner target:string on:bool?")
        .await
        .assert_successful();

    let rust = temp.read("src/cg/actions.rs");
    assert!(rust.contains("define_action(\"app.spinner\", &[(\"target\", \"string\"), (\"on\", \"bool?\")]);"));
    assert!(rust.contains("pub fn app_spinner(target: &str, on: Option<bool>) -> Action"));

    let js = temp.read("resources/js/cg-linker-actions.js");
    assert!(js.contains("registerLinkerAction('app.spinner', (args, context) => {"));
}

#[laravel::test]
async fn make_component_scaffolds_builder_and_registers_catalog() {
    let temp = TempWorkspace::new("make-component");
    temp.write(
        "crates/cg-component/src/lib.rs",
        "mod badge;\n// make:component:mod\npub use badge::Badge;\n// make:component:use\n",
    );
    temp.write(
        "crates/cg-component/src/catalog.rs",
        "const BUILTIN_COMPONENTS: &[BuiltinSpec] = &[\n    // make:component\n];\n",
    );
    let app = temp.app();

    app.command("make:component MetricCard --type field --category content")
        .await
        .assert_failed();

    app.command("make:component MetricCard --category data --label \"Metric Card\"")
        .await
        .assert_successful();

    let source = temp.read("crates/cg-component/src/metric_card.rs");
    assert!(source.contains("pub struct MetricCard"));
    assert!(source.contains("impl Component for MetricCard"));
    assert!(source.contains("cg-metric-card"));

    let lib = temp.read("crates/cg-component/src/lib.rs");
    assert!(lib.contains("mod metric_card;\n// make:component:mod"));
    assert!(lib.contains("pub use metric_card::MetricCard;\n// make:component:use"));

    let catalog = temp.read("crates/cg-component/src/catalog.rs");
    assert!(catalog.contains("id: \"metric-card\""));
    assert!(catalog.contains("category: ComponentCategory::Data"));
}

#[laravel::test]
async fn make_file_drop_plans_a_files_page(app: Application) {
    app.command("make:file-drop Documents --dry-run")
        .await
        .assert_successful()
        .assert_output_contains("src/http/handlers/documents.rs")
        .assert_output_contains("resources/views/documents.html")
        .assert_output_contains("pub mod documents;");
    assert!(!std::path::Path::new("src/http/handlers/documents.rs").exists());
}

#[laravel::test]
async fn make_file_drop_rejects_a_title_that_breaks_the_code(app: Application) {
    app.command(r#"make:file-drop Documents --title "a{b" --dry-run"#)
        .await
        .assert_failed();
}
