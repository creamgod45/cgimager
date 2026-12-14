# Video

影片播放器，可附字幕軌。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 內容 | `cg_video` | `cg_component::Video` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#video{rust}

## 樣板用法

```jinja
{{ cg_video("/video/intro.mp4", label="介紹影片", controls=true) }}
```

函式簽名：

```text
cg_video(src, label=, poster=, controls=, autoplay=, muted=, loop=, plays_inline=, preload=, cross_origin=, width=, height=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<video class="cg-video" data-component="video" aria-label="介紹影片" preload="metadata" controls playsinline>
  <source src="/video/intro.mp4">
  Your browser does not support embedded videos.
</video>
```

## 調整內層樣式

這個元件只有一層，用 `class`（樣板用 `attrs={"class": …}`）加 Tailwind class 即可。

## 可用方法

| 方法 |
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

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
