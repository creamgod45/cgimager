# Video

A video player with optional caption tracks.

| Category | Template function | Rust |
|---|---|---|
| Content | `cg_video` | `cg_component::Video` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#video{rust}

## Template usage

```jinja
{{ cg_video("/video/intro.mp4", label="介紹影片", controls=true) }}
```

Signature:

```text
cg_video(src, label=, poster=, controls=, autoplay=, muted=, loop=, plays_inline=, preload=, cross_origin=, width=, height=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<video class="cg-video" data-component="video" aria-label="介紹影片" preload="metadata" controls playsinline>
  <source src="/video/intro.mp4">
  Your browser does not support embedded videos.
</video>
```

## Styling inner layers

This component has a single layer: add Tailwind classes with `class` (`attrs={"class": …}` in templates).

## Methods

| Method |
|---|
| `Video::new(source: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.add_source(source: MediaSource)` |
| `.add_track(track: MediaTrack)` |
| `.poster(poster: impl Into<String>)` |
| `.controls(controls: bool)` |
| `.autoplay(autoplay: bool)` |
| `.muted(muted: bool)` |
| `.should_loop(should_loop: bool)` |
| `.plays_inline(plays_inline: bool)` |
| `.preload(preload: &str)` |
| `.cross_origin(cross_origin: &str)` |
| `.dimensions(width: Option<u32>, height: Option<u32>)` |

The shared `class` / `slot_class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
