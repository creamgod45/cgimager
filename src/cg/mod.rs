//! The application's render fragments, Linker components, and custom Linker actions.
//! [`register`] runs once at startup.

pub mod actions;
mod clock;
mod counter;
pub mod dashboard;
mod greeter;
// make:linker:mod

pub use counter::Counter;
pub use dashboard::Dashboard;
pub use greeter::Greeter;
// make:linker:use

/// Registers every render fragment, Linker component, and custom Linker action:
/// only registered names can be called.
pub fn register() {
    register_icons();
    actions::register();
    cg_component::runtime::render::register(clock::NAME, clock::render);
    cg_component::runtime::render::register(dashboard::FILES_FRAGMENT, dashboard::article_files);
    cg_component::runtime::render::register(dashboard::RECENT_FILES_FRAGMENT, dashboard::recent_files);
    cg_component::runtime::render::register(dashboard::ARTICLE_PAGE_FRAGMENT, dashboard::article_page);
    cg_component::runtime::render::register(dashboard::CLUSTER_PAGE_FRAGMENT, dashboard::cluster_page);
    cg_component::runtime::linker::register::<Counter>();
    cg_component::runtime::linker::register::<Greeter>();
    cg_component::runtime::linker::register::<Dashboard>();
    // make:linker
}

fn register_icons() {
    cg_component::IconDefinition::register(
        "delete",
        &[
            "M3 6h18",
            "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6",
            "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2",
            "M10 11v6",
            "M14 11v6",
        ],
        "0 0 24 24",
    )
    .expect("delete icon definition");
}
