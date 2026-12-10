---
layout: home

hero:
  name: cg-component
  text: for Laravel Rust
  tagline: The PHP cg-component framework, ported to Rust. Server-rendered HTML that shares the PHP version's CSS and JavaScript runtime unchanged; the server side of render fragments and Linker answers with the same JSON, in Rust.
  actions:
    - theme: brand
      text: Quick Start
      link: /en/quick-start/
    - theme: alt
      text: What is this
      link: /en/intro/

features:
  - icon: 🚀
    title: Quick Start
    details: Running in five minutes. Write your first Linker component and your first render fragment, then build two complete modules in the tutorials.
    link: /en/quick-start/
  - icon: 🧭
    title: Introduction
    details: "Two claims: state doesn't round-trip, and there's no DOM diffing. What it solves, what it deliberately doesn't do, and what the Rust version adds."
    link: /en/intro/
  - icon: 🧠
    title: Core Ideas
    details: The mental model, render objects, client state, declarative bindings, the fragment registry, LinkerComponent and its two modes.
    link: /en/guide/mental-model
  - icon: 🧱
    title: Components
    details: 64 components are Rust structs that write their own HTML, checked against the PHP snapshots. Every component has a page with usage, examples and output.
    link: /en/components/
  - icon: ⚖️
    title: Comparisons
    details: How it differs from the PHP version, Livewire, htmx / Hotwire and SPA + API, and where each one fits.
    link: /en/compare/
  - icon: 🛡️
    title: Security Practices
    details: Trust boundaries, checks on the Rust side, XSS defenses, APP_KEY and cache deployment, and a code review checklist.
    link: /en/security/
  - icon: 🧩
    title: Advanced
    details: dom.repeat, triggers and listeners, action governance, timing, testing, syncing with PHP, commands and the Rust API dictionary.
    link: /en/advanced/
---

::: warning Experimental
cg-component itself is still moving, and Laravel for Rust is still in beta. This is a starter project, not a released package: the API may change and there is no backward-compatibility promise.
:::
