//! Exercise a signed APK through the knowledge directory, page attachments and DocumentsUI.
use super::{capture, cmd, create_page, directory, dump, elements, find, installed_version, tap, Node, ACTIVITY, PACKAGE};
use std::{fs, path::{Path, PathBuf}, process::Command, thread::sleep, time::{Duration, Instant}};

const INPUT: &str = "tenrate_word_fixture.docx";
const EXPORT: &str = "Word_编辑副本.docx";
const PDF: &str = "Word_正文.pdf";
const TITLE: &str = "2894061935";
const APPEND: &str = "7062108";
const ATTACHMENT_PAGE: &str = "6147082539";
const IMAGE_PART: &str = "word/media/fixture.png";
const IMAGE_PNG: &[u8] = &[
    137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13,
    73, 72, 68, 82, 0, 0, 0, 32, 0, 0, 0, 16,
    8, 2, 0, 0, 0, 248, 98, 234, 14, 0, 0, 0,
    34, 73, 68, 65, 84, 120, 156, 99, 184, 172, 160, 79,
    18, 226, 91, 24, 67, 18, 98, 24, 181, 96, 212, 130,
    81, 11, 70, 45, 24, 181, 96, 40, 88, 0, 0, 79,
    37, 45, 31, 161, 117, 70, 168, 0, 0, 0, 0, 73,
    69, 78, 68, 174, 66, 96, 130,
];
const PAGE_TWO: &str = "第二页日本語 Page742";
const DRAWING: &str = r#"<w:p><w:r><w:drawing><wp:inline><wp:extent cx="1524000" cy="762000"/><wp:docPr id="1" name="Fixture image"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="1" name="fixture.png"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="rId2"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="1524000" cy="762000"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"#;
const WORD_NS: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

fn wait_for(description: &str, mut lookup: impl FnMut() -> Result<Option<Node>, String>) -> Result<Node, String> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(25) {
        if let Some(node) = lookup()? { return Ok(node); }
        sleep(Duration::from_millis(400));
    }
    let ui = elements(&dump()?);
    let targets: Vec<_> = ui.iter().filter(|node| node.resource_id.contains("word_"))
        .map(|node| node.resource_id.as_str()).take(24).collect();
    let webviews = ui.iter().filter(|node| node.class_name == "android.webkit.WebView").count();
    Err(format!("Word acceptance could not find {description}; WebViews={webviews}, Word controls={targets:?}"))
}

fn exact_visible_label(xml: &str, package: &str, label: &str) -> Option<Node> {
    elements(xml).into_iter().find(|node| node.package == package &&
        (node.label == label || node.description == label) &&
        node.bounds[2] > node.bounds[0] && node.bounds[3] > node.bounds[1])
}

fn expect_heading(evidence: &Path, step: &str, heading: &str) -> Result<(), String> {
    let description = format!("exact heading {heading:?} at {step}");
    let receipt = wait_for(&description, || Ok(exact_visible_label(&dump()?, PACKAGE, heading)));
    if receipt.is_err() {
        let name = format!("missing_heading_{step}");
        capture(evidence, &name);
        if let Ok(xml) = fs::read_to_string(evidence.join(format!("{name}.xml"))) {
            // This isolated fixture has numeric headings. Keep the class, package
            // and short observed value in the job log even if artifacts expire.
            for n in elements(&xml).iter().filter(|n| n.class_name == "android.webkit.WebView"
                || n.label.contains(TITLE) || n.description.contains(TITLE)).take(12) {
                println!("Word {step} observed {} {} {:?} text={:?} description={:?}",
                    n.package, n.class_name, n.bounds, n.label.chars().take(96).collect::<String>(),
                    n.description.chars().take(96).collect::<String>());
            }
        }
    }
    receipt.map(|_| println!("Word {step} exact heading {heading:?}"))
}

fn word_target(id: &str) -> Result<Node, String> {
    wait_for(id, || {
        Ok(elements(&dump()?).into_iter().find(|node| {
            let id_matches = node.resource_id.rsplit('/').next() == Some(id);
            id_matches && node.enabled && node.bounds[2] > node.bounds[0] && node.bounds[3] > node.bounds[1]
        }))
    })
}

fn tap_target(id: &str) -> Result<(), String> {
    tap(&word_target(id)?)
}

pub(super) fn host(command: &mut Command) -> Result<Vec<u8>, String> {
    let result = command.output().map_err(|e| format!("{command:?}: {e}"))?;
    if !result.status.success() {
        return Err(format!("{command:?}: {}", String::from_utf8_lossy(&result.stderr)));
    }
    Ok(result.stdout)
}

fn make_fixture(evidence: &Path) -> Result<PathBuf, String> {
    let root = evidence.join("fixture");
    fs::create_dir_all(root.join("word/_rels")).map_err(|e| e.to_string())?;
    fs::create_dir_all(root.join("_rels")).map_err(|e| e.to_string())?;
    let body = (1..=96).map(|i| format!("<w:p><w:r><w:t>History sample {i:03}</w:t></w:r></w:p>")).collect::<String>();
    fs::create_dir_all(root.join("word/media")).map_err(|e| e.to_string())?;
    fs::write(root.join(IMAGE_PART), IMAGE_PNG).map_err(|e| e.to_string())?;
    let parts = [
        ("[Content_Types].xml", r#"<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Default Extension="png" ContentType="image/png"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/><Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/></Types>"#.to_owned()),
        ("_rels/.rels", r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#.to_owned()),
        ("word/_rels/document.xml.rels", r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/fixture.png"/></Relationships>"#.to_owned()),
        ("word/styles.xml", format!(r#"<w:styles xmlns:w="{WORD_NS}"><w:style w:type="paragraph" w:styleId="Heading1"><w:name w:val="heading 1"/><w:rPr><w:b/><w:sz w:val="36"/></w:rPr></w:style></w:styles>"#)),
        ("word/document.xml", format!(r#"<w:document xmlns:w="{WORD_NS}" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships" xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture"><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>{TITLE}</w:t></w:r></w:p><w:tbl><w:tblPr><w:tblBorders><w:top w:val="single" w:sz="6" w:color="444444"/><w:left w:val="single" w:sz="6" w:color="444444"/><w:bottom w:val="single" w:sz="6" w:color="444444"/><w:right w:val="single" w:sz="6" w:color="444444"/><w:insideH w:val="single" w:sz="6" w:color="444444"/><w:insideV w:val="single" w:sz="6" w:color="444444"/></w:tblBorders></w:tblPr><w:tblGrid><w:gridCol w:w="2600"/></w:tblGrid><w:tr><w:tc><w:p><w:r><w:t>证据表格 Table207</w:t></w:r></w:p></w:tc></w:tr></w:tbl>{DRAWING}<w:p><w:r><w:br w:type="page"/><w:t>{PAGE_TWO}</w:t></w:r></w:p>{body}<w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1080" w:right="1080" w:bottom="1080" w:left="1080"/></w:sectPr></w:body></w:document>"#)),
    ];
    for (name, text) in &parts { fs::write(root.join(name), text).map_err(|e| e.to_string())?; }
    let input = evidence.join(INPUT);
    let mut zip = Command::new("zip");
    zip.current_dir(&root).args(["-q", "-X"]).arg(&input).args(parts.iter().map(|(name, _)| name)).arg(IMAGE_PART);
    host(&mut zip)?;
    Ok(input)
}

fn open_downloads() -> Result<(), String> {
    let at_downloads = || -> Result<Option<Node>, String> {
        Ok(elements(&dump()?).into_iter().find(|n| {
            matches!(n.package.as_str(), "com.android.documentsui" | "com.google.android.documentsui")
                && n.resource_id.ends_with(":id/breadcrumb_text")
                && matches!(n.label.as_str(), "Downloads" | "下载")
        }))
    };
    if at_downloads()?.is_some() { return Ok(()); }
    let navigator = wait_for("DocumentsUI location menu", || {
        find(&["Show roots", "Show navigation drawer", "显示根目录", "显示导航抽屉"])
    })?;
    tap(&navigator)?;
    tap(&wait_for("Downloads", || find(&["Downloads", "下载"]))?)?;
    wait_for("Downloads breadcrumb", at_downloads).map(|_| ())
}

fn select_download(name: &str) -> Result<(), String> {
    let lookup = || {
        let xml = dump()?;
        Ok(exact_visible_label(&xml, "com.android.documentsui", name)
            .or_else(|| exact_visible_label(&xml, "com.google.android.documentsui", name)))
    };
    if let Some(node) = lookup()? { return tap(&node); }
    open_downloads()?;
    tap(&wait_for(name, lookup)?)
}

fn pull_file(evidence: &Path, name: &str) -> Result<PathBuf, String> {
    let remote = format!("/sdcard/Download/{name}");
    let local = evidence.join(name);
    cmd(&["pull", &remote, local.to_str().ok_or("Word evidence path is not UTF-8")?])?;
    Ok(local)
}

fn documents_save_button(xml: &str, expected_name: &str) -> Option<Node> {
    let nodes = elements(xml);
    let visible = |node: &Node| {
        node.enabled && node.bounds[0] < node.bounds[2] && node.bounds[1] < node.bounds[3]
    };
    let mut fields = nodes.iter().filter(|node| {
        matches!(node.package.as_str(), "com.android.documentsui" | "com.google.android.documentsui")
            && node.resource_id == "android:id/title" && node.class_name == "android.widget.EditText"
            && node.label == expected_name && visible(node)
    });
    let package = &fields.next()?.package;
    if fields.next().is_some() { return None; }
    let mut buttons = nodes.iter().filter(|node| {
        &node.package == package && node.resource_id == "android:id/button1"
            && node.class_name == "android.widget.Button" && visible(node)
    });
    let button = buttons.next()?;
    if buttons.next().is_some() { return None; }
    Some(button.clone())
}

fn save_download(evidence: &Path, name: &str, ready_target: &str) -> Result<PathBuf, String> {
    open_downloads()?;
    if name != EXPORT && name != PDF {
        let field = wait_for("proposed DOCX name in DocumentsUI", || {
            Ok(elements(&dump()?).into_iter().find(|node| {
                matches!(node.package.as_str(), "com.android.documentsui" | "com.google.android.documentsui") &&
                    node.class_name == "android.widget.EditText" && node.resource_id == "android:id/title" &&
                    node.enabled && node.label == EXPORT
            }))
        })?;
        tap(&field)?;
        cmd(&["shell", "input", "keycombination", "KEYCODE_CTRL_LEFT", "KEYCODE_A"])?;
        cmd(&["shell", "input", "text", name])?;
    }
    // The keyboard moves this button while the picker is entering. Avoid
    // tapping the previous frame or submitting the same file twice.
    let mut last = None;
    tap(&wait_for("stable DocumentsUI save action for the expected filename", || {
        let button = documents_save_button(&dump()?, name);
        let bounds = button.as_ref().map(|n| n.bounds);
        let stable = bounds == last;
        last = bounds;
        Ok(button.filter(|_| stable))
    })?)?;
    // The app unlocks this action after the provider write and byte readback.
    word_target(ready_target).map_err(|e| format!("After saving {name} in DocumentsUI: {e}"))?;
    println!("Word acknowledged provider save: {name}");
    pull_file(evidence, name)
}

fn zip_part(path: &Path, name: &str) -> Result<Vec<u8>, String> {
    // unzip interprets square brackets as patterns, so escape the [ in OPC's name.
    let name = if name == "[Content_Types].xml" { "[[]Content_Types].xml" } else { name };
    host(Command::new("unzip").arg("-p").arg(path).arg(name))
}

// Android WebView can paint the document without exposing its virtual text
// children on a second open. Verify the fixture image in the rendered page,
// then require the exact heading in the native editor of that same document.
fn rendered_fixture(png: &Path) -> Result<bool, String> {
    let rgb = host(Command::new("convert").arg(png).args(["-depth", "8", "rgb:-"]))?;
    let mut red = 0usize;
    let mut green = 0usize;
    for pixel in rgb.chunks_exact(3) {
        if pixel[0] > 170 && pixel[1] < 70 && pixel[2] < 95 {
            red += 1;
        } else if pixel[0] < 50 && pixel[1] > 130 && pixel[2] < 140 {
            green += 1;
        }
    }
    Ok(red > 1000 && green > 1000)
}

fn verify_reopened_document(evidence: &Path, screenshot: &str, heading: &str) -> Result<(), String> {
    word_target("word_edit_mode")?;
    let started = Instant::now();
    loop {
        capture(evidence, screenshot);
        if rendered_fixture(&evidence.join(format!("{screenshot}.png")))? { break; }
        if started.elapsed() > Duration::from_secs(25) {
            return Err(format!("Missing embedded fixture image in Word layout: {screenshot}"));
        }
        sleep(Duration::from_millis(400));
    }
    tap_target("word_edit_mode")?;
    word_target("word_edit_paragraph_0")?;
    expect_heading(evidence, screenshot, heading)
}

fn open_attachment_document(evidence: &Path, screenshot: &str, heading: &str) -> Result<(), String> {
    tap_target("word_open_attachment")?;
    verify_reopened_document(evidence, screenshot, heading)
}

fn open_page_attachment(evidence: &Path, screenshot: &str, heading: &str) -> Result<(), String> {
    tap(&wait_for("Word file card on the knowledge page", || find(&[INPUT]))?)?;
    open_attachment_document(evidence, screenshot, heading)
}

fn restart_into_attachment_page(evidence: &Path) -> Result<(), String> {
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    directory(evidence)?;
    tap(&wait_for("persisted knowledge page", || Ok(exact_visible_label(&dump()?, PACKAGE, ATTACHMENT_PAGE)))?)
}

fn edit_heading(evidence: &Path, step: &str) -> Result<String, String> {
    tap_target("word_edit_paragraph_0")?;
    tap_target("word_edit_text")?;
    cmd(&["shell", "input", "keyevent", "KEYCODE_MOVE_END"])?;
    cmd(&["shell", "input", "text", APPEND])?;
    let edited = format!("{TITLE}{APPEND}");
    wait_for("edited heading in the active paragraph field", || {
        Ok(elements(&dump()?).into_iter().find(|node| node.package == PACKAGE
            && node.resource_id.rsplit('/').next() == Some("word_edit_text")
            && node.class_name == "android.widget.EditText" && node.label == edited
            && node.bounds[2] > node.bounds[0] && node.bounds[3] > node.bounds[1]))
    })?;
    cmd(&["shell", "input", "keyevent", "KEYCODE_BACK"])?;
    tap_target("word_edit_done")?;
    expect_heading(evidence, step, &edited)?;
    Ok(edited)
}

// Match the actionable controls in the running editor, including the separate
// Compose dialog window. A glyph or a text field in the document is ambiguous.
fn editor_control<'a>(nodes: &'a [Node], id: &str) -> Option<&'a Node> {
    let mut matches = nodes.iter().filter(|n| n.package == PACKAGE && n.enabled &&
        n.resource_id.rsplit('/').next() == Some(id) &&
        n.bounds[2] > n.bounds[0] && n.bounds[3] > n.bounds[1]);
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

fn upload_command<'a>(nodes: &'a [Node], list: &Node) -> Option<&'a Node> {
    let row = editor_control(nodes, "document_insert_file")?;
    let [left, top, right, bottom] = row.bounds;
    let [x1, y1, x2, y2] = list.bounds;
    let (x, y) = ((left + right) / 2, (top + bottom) / 2);
    (row.clickable && x >= x1 && x < x2 && y >= y1 && y < y2).then_some(row)
}

fn open_page_file_picker() -> Result<(), String> {
    let toolbar = wait_for("document_insert on the page toolbar", || {
        Ok(editor_control(&elements(&dump()?), "document_insert").filter(|n| n.clickable).cloned())
    })?;
    tap(&toolbar)?;
    wait_for("document_insert_commands in the insert dialog", || {
        Ok(editor_control(&elements(&dump()?), "document_insert_commands").cloned())
    })?;
    for swipe in 0..=12 {
        let nodes = elements(&dump()?);
        let list = editor_control(&nodes, "document_insert_commands")
            .ok_or("Insert dialog command list disappeared before file selection")?;
        if let Some(file) = upload_command(&nodes, list) { return tap(file); }
        if !list.scrollable || swipe == 12 { break; }
        let [left, top, right, bottom] = list.bounds;
        let x = ((left + right) / 2).to_string();
        let inset = (bottom - top) / 4;
        cmd(&["shell", "input", "swipe", &x, &(bottom - inset).to_string(),
            &x, &(top + inset).to_string(), "450"])?;
        sleep(Duration::from_millis(350));
    }
    Err("The open insert dialog did not expose its enabled upload-file command".into())
}

fn attach_original_to_page(evidence: &Path) -> Result<(), String> {
    create_page(evidence, ATTACHMENT_PAGE, || Ok(()))?;
    open_page_file_picker().inspect_err(|_| capture(evidence, "missing_page_upload_command"))?;
    select_download(INPUT)?;
    Ok(())
}

// Prepare two real content-addressed attachments through the signed app. The
// migration oracle subsequently checks their files, hashes and version metadata.
pub(super) fn prepare_migration_page(root: &Path) -> Result<String, String> {
    let evidence = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let input = make_fixture(&evidence)?;
    let file = format!("/sdcard/Download/{INPUT}");
    cmd(&["shell", "mkdir", "-p", "/sdcard/Download"])?;
    cmd(&["push", input.to_str().ok_or("Invalid media fixture path")?, &file])?;
    let digest = cmd(&["shell", "sha256sum", &file])?.split_whitespace().next()
        .ok_or("Missing original file digest")?.to_owned();
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    directory(&evidence)?;
    attach_original_to_page(&evidence)?;
    tap(&wait_for("attached Word file on migration page", || find(&[INPUT]))?)?;
    tap_target("word_open_attachment")?;
    tap_target("word_edit_mode")?;
    edit_heading(&evidence, "migration_source_edit")?;
    tap_target("word_save_to_page")?;
    word_target("word_open_attachment")?;
    Ok(digest)
}

pub(super) fn reopen_migration_page(evidence: &Path) -> Result<(),String> {
    cmd(&["shell","rm",&format!("/sdcard/Download/{INPUT}")])?;
    restart_into_attachment_page(evidence)?;
    open_page_attachment(evidence,"migration_reopened_attachment",&format!("{TITLE}{APPEND}"))
}

fn verify_persisted_attachment(evidence: &Path, reference: &Path) -> Result<(), String> {
    tap_target("word_close")?;
    attach_original_to_page(evidence)?;
    open_page_attachment(evidence, "05_word_attachment_opened", TITLE)?;

    // Remove the test fixture from the external picker so only the persisted
    // private attachment can be opened when the process and page are recreated.
    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    cmd(&["shell", "rm", &format!("/sdcard/Download/{INPUT}")])?;
    restart_into_attachment_page(evidence)?;
    open_page_attachment(evidence, "06_word_attachment_after_restart", TITLE)?;
    let edited = edit_heading(evidence, "attachment_edit")?;
    tap_target("word_save_to_page")?;
    open_attachment_document(evidence, "07_word_page_version_saved", &edited)?;
    tap_target("word_save_formatted")?;
    let first = save_download(evidence, "tenrate_word_page_before_restart.docx", "word_close")?;
    let entries = |file: &Path| host(Command::new("unzip").arg("-Z1").arg(file));
    if entries(reference)? != entries(&first)? {
        return Err("Page writeback changed the DOCX part list".into());
    }
    for part in String::from_utf8(entries(reference)?).map_err(|e| e.to_string())?.lines() {
        if zip_part(reference, part)? != zip_part(&first, part)? {
            return Err(format!("Page writeback changed the expected content of {part}"));
        }
    }

    cmd(&["shell", "am", "force-stop", PACKAGE])?;
    restart_into_attachment_page(evidence)?;
    open_page_attachment(evidence, "08_word_page_version_after_restart", &edited)?;
    tap_target("word_save_formatted")?;
    let second = save_download(evidence, "tenrate_word_page_after_restart.docx", "word_close")?;
    if fs::read(first).map_err(|e| e.to_string())? != fs::read(second).map_err(|e| e.to_string())? {
        return Err("Restart changed the DOCX bytes read from the saved knowledge page".into());
    }
    Ok(())
}


// A self-contained, independent 101-page PDF with a valid byte-offset xref.
fn make_pdf_attachment_fixture(path: &Path) -> Result<(), String> {
    let count = 101usize;
    let kids = (0..count).map(|i| format!("{} 0 R", 3 + 2*i)).collect::<Vec<_>>().join(" ");
    let mut objects = vec!["<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        format!("<< /Type /Pages /Count {count} /Kids [{kids}] >>")];
    for i in 0..count {
        let stream = format!("0.1 0.3 0.7 rg 20 20 {} 180 re f\n", 40 + i);
        objects.push(format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 240 320] /Resources << >> /Contents {} 0 R >>", 4 + 2*i));
        objects.push(format!("<< /Length {} >>\nstream\n{}endstream", stream.len(), stream));
    }
    let mut bytes = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (i, obj) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend_from_slice(format!("{} 0 obj\n{obj}\nendobj\n", i+1).as_bytes());
    }
    let xref = bytes.len();
    bytes.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", offsets.len()+1).as_bytes());
    for offset in &offsets { bytes.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes()); }
    bytes.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", offsets.len()+1).as_bytes());
    fs::write(path, bytes).map_err(|e| e.to_string())
}

fn pdf_node(xml: &str, id: &str) -> Option<Node> {
    elements(xml).into_iter().find(|node| node.package == PACKAGE
        && node.resource_id.rsplit('/').next() == Some(id)
        && node.enabled && node.bounds[2] > node.bounds[0] && node.bounds[3] > node.bounds[1])
}

fn pdf_target(evidence: &Path, id: &str) -> Result<Node, String> {
    wait_for(id, || Ok(pdf_node(&dump()?, id))).inspect_err(|_| {
        capture(evidence, &format!("missing_{id}"));
        if let Ok(xml) = dump() {
            for node in elements(&xml).iter().filter(|n| n.package == PACKAGE
                && (n.resource_id.contains("local_pdf_") || n.label.contains("页")
                    || n.description.contains("PDF"))).take(24) {
                println!("PDF observed id={:?} enabled={} bounds={:?} text={:?} desc={:?}",
                    node.resource_id, node.enabled, node.bounds, node.label, node.description);
            }
        }
    })
}

pub(super) fn run_pdf_attachment(root: &Path) -> Result<String, String> {
    let evidence = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let name = "tenrate_101_page_fixture.pdf";
    let title = "9530741286";
    let input = evidence.join(name);
    make_pdf_attachment_fixture(&input)?;
    let version = installed_version(&cmd(&["shell", "dumpsys", "package", PACKAGE])?)?;
    cmd(&["shell", "mkdir", "-p", "/sdcard/Download"])?;
    let remote = format!("/sdcard/Download/{name}");
    cmd(&["push", input.to_str().ok_or("PDF fixture path is not UTF-8")?, &remote])?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    directory(&evidence)?;
    create_page(&evidence, title, || Ok(()))?;
    open_page_file_picker()?;
    select_download(name)?;
    let open = || -> Result<(), String> {
        tap(&wait_for("imported PDF card", || find(&[name]))?)?;
        tap(&pdf_target(&evidence, "local_pdf_open")?)?;
        Ok(())
    };
    let expect_page = |index: usize| -> Result<(), String> {
        let label = format!("PDF 第 {index} 页，共 101 页");
        let id = format!("local_pdf_page_{index}");
        // The tag and description exist only on the rendered Image, not the
        // requested page counter or a loading placeholder.
        let node = pdf_target(&evidence, &id)?;
        if node.description != label && node.label != label {
            return Err(format!("Rendered PDF page {index} has wrong page/count: {:?}", node.description));
        }
        let shot = format!("pdf_page_{index}");
        capture(&evidence, &shot);
        let png = fs::read(evidence.join(format!("{shot}.png"))).map_err(|e| e.to_string())?;
        if !png.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Err(format!("Missing valid screenshot for rendered PDF page {index}"));
        }
        Ok(())
    };
    open()?;
    expect_page(1)?;
    tap(&pdf_target(&evidence, "local_pdf_next")?)?;
    expect_page(2)?;
    tap(&pdf_target(&evidence, "local_pdf_last")?)?;
    expect_page(101)?;
    tap(&pdf_target(&evidence, "local_pdf_close")?)?;
    wait_for("closed PDF reader and restored attachment actions", || {
        let xml = dump()?;
        if pdf_node(&xml, "local_pdf_close").is_some()
            || pdf_node(&xml, "local_pdf_page_101").is_some() { return Ok(None); }
        Ok(pdf_node(&xml, "local_pdf_open"))
    })?;
    capture(&evidence, "pdf_closed");
    // The reader is verified without an external activity or a document-sized bitmap.
    Ok(format!("Android {version}: imported a real 101-page PDF through the knowledge editor, rendered pages 1, 2 and 101 inside the TenRate package and closed the reader."))
}

pub(super) fn run(root: &Path) -> Result<String, String> {
    let evidence = fs::canonicalize(root).map_err(|e| e.to_string())?;
    let input = make_fixture(&evidence)?;
    let before = fs::read(&input).map_err(|e| e.to_string())?;
    cmd(&["wait-for-device"])?;
    let version = installed_version(&cmd(&["shell", "dumpsys", "package", PACKAGE])?)?;
    cmd(&["shell", "mkdir", "-p", "/sdcard/Download"])?;
    cmd(&["push", input.to_str().ok_or("Word fixture path is not UTF-8")?, &format!("/sdcard/Download/{INPUT}")])?;
    cmd(&["shell", "am", "start", "-W", "-n", ACTIVITY])?;
    directory(&evidence)?;
    tap_target("word_open")?;
    select_download(INPUT)?;
    word_target("word_edit_mode")?;
    expect_heading(&evidence, "initial_import", TITLE)?;
    wait_for("table text in document layout", || find(&["证据表格 Table207"]))?;
    capture(&evidence, "01_word_formatted_layout");
    tap_target("word_edit_mode")?;
    let edited = edit_heading(&evidence, "import_edit")?;
    tap_target("word_save_formatted")?;
    let copy = save_download(&evidence, EXPORT, "word_close")?;
    capture(&evidence, "03_word_copy_saved");
    let source_part = zip_part(&input, "word/document.xml")?;
    let body = std::str::from_utf8(&source_part).map_err(|e| e.to_string())?;
    let expected = body.replacen(TITLE, &edited, 1);
    if zip_part(&copy, "word/document.xml")? != expected.as_bytes() {
        return Err("Word copy changed bytes outside the selected heading or lost authored text".into());
    }
    // Validate the original and returned document with a parser independent
    // of the app and compare every byte outside its one edited text node.
    let part_path=evidence.join("returned_document.xml");
    fs::write(&part_path,zip_part(&copy,"word/document.xml")?).map_err(|e|e.to_string())?;
    let scalar=|expression:&str| -> Result<String,String> {
        let data=host(Command::new("xmllint").args(["--nonet","--xpath",expression]).arg(&part_path))?;
        Ok(String::from_utf8(data).map_err(|e|e.to_string())?.trim().to_owned())
    };
    if scalar("string((//*[local-name()='body']/*[local-name()='p'])[1]//*[local-name()='t'])")? != edited ||
        scalar("count(//*[local-name()='tbl'])")? != "1" ||
        scalar("count(//*[local-name()='drawing']//*[local-name()='blip' and @*[local-name()='embed']='rId2'])")? != "1" ||
        scalar("count(//*[local-name()='br' and @*[local-name()='type']='page'])")? != "1" {
        return Err("Independent OOXML parser could not recover the edited heading, table, image relationship and explicit page break".into());
    }
    for part in ["[Content_Types].xml", "_rels/.rels", "word/_rels/document.xml.rels", "word/styles.xml", IMAGE_PART] {
        if zip_part(&copy, part)? != zip_part(&input, part)? {
            return Err(format!("Word copy changed unchanged package part {part}"));
        }
    }
    if zip_part(&copy,IMAGE_PART)? != IMAGE_PNG {
        return Err("Returned DOCX changed the original PNG bytes".into());
    }
    let copied_original = pull_file(&evidence.join("fixture"), INPUT)?;
    if fs::read(copied_original).map_err(|e| e.to_string())? != before {
        return Err("Opening and editing Word modified the original file".into());
    }

    tap_target("word_close")?;
    tap_target("word_open")?;
    select_download(EXPORT)?;
    verify_reopened_document(&evidence, "exported_copy_reopened", &edited)?;
    tap_target("word_save_pdf")?;
    word_target("word_pdf_page_1")?;
    tap_target("word_pdf_next")?;
    word_target("word_pdf_page_2")?;
    capture(&evidence, "04_word_pdf_preview_page_2");
    tap_target("word_pdf_save")?;
    let pdf = save_download(&evidence, PDF, "word_pdf_close")?;
    let extracted = host(Command::new("pdftotext").args(["-layout", "-enc", "UTF-8"]).arg(&pdf).arg("-"))?;
    let extracted = String::from_utf8(extracted).map_err(|e| e.to_string())?;
    fs::write(evidence.join("pdf_text.txt"), &extracted).map_err(|e| e.to_string())?;
    let compact: String = extracted.chars().filter(|c| !c.is_whitespace()).collect();
    let pages = extracted.split('\u{c}').filter(|page| !page.trim().is_empty()).count();
    if pages < 2 || !compact.contains(&edited) || !compact.contains("证据表格Table207")
        || !compact.contains("Historysample096") {
        return Err(format!("An independent PDF reader did not recover all expected text across multiple pages ({pages} pages)"));
    }
    super::android_word_pdf_evidence::verify(&evidence,&pdf,&edited,PAGE_TWO)?;
    capture(&evidence, "04_word_pdf_saved");
    let chooser = cmd(&["shell", "cmd", "package", "resolve-activity", "--brief", "-a",
        "android.intent.action.CHOOSER"])?;
    let chooser_package = chooser.lines().rev().find_map(|line| line.trim().split_once('/').map(|(pkg, _)| pkg))
        .filter(|pkg| !pkg.is_empty()).ok_or("System PDF sharesheet could not be resolved")?;
    tap_target("word_pdf_share")?;
    wait_for("PDF filename in the system sharesheet", || Ok(exact_visible_label(&dump()?, chooser_package, PDF)))?;
    capture(&evidence, "04_word_pdf_sharesheet");
    cmd(&["shell", "input", "keyevent", "KEYCODE_BACK"])?;
    word_target("word_pdf_close").map_err(|e| format!("Returning from the system PDF sharesheet: {e}"))?;
    tap_target("word_pdf_close")?;
    verify_persisted_attachment(&evidence, &copy)?;
    Ok(format!("Android {version} edited a styled heading, verified DOCX parts, rendered and saved the PDF, opened its system sharesheet, wrote the edit to the original knowledge page and verified byte-identical DOCX output across process death."))
}

#[cfg(test)]
mod tests {
    use super::{documents_save_button, EXPORT, PDF};

    #[test]
    fn document_heading_requires_exact_visible_content_in_the_expected_window() {
        let xml = r#"<hierarchy><node package="android" text="123" bounds="[1,2][8,9]"/></hierarchy>"#;
        assert!(super::exact_visible_label(xml, "android", "123").is_some());
        assert!(super::exact_visible_label(xml, "android", "12").is_none());
        assert!(super::exact_visible_label(xml, "com.example", "123").is_none());
        assert!(super::exact_visible_label(&xml.replace("[8,9]", "[1,2]"), "android", "123").is_none());
    }

    #[test]
    fn upload_requires_the_apps_clickable_row_inside_its_command_list() {
        let xml = format!(r#"<hierarchy>
            <node package="{0}" class="android.widget.EditText" enabled="true" text="Word" bounds="[0,0][300,80]"/>
            <node package="{0}" resource-id="document_insert_commands" enabled="true" scrollable="true" bounds="[20,100][290,600]"/>
            <node package="{0}" resource-id="document_insert_file" enabled="true" clickable="true" bounds="[20,400][290,470]"/>
            </hierarchy>"#, super::PACKAGE);
        let can_tap = |xml: &str| {
            let nodes = super::elements(xml);
            super::editor_control(&nodes, "document_insert_commands")
                .and_then(|list| super::upload_command(&nodes, list)).is_some()
        };
        assert!(can_tap(&xml));
        assert!(!can_tap(&xml.replace("document_insert_file", "document_insert_image")));
        assert!(!can_tap(&xml.replace("clickable=\"true\"", "clickable=\"false\"")));
        assert!(!can_tap(&xml.replace("[20,400][290,470]", "[20,600][290,680]")));
        assert!(!can_tap(&xml.replace(&format!("{}\" resource-id=\"document_insert_file", super::PACKAGE),
            "com.example\" resource-id=\"document_insert_file")));
        assert!(!can_tap(&xml.replace("document_insert_commands", "other_list")));
    }

    #[test]
    fn create_document_uses_the_picker_action_and_exact_filename() {
        let picker = format!(r#"<hierarchy>
            <node package="com.google.android.documentsui" resource-id="android:id/title" class="android.widget.EditText" text="{EXPORT}" enabled="true" bounds="[10,100][400,160]"/>
            <node package="com.google.android.documentsui" resource-id="android:id/button1" class="android.widget.Button" text="SAVE" enabled="true" bounds="[410,100][550,160]"/>
            </hierarchy>"#);
        assert!(documents_save_button(&picker, EXPORT).is_some());
        assert!(documents_save_button(&picker.replace("SAVE", "保存"), EXPORT).is_some());
        assert!(documents_save_button(&picker.replace("com.google.", "com."), EXPORT).is_some());
        assert!(documents_save_button(&picker, PDF).is_none());
        assert!(documents_save_button(&picker.replace("com.google.android.documentsui", "com.example"), EXPORT).is_none());
        assert!(documents_save_button(&picker.replace("id/button1", "id/button2"), EXPORT).is_none());
        assert!(documents_save_button(&picker.replace("true", "false"), EXPORT).is_none());
        assert!(documents_save_button(&picker.replace("[410,100][550,160]", "[410,100][410,160]"), EXPORT).is_none());
    }
}
