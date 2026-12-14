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
    actions::register();
    cg_component::runtime::render::register(clock::NAME, clock::render);
    cg_component::runtime::render::register(dashboard::FILES_FRAGMENT, dashboard::article_files);
    cg_component::runtime::render::register(dashboard::RECENT_FILES_FRAGMENT, dashboard::recent_files);
    cg_component::runtime::linker::register::<Counter>();
    cg_component::runtime::linker::register::<Greeter>();
    cg_component::runtime::linker::register::<Dashboard>();
    // make:linker
}
