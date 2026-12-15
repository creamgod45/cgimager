use std::io::{Cursor, Write};

use app::cg::Dashboard;
use app::jobs::{IndexFileFulltext, SEARCH_QUEUE, SyncArticleFulltext, SyncFileFulltext};
use app::models::{Article, FileFulltext, Permission, User};
use cg_component::file_drop::StoredFile;
use cg_component::runtime::linker::{Args, LinkerComponent, LinkerContext};
use laravel::http::client;
use laravel::model::create;
use laravel::queue;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

async fn user(email: &str) -> laravel::Result<User> {
    create!(User {
        name: "Taylor",
        email: email,
        password: "secret"
    })
    .await
}

async fn store_file(
    owner: &User,
    name: &str,
    extension: &str,
    mime_type: &str,
    file_type: &str,
    bytes: &[u8],
) -> laravel::Result<StoredFile> {
    let path = format!("filedrop/{name}");
    storage::disk("public")?.put(&path, bytes.to_vec()).await?;
    create!(StoredFile {
        r#type: file_type,
        disk: "public",
        path: path,
        filename: name,
        extension: extension,
        store_name: name,
        original_name: name,
        size: bytes.len().to_string(),
        mime_type: mime_type,
        user_id: owner.id,
    })
    .await
}

fn build_zip(entries: &[(&str, &str)]) -> Vec<u8> {
    let mut buffer = Cursor::new(Vec::new());
    let mut zip = ZipWriter::new(&mut buffer);
    let options = SimpleFileOptions::default();
    for (name, content) in entries {
        zip.start_file(*name, options).expect("start zip entry");
        zip.write_all(content.as_bytes()).expect("write zip entry");
    }
    zip.finish().expect("finish zip");
    buffer.into_inner()
}

fn sample_docx() -> Vec<u8> {
    build_zip(&[(
        "word/document.xml",
        r#"<?xml version="1.0" encoding="UTF-8"?>
        <w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
            <w:body>
                <w:p><w:r><w:t>專案需求規格書</w:t></w:r></w:p>
                <w:p><w:r><w:t>支援繁體中文 &amp; Word 全文索引</w:t></w:r></w:p>
            </w:body>
        </w:document>"#,
    )])
}

fn sample_pptx() -> Vec<u8> {
    build_zip(&[
        (
            "ppt/slides/slide2.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
                <p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>第二頁結論投影片</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld>
            </p:sld>"#,
        ),
        (
            "ppt/slides/slide1.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
                <p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>第一頁架構簡報</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld>
            </p:sld>"#,
        ),
    ])
}

fn sample_xlsx() -> Vec<u8> {
    build_zip(&[
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
                <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
                <Default Extension="xml" ContentType="application/xml"/>
                <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
                <Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
            </Types>"#,
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
                <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
            </Relationships>"#,
        ),
        (
            "xl/workbook.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
                <sheets><sheet name="季度報表" sheetId="1" r:id="rId1"/></sheets>
            </workbook>"#,
        ),
        (
            "xl/_rels/workbook.xml.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
                <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
            </Relationships>"#,
        ),
        (
            "xl/worksheets/sheet1.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?>
            <worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
                <sheetData>
                    <row r="1">
                        <c r="A1" t="inlineStr"><is><t>項目</t></is></c>
                        <c r="B1" t="inlineStr"><is><t>預算</t></is></c>
                    </row>
                    <row r="2">
                        <c r="A2" t="inlineStr"><is><t>資料庫升級</t></is></c>
                        <c r="B2"><v>42000</v></c>
                    </row>
                </sheetData>
            </worksheet>"#,
        ),
    ])
}

#[laravel::test]
async fn sync_extracts_text_docx_pptx_xlsx_pdf_images_and_skips_video(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let http = client::fake()
        .with(
            "*/process_file",
            json!({
                "markdown": "# 年度白皮書\n\n透過 MarkItDown 解析的 PDF 內容"
            }),
        )
        .with(
            "*/chat/completions",
            json!({
                "choices": [{
                    "message": {
                        "content": "<|ref|>title<|/ref|><|det|>[[10,10,300,60]]<|/det|>\n# 發票明細\n<|ref|>text<|/ref|><|det|>[[10,70,400,140]]<|/det|>\nDeepSeek OCR 辨識圖片文字"
                    }
                }]
            }),
        );
    let owner = user("taylor@laravel.com").await?;

    let txt = store_file(
        &owner,
        "notes.txt",
        "txt",
        "text/plain",
        "document",
        "純文字搜尋筆記".as_bytes(),
    )
    .await?;
    let docx = store_file(
        &owner,
        "spec.docx",
        "docx",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "document",
        &sample_docx(),
    )
    .await?;
    let pptx = store_file(
        &owner,
        "deck.pptx",
        "pptx",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "document",
        &sample_pptx(),
    )
    .await?;
    let xlsx = store_file(
        &owner,
        "budget.xlsx",
        "xlsx",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "document",
        &sample_xlsx(),
    )
    .await?;
    let pdf = store_file(
        &owner,
        "whitepaper.pdf",
        "pdf",
        "application/pdf",
        "document",
        b"%PDF-1.4 fake",
    )
    .await?;
    let image = store_file(&owner, "photo.png", "png", "image/png", "image", b"png-bytes").await?;
    let video = store_file(&owner, "clip.mp4", "mp4", "video/mp4", "video", b"mp4-bytes").await?;

    app.job(SyncFileFulltext).await.assert_succeeded();
    let recorded = http.recorded();
    assert_eq!(
        recorded
            .iter()
            .filter(|(req, _)| req.url().ends_with("/process_file"))
            .count(),
        1
    );
    assert_eq!(
        recorded
            .iter()
            .filter(|(req, _)| req.url().ends_with("/chat/completions"))
            .count(),
        1
    );

    let txt_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(txt.id))
        .first()
        .await?
        .expect("txt indexed");
    assert_eq!(txt_row.extractor, "plain_text");
    assert_eq!(txt_row.status, "indexed");
    assert_eq!(txt_row.content, "純文字搜尋筆記");

    let docx_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(docx.id))
        .first()
        .await?
        .expect("docx indexed");
    assert_eq!(docx_row.extractor, "docx");
    assert!(docx_row.content.contains("專案需求規格書"), "{}", docx_row.content);
    assert!(
        docx_row.content.contains("支援繁體中文 & Word 全文索引"),
        "{}",
        docx_row.content
    );

    let pptx_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(pptx.id))
        .first()
        .await?
        .expect("pptx indexed");
    assert_eq!(pptx_row.extractor, "pptx");
    let first_pos = pptx_row.content.find("第一頁架構簡報").expect("slide 1");
    let second_pos = pptx_row.content.find("第二頁結論投影片").expect("slide 2");
    assert!(first_pos < second_pos, "slides ordered numerically");

    let xlsx_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(xlsx.id))
        .first()
        .await?
        .expect("xlsx indexed");
    assert_eq!(xlsx_row.extractor, "excel");
    assert!(xlsx_row.content.contains("季度報表"), "{}", xlsx_row.content);
    assert!(xlsx_row.content.contains("資料庫升級"), "{}", xlsx_row.content);
    assert!(xlsx_row.content.contains("42000"), "{}", xlsx_row.content);

    let pdf_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(pdf.id))
        .first()
        .await?
        .expect("pdf indexed");
    assert_eq!(pdf_row.extractor, "markitdown");
    assert_eq!(pdf_row.content_format, "markdown");
    assert_eq!(pdf_row.status, "indexed");
    assert!(pdf_row.content.contains("# 年度白皮書"), "{}", pdf_row.content);

    let image_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(image.id))
        .first()
        .await?
        .expect("image indexed via ocr");
    assert_eq!(image_row.extractor, "ocr");
    assert_eq!(image_row.content_format, "markdown");
    assert_eq!(image_row.status, "indexed");
    assert!(image_row.content.contains("# 發票明細"), "{}", image_row.content);
    assert!(
        image_row.content.contains("DeepSeek OCR 辨識圖片文字"),
        "{}",
        image_row.content
    );
    assert!(
        !image_row.content.contains("<|det|>"),
        "grounding tags should be stripped: {}",
        image_row.content
    );

    let video_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(video.id))
        .first()
        .await?
        .expect("video recorded as skipped");
    assert_eq!(video_row.extractor, "unsupported");
    assert_eq!(video_row.status, "skipped");

    let queue = queue::fake();
    app.job(SyncFileFulltext).await.assert_succeeded();
    queue.assert_not_pushed::<IndexFileFulltext>();

    Ok(())
}

#[laravel::test]
async fn markitdown_failure_records_failed_status_without_blocking_other_files(
    app: Application,
) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let _http = client::fake().with(
        "*/process_file",
        client::response().status(503).body("service unavailable"),
    );
    let owner = user("taylor@laravel.com").await?;

    let pdf = store_file(&owner, "broken.pdf", "pdf", "application/pdf", "document", b"%PDF").await?;
    let txt = store_file(&owner, "ok.txt", "txt", "text/plain", "document", "正常文字".as_bytes()).await?;

    app.job(IndexFileFulltext {
        file_ids: vec![pdf.id, txt.id],
    })
    .await
    .assert_succeeded();

    let pdf_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(pdf.id))
        .first()
        .await?
        .expect("failed pdf row");
    assert_eq!(pdf_row.status, "failed");
    assert!(pdf_row.error.as_deref().is_some_and(|err| err.contains("503")));

    let txt_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(txt.id))
        .first()
        .await?
        .expect("healthy txt row");
    assert_eq!(txt_row.status, "indexed");
    assert_eq!(txt_row.content, "正常文字");

    Ok(())
}

#[laravel::test]
async fn ocr_failure_records_failed_status_without_blocking_other_files(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let _http = client::fake().with(
        "*/chat/completions",
        client::response().status(503).body("ocr server unavailable"),
    );
    let owner = user("taylor@laravel.com").await?;

    let image = store_file(&owner, "scan.jpg", "jpg", "image/jpeg", "image", b"jpg-bytes").await?;
    let txt = store_file(&owner, "ok.txt", "txt", "text/plain", "document", "正常文字".as_bytes()).await?;

    app.job(IndexFileFulltext {
        file_ids: vec![image.id, txt.id],
    })
    .await
    .assert_succeeded();

    let image_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(image.id))
        .first()
        .await?
        .expect("failed ocr row");
    assert_eq!(image_row.extractor, "ocr");
    assert_eq!(image_row.status, "failed");
    assert!(image_row.error.as_deref().is_some_and(|err| err.contains("503")));

    let txt_row = FileFulltext::query()
        .filter(FileFulltext::file_id.eq(txt.id))
        .first()
        .await?
        .expect("healthy txt row");
    assert_eq!(txt_row.status, "indexed");

    Ok(())
}

#[laravel::test]
async fn dashboard_search_matches_articles_by_ocr_image_fulltext(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let http = client::fake().with(
        "*/chat/completions",
        json!({
            "choices": [{
                "message": {
                    "content": "# 會議白板\n\n星際通訊協定架構圖"
                }
            }]
        }),
    );
    let owner = user("taylor@laravel.com").await?;

    let image = store_file(&owner, "whiteboard.png", "png", "image/png", "image", b"png-bytes").await?;
    let post = create!(Article {
        user_id: owner.id,
        body: "今天討論的截圖",
        permission: Permission::Public,
        slug: "whiteboard-note",
        is_published: true,
        published_at: Some(laravel::now()),
    })
    .await?;
    post.files().attach(&[image]).await?;

    app.job(SyncArticleFulltext).await.assert_succeeded();
    app.job(SyncFileFulltext).await.assert_succeeded();

    http.assert_sent(|req| {
        req.url().ends_with("/chat/completions")
            && req.data()["messages"][0]["content"][0]["image_url"]["url"]
                .as_str()
                .is_some_and(|url| url.starts_with("data:image/png;base64,"))
    });

    let context = LinkerContext {
        user: owner.id.to_string(),
        alias: Dashboard::ALIAS,
        instance: None,
        referer: Some("/dashboard/home".into()),
        locale: None,
    };
    let Value::Object(args) = json!({ "q": "星際通訊協定", "status": "", "from": "" }) else {
        unreachable!();
    };
    let args: Args = args;
    let reply = Value::Object(Dashboard.call(&context, "searchArticles", args).await?.to_json());

    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["data"]["searchTotal"], 1, "{reply}");
    assert_eq!(reply["pipeline"][0]["args"]["items"]["data"][0]["id"], post.id);

    Ok(())
}

#[laravel::test]
async fn dashboard_search_matches_articles_by_attached_file_fulltext(app: Application) -> laravel::Result<()> {
    let _disk = storage::fake("public")?;
    let _http = client::fake().with(
        "*/process_file",
        json!({
            "markdown": "# 財報摘要\n\n量子加密演算法研究報告"
        }),
    );
    let owner = user("taylor@laravel.com").await?;

    let pdf = store_file(&owner, "report.pdf", "pdf", "application/pdf", "document", b"%PDF-1.4").await?;
    let post = create!(Article {
        user_id: owner.id,
        body: "請查閱附件報告",
        permission: Permission::Public,
        slug: "attachment-report",
        is_published: true,
        published_at: Some(laravel::now()),
    })
    .await?;
    post.files().attach(&[pdf]).await?;

    app.job(SyncArticleFulltext).await.assert_succeeded();
    app.job(SyncFileFulltext).await.assert_succeeded();

    let context = LinkerContext {
        user: owner.id.to_string(),
        alias: Dashboard::ALIAS,
        instance: None,
        referer: Some("/dashboard/home".into()),
        locale: None,
    };
    let Value::Object(args) = json!({ "q": "量子加密", "status": "", "from": "" }) else {
        unreachable!();
    };
    let args: Args = args;
    let reply = Value::Object(Dashboard.call(&context, "searchArticles", args).await?.to_json());

    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["data"]["searchTotal"], 1, "{reply}");
    assert_eq!(reply["pipeline"][0]["args"]["items"]["data"][0]["id"], post.id);

    let queue = queue::fake();
    let other_txt = store_file(&owner, "new.txt", "txt", "text/plain", "document", b"hello").await?;
    app.job(SyncFileFulltext).await.assert_succeeded();
    queue.assert_pushed_times::<IndexFileFulltext>(1);
    queue.assert_pushed_where::<IndexFileFulltext>(|job| {
        job.queue() == SEARCH_QUEUE && job.article_ids_match(&[other_txt.id])
    });

    Ok(())
}

trait FileIdsCheck {
    fn article_ids_match(&self, expected: &[i64]) -> bool;
}

impl FileIdsCheck for IndexFileFulltext {
    fn article_ids_match(&self, expected: &[i64]) -> bool {
        self.file_ids == expected
    }
}
