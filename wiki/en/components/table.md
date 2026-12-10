# Table

A data table with sort links, pagination and an empty state.

| Category | Template function | Rust |
|---|---|---|
| Data | `cg_table` | `cg_component::Table` |

## Rust usage

<<< @/../crates/cg-component/tests/wiki_examples.rs#table{rust}

## Template usage

```jinja
{{ cg_table(columns=[{"key": "id", "label": "ID"}, {"key": "name", "label": "姓名"}], rows=[{"key": "1", "id": 1, "name": "王小明"}], striped=true) }}
```

Signature:

```text
cg_table(columns=[], rows=[], caption=, label=, empty=, striped=, hoverable=, compact=, sticky_header=, attrs={})
```

For escaping, `attrs` and strict parameters, see [Template functions & attributes](./templates).

## Output

This is the actual output of the Rust example above (indented for reading; the real output has no line breaks).

```html
<div class="cg-table-shell" data-component="table" data-table-id="cg-table-b62957d6f4" data-table-layout="standard" data-table-order-name="order" data-table-columns-name="columns">
  <span class="cg-visually-hidden" aria-live="polite" data-table-live>
  </span>
  <div class="cg-table-scroll">
    <table class="cg-table cg-table--striped cg-table--hoverable">
      <caption class="cg-visually-hidden">資料表</caption>
      <thead>
        <tr>
          <th scope="col" class="cg-table__heading cg-table-cell--start" data-column="id">ID</th>
          <th scope="col" class="cg-table__heading cg-table-cell--start" data-column="name">姓名</th>
        </tr>
      </thead>
      <tbody>
        <tr class="cg-table__row" data-row-key="1">
          <td class="cg-table__cell cg-table-cell--start" data-column="id" data-label="ID">1</td>
          <td class="cg-table__cell cg-table-cell--start" data-column="name" data-label="姓名">王小明</td>
        </tr>
      </tbody>
    </table>
  </div>
</div>
```

## Methods

| Method |
|---|
| `Table::new()` |
| `.columns(columns: impl IntoIterator<Item = TableColumn>)` |
| `.push_column(column: TableColumn)` |
| `.rows(rows: impl IntoIterator<Item = TableRow>)` |
| `.push_row(row: TableRow)` |
| `.caption(caption: impl Into<Content>)` |
| `.label(label: impl Into<String>)` |
| `.empty_state(content: impl Into<Content>)` |
| `.striped(striped: bool)` |
| `.hoverable(hoverable: bool)` |
| `.compact(compact: bool)` |
| `.sticky_header(sticky: bool)` |
| `.sticky_footer(sticky: bool)` |
| `.max_height(height: &str)` |
| `.stack_on(breakpoint: &str)` |
| `.pagination(pagination: Pagination)` |
| `.id(id: impl Into<String>)` |

### TableColumn

| Method |
|---|
| `TableColumn::new(key: impl Into<String>, label: impl Into<String>)` |
| `.align(align: &str)` |
| `.wrap(wrap: bool)` |
| `.sortable(url: impl Into<String>, direction: Option<&str>)` |

### TableRow

| Method |
|---|
| `TableRow::new(key: impl Into<String>)` |
| `.cell(column: impl Into<String>, value: impl Into<Content>)` |
| `.cell_component(column: impl Into<String>, component: impl Component)` |

The shared `class` / `attribute` / `attributes` are covered in [Template functions & attributes](./templates).
