# Advanced

Once the basics are familiar, these pages deal with problems real modules run into.

| Topic | What it solves |
|---|---|
| [Table rows and dom.repeat](./table-repeat) | Lists send data, not HTML: put one hidden template row on the page and have Linker clone it with the built-in `dom.repeat` action |
| [Triggers and listeners](./triggers) | Which events trigger calls, debounce, several triggers on one element, confirmation, refetching on reconnect, listening to `cg:*` events |
| [Action governance](./actions) | The action table is a capability list: the Rust and JS tables, three checks, adding custom actions, review |
| [Timing](./timing) | Call queueing, rev and locks, state before pipeline, then/catch/always, the rescan order after rendering |
| [Testing](./testing) | Component parity tests, runtime protocol tests, integration tests for Linker components, in-memory SQLite |
| [Syncing with the PHP project](./sync) | What the sync script copies, when to run it, how to verify afterwards |
| [Commands](./commands) | The `laravel` CLI, cargo, npm, the wiki, and grep audits in place of `linker:list` |
| [Rust API dictionary](./api) | The public types, functions and constants of `cg_component` and `cg_component::runtime` |

Appendix: [Attribute cheat sheet](./reference).

::: info Chapters the PHP version has and this one doesn't
The PHP wiki's "Table" and "Charts (amCharts)" pages correspond to [Table](/en/components/table) and [Chart](/en/components/chart).
:::
