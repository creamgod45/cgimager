# Chart

圖表（amCharts／Chart.js），資料直接內嵌在 HTML。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 資料呈現 | `cg_chart` | `cg_component::Chart` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#chart{rust}

## 樣板用法

```jinja
{{ cg_chart("sales", type="column", title="月營收", category_field="month", series=[{"field": "amount", "label": "營收"}], data=[{"month": "1 月", "amount": 120}, {"month": "2 月", "amount": 180}]) }}
```

函式簽名：

```text
cg_chart(name, type=, label=, title=, subtitle=, height=, category_field=, date_field=, series=[], data=[], source=, driver=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

```html
<section class="cg-chart cg-chart--column" id="cg-chart-sales" data-component="chart" data-chart="{&quot;type&quot;:&quot;column&quot;,&quot;theme&quot;:&quot;animated&quot;,&quot;cursor&quot;:&quot;cross&quot;,&quot;legend&quot;:true,&quot;series&quot;:[{&quot;field&quot;:&quot;amount&quot;,&quot;label&quot;:&quot;營收&quot;}],&quot;categoryField&quot;:&quot;month&quot;}" role="figure" aria-label="圖表" style="--cg-chart-height: 420px;">
  <header class="cg-chart__header">
    <h3 class="cg-chart__title">月營收</h3>
  </header>
  <div class="cg-chart__stage">
    <div class="cg-chart__canvas" data-chart-canvas>
    </div>
    <div class="cg-chart__empty" data-chart-empty role="status" hidden>
      <strong>目前沒有可顯示的資料</strong>
    </div>
  </div>
  <div class="cg-chart__status" data-chart-status role="status" hidden>
  </div>
  <script type="application/json" data-chart-data>[{"month":"1 月","amount":120},{"month":"2 月","amount":180}]</script>
</section>
```

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `header` | `<header class="cg-chart__header">` |
| `title` | `<h3 class="cg-chart__title">` |
| `subtitle` | `.cg-chart__subtitle` （上方範例沒有輸出這一層） |
| `toolbar` | `.cg-chart__toolbar` （上方範例沒有輸出這一層） |
| `group` | `.cg-chart__group` （上方範例沒有輸出這一層） |
| `button` | `.cg-chart__button` （上方範例沒有輸出這一層） |
| `menu` | `.cg-chart__menu` （上方範例沒有輸出這一層） |
| `menu-list` | `.cg-chart__menu-list` （上方範例沒有輸出這一層） |
| `menu-item` | `.cg-chart__menu-item` （上方範例沒有輸出這一層） |
| `stage` | `<div class="cg-chart__stage">` |
| `canvas` | `<div class="cg-chart__canvas">` |
| `empty` | `<div class="cg-chart__empty">` |
| `status` | `<div class="cg-chart__status">` |

<<< @/../crates/cg-component/tests/wiki_examples.rs#chart-slots{rust}

```jinja
{{ cg_chart("sales", type="column", title="月營收", category_field="month", series=[{"field": "amount", "label": "營收"}], data=[{"month": "1 月", "amount": 120}, {"month": "2 月", "amount": 180}], slots={"header": "p-4", "title": "text-lg font-semibold"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
|---|
| `Chart::new(name: impl Into<String>)` |
| `.chart_type(kind: &str)` |
| `.line()` |
| `.bar()` |
| `.column()` |
| `.pie()` |
| `.donut()` |
| `.label(label: impl Into<String>)` |
| `.title(title: impl Into<String>)` |
| `.subtitle(subtitle: impl Into<String>)` |
| `.height(height: impl Into<String>)` |
| `.category_field(field: impl Into<String>)` |
| `.date_field(field: impl Into<String>)` |
| `.series(series: impl IntoIterator<Item = ChartSeries>)` |
| `.push_series(s: ChartSeries)` |
| `.data(rows: impl IntoIterator<Item = Value>)` |
| `.source(method: impl Into<String>)` |
| `.driver(driver: impl Into<String>)` |
| `.exportable(formats: impl IntoIterator<Item = impl Into<String>>)` |

### ChartSeries

| 方法 |
|---|
| `ChartSeries::new(field: impl Into<String>, label: impl Into<String>)` |
| `.chart_type(kind: impl Into<String>)` |
| `.color(color: impl Into<String>)` |
| `.y2()` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
