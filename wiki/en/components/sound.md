# Sound

An audio player with an optional transcript.

| Category | Template function | Rust |
|---|---|---|
| Content | `cg_sound` | `cg_component::Sound` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#sound{rust}

## Template usage

```jinja
{{ cg_sound("/audio/guide.mp3", label="導覽語音") }}
```

Signature:

```text
cg_sound(src, label=, show_label=, muted=, loop=, preload=, cross_origin=, transcript=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<figure class="cg-sound" data-component="sound">
  <audio class="cg-sound__control" controls aria-label="導覽語音" preload="metadata">
    <source src="/audio/guide.mp3">
    Your browser does not support embedded audio.
  </audio>
</figure>
```

## Methods

| Method |
|---|
| `Sound::new(source: impl Into<String>)` |
| `.label(label: impl Into<String>)` |
| `.add_source(source: MediaSource)` |
| `.add_track(track: MediaTrack)` |
| `.transcript(content: impl Into<Content>, label: Option<&str>, open: bool)` |
| `.show_label(show: bool)` |
| `.muted(muted: bool)` |
| `.should_loop(should_loop: bool)` |
| `.preload(preload: &str)` |
| `.cross_origin(cross_origin: &str)` |

### MediaSource

| Method |
|---|
| `MediaSource::new(source: impl Into<String>, mime_type: Option<&str>)` |

### MediaTrack

| Method |
|---|
| `MediaTrack::new(source: impl Into<String>, label: impl Into<String>)` |
| `.kind(kind: impl Into<String>)` |
| `.language(lang: impl Into<String>)` |
| `.default_track(is_default: bool)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
