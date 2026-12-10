# Chart

A chart (amCharts / Chart.js) with its data embedded in the HTML.

| Category | Template function | Rust |
|---|---|---|
| Data | `cg_chart` | `cg_component::Chart` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#chart{rust}

## Template usage

```jinja
{{ cg_chart("sales", type="column", title="月營收", category_field="month", series=[{"field": "amount", "label": "營收"}], data=[{"month": "1 月", "amount": 120}, {"month": "2 月", "amount": 180}]) }}
```

Signature:

```text
cg_chart(name, type=, label=, title=, subtitle=, height=, category_field=, date_field=, series=[], data=[], source=, driver=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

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

## Methods

| Method |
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

| Method |
|---|
| `ChartSeries::new(field: impl Into<String>, label: impl Into<String>)` |
| `.chart_type(kind: impl Into<String>)` |
| `.color(color: impl Into<String>)` |
| `.y2()` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
