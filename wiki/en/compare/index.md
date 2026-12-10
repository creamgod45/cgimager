# Comparisons

This runtime isn't trying to replace anyone; it makes a few different trade-offs for "server-driven interaction". Read this table before choosing.

::: info The point of view
This describes each framework's **common default usage**. Every framework has extensions or settings that change its behavior; their official documentation is authoritative.
:::

## The whole picture

| | This starter | Livewire | htmx | Hotwire (Turbo + Stimulus) | Leptos / Dioxus (Rust full stack) | SPA + JSON API |
|---|---|---|---|---|---|---|
| Where rendering happens | Server (MiniJinja + Rust builders) | Server (Blade) | Server | Server | SSR + WASM hydration | Client |
| Where interactive state lives | Business state in the server cache (uuid); UI state in client memory | A snapshot round-trips with each request | Mostly in the DOM | Mostly in the DOM / Stimulus | Signals in WASM | A client store |
| How updates happen | Replace a whole `innerHTML`, no diff | Morph (diff) | Swap (morph via extensions) | Frames / Streams replace sections; morph since Turbo 8 | Fine-grained reactivity | Virtual DOM |
| What the browser can call | Only methods in `METHODS` and registered fragment names | A component's public methods | Any URL | Any URL | Server functions | API endpoints |
| What the server can make the browser do | A table of named actions (no eval) | `$this->js()` and similar | Events triggered by response headers | Turbo Stream actions + Stimulus | Decided by the front end | Decided by the front end |
| Error handling | Fixed kinds, one handler in the browser | Validation built in, the rest custom | Custom | Custom | Custom | Custom per module |
| Front-end JS you write | Zero lines per module | Little | Little | Stimulus controllers | Zero (but Rust compiled to WASM) | The whole UI |
| Ecosystem | None (experimental, ported from the PHP project) | Large | Large | Large | Growing | Largest |

## When to choose this

- Admin panels and business systems full of forms and wizards, with a Rust back end.
- You want "the most the browser can do" to be a list you can read in full.
- The team doesn't want to maintain a second front-end framework or compile the UI to WASM.
- You already have screens in the PHP CGWebFramework and want to reuse the same HTML / CSS / JS in a Rust service.

## When not to

- You need a mature ecosystem, packages and community answers → Livewire / Hotwire / htmx.
- Highly interactive, offline, real-time collaboration → an SPA, or a Rust front-end framework like Leptos / Dioxus.
- Content pages, SEO-first → plain server rendering is enough.

## Individual comparisons

- [vs the PHP CGWebFramework](./php): another implementation of the same protocol, and how it differs.
- [vs Livewire](./livewire): the closest rival; the differences are state round trips and exposed surface.
- [vs htmx / Hotwire](./htmx-hotwire): also HTML over the wire; the differences are where state lives and how the server directs the browser.
- [vs SPA + API / Rust front-end frameworks](./spa): a completely different place to render.
