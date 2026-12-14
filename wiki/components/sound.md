# Sound

音訊播放器，可附逐字稿。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 內容 | `cg_sound` | `cg_component::Sound` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#sound{rust}

## 樣板用法

```jinja
{{ cg_sound("/audio/guide.mp3", label="導覽語音") }}
```

函式簽名：

```text
cg_sound(src, label=, show_label=, muted=, loop=, preload=, cross_origin=, transcript=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<figure class="cg-sound" data-component="sound">
  <audio class="cg-sound__control" controls aria-label="導覽語音" preload="metadata">
    <source src="/audio/guide.mp3">
    Your browser does not support embedded audio.
  </audio>
</figure>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `label` | `.cg-sound__label` （上方範例沒有輸出這一層） |
| `control` | `<audio class="cg-sound__control">` |
| `transcript` | `.cg-sound__transcript` （上方範例沒有輸出這一層） |
| `transcript-content` | `.cg-sound__transcript-content` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#sound-slots{rust}

```jinja
{{ cg_sound("/audio/guide.mp3", label="導覽語音", slots={"control": "p-4"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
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

| 方法 |
|---|
| `MediaSource::new(source: impl Into<String>, mime_type: Option<&str>)` |

### MediaTrack

| 方法 |
|---|
| `MediaTrack::new(source: impl Into<String>, label: impl Into<String>)` |
| `.kind(kind: impl Into<String>)` |
| `.language(lang: impl Into<String>)` |
| `.default_track(is_default: bool)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
