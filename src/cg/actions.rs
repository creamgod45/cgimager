//! Application-defined Linker actions (paired 1-to-1 with `resources/js/cg-linker-actions.js`).
//!
//! Run `laravel make:linker-action <namespace.action> [key:type...]` to scaffold both sides,
//! then verify parity with `laravel linker:list`.

#[allow(unused_imports)]
use cg_component::runtime::linker::{Action, define_action};

/// Registers custom Linker action parameter specs so [`Action::new`] validates them on the server.
pub fn register() {
    // make:linker-action:register
}

// make:linker-action
