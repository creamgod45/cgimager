# Table

資料表，支援排序連結、分頁與空狀態。

| 分類 | 樣板函式 | Rust |
|---|---|---|
| 資料呈現 | `cg_table` | `cg_component::Table` |

## Rust 用法

<<< @/../crates/cg-component/tests/wiki_examples.rs#table{rust}

## 樣板用法

```jinja
{{ cg_table(columns=[{"key": "id", "label": "ID"}, {"key": "name", "label": "姓名"}], rows=[{"key": "1", "id": 1, "name": "王小明"}], striped=true) }}
```

函式簽名：

```text
cg_table(columns=[], rows=[], caption=, label=, empty=, striped=, hoverable=, compact=, sticky_header=, attrs={})
```

關於樣板的跳脫、`attrs` 與嚴格參數，見[樣板函式與屬性](./templates)。

## 輸出

以下是上面 Rust 範例的實際輸出（為了好讀加了縮排，實際輸出沒有換行）。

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

## 調整內層樣式

`class`（樣板用 `attrs={"class": …}`）只加在根元素。要調整內層，用 `slot_class(插入點, class)`，樣板用 `slots={插入點: class}`，把 Tailwind class 加到下列元素上。沒有設定時，輸出跟 PHP 版完全相同。

| 插入點 | 加在 |
|---|---|
| `table` | `<table class="cg-table">` |
| `row` | `<tr class="cg-table__row">` |
| `heading` | `<th class="cg-table__heading">` |
| `sort` | `.cg-table__sort` （上方範例沒有輸出這一層） |
| `cell` | `<td class="cg-table__cell">` |
| `empty` | `.cg-table__empty` （上方範例沒有輸出這一層） |

<<< @/../crates/cg-component/tests/wiki_examples.rs#table-slots{rust}

```jinja
{{ cg_table(columns=[{"key": "id", "label": "ID"}, {"key": "name", "label": "姓名"}], rows=[{"key": "1", "id": 1, "name": "王小明"}], striped=true, slots={"table": "p-4", "row": "gap-3"}) }}
```

運作方式與注意事項見[樣板函式與屬性](./templates#調整內層樣式)。

## 可用方法

| 方法 |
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

| 方法 |
|---|
| `TableColumn::new(key: impl Into<String>, label: impl Into<String>)` |
| `.align(align: &str)` |
| `.wrap(wrap: bool)` |
| `.sortable(url: impl Into<String>, direction: Option<&str>)` |

### TableRow

| 方法 |
|---|
| `TableRow::new(key: impl Into<String>)` |
| `.cell(column: impl Into<String>, value: impl Into<Content>)` |
| `.cell_component(column: impl Into<String>, component: impl Component)` |

共用的 `class` / `slot_class` / `attribute` / `attributes` 見[樣板函式與屬性](./templates)。
