use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("articles", |table| {
            table.id();
            table.foreign_id("user_id"); // 作者，關聯 users.id
            table.text("body");                             // 長文字
            table.string("permission").default("public");     // public / private / limited_access
            table.string("slug").unique();                     // 唯一索引
            table.boolean("is_published").default(false);
            table.timestamp("published_at").nullable();        // 可為 NULL
            table.timestamps();
            table.index(["user_id", "published_at"]);          // 複合索引
        })
        .await
}
