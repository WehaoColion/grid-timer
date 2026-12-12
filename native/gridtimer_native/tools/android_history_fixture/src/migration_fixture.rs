//! On-device reference for explicit storage maintenance. Only the seeding mode
//! writes test data, before the stopped signed APK opens its legacy database.
use gridtimer_native::{
    android_history_chunks, android_snapshot_codec, app_data::APP_DATA_SCHEMA_VERSION,
};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    error::Error,
    fs,
    path::{Component, Path},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const OWNER: &str = "guest";
pub const PAGE_TITLE: &str = "6147082539";
const ROWS: u32 = 4352;
const BODY_BYTES: usize = 512 * 1024;
const TOKEN: &[u8] = b"TenRate-history-edit-00000000";
const CHUNK: &[u8] = b"!gridtimer-history-chunks-v1";
const MIN_DISK: u64 = 2 * 1024 * 1024 * 1024;
const SELECT_ROWS: &str = "SELECT id,workspace_key,schema_version,revision,item_count,created_at_epoch_millis,sha256,envelope_sha256,storage_encoding,CAST(app_data_json AS BLOB) FROM snapshot_history ORDER BY id";

fn hex(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes.as_ref()))
}

fn template(note_data: &mut Value, len: usize) -> Result<(Vec<u8>, usize)> {
    let note = note_data["notes"]
        .as_array_mut()
        .ok_or("Missing notes")?
        .iter_mut()
        .find(|n| n["title"] == PAGE_TITLE)
        .ok_or("Missing signed-app fixture page")?;
    let mut content = String::with_capacity(len + TOKEN.len());
    let mut state: u32 = 0x845fc21a;
    for _ in 0..len {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        content.push(char::from(b'a' + (state % 26) as u8));
    }
    content.push_str(std::str::from_utf8(TOKEN)?);
    note["document"]["blocks"]
        .as_array_mut()
        .ok_or("Missing attachment page blocks")?
        .push(json!({"id":"tenrate-retained-paragraph","type":"TEXT","text":content}));
    let bytes = serde_json::to_vec(note_data)?;
    let offsets: Vec<_> = bytes
        .windows(TOKEN.len())
        .enumerate()
        .filter_map(|(i, slice)| (slice == TOKEN).then_some(i))
        .collect();
    if offsets.len() != 1 {
        return Err("History marker must be unique".into());
    }
    Ok((bytes, offsets[0] + TOKEN.len() - 8))
}

fn materialize(bytes: &mut [u8], offset: usize, ordinal: u32) -> Result<()> {
    let digits = format!("{ordinal:08}");
    if digits.len() != 8 {
        return Err("Invalid ordinal".into());
    }
    bytes
        .get_mut(offset..offset.checked_add(8).ok_or("Invalid offset")?)
        .ok_or("Invalid marker offset")?
        .copy_from_slice(digits.as_bytes());
    Ok(())
}

fn header(id: i64, owner: &str, schema: i32, revision: i64, items: i64, time: i64) -> String {
    format!("gridtimer-snapshot-envelope-v1\0snapshot_history\0{id}\0{owner}\0{schema}\0{revision}\0{items}\0{time}\0")
}

fn envelope(prefix: &str, data: &[u8]) -> String {
    let mut hash = Sha256::new();
    hash.update(prefix.as_bytes());
    hash.update(data);
    format!("{:x}", hash.finalize())
}

#[cfg(unix)]
fn physical(path: &Path) -> Result<u64> {
    use std::os::unix::fs::MetadataExt;
    let mut wal = path.as_os_str().to_os_string();
    wal.push("-wal");
    let log_blocks = match fs::metadata(wal) {
        Ok(m) => m.blocks(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
        Err(e) => return Err(e.into()),
    };
    fs::metadata(path)?
        .blocks()
        .checked_add(log_blocks)
        .and_then(|blocks| blocks.checked_mul(512))
        .ok_or_else(|| "Allocated size overflow".into())
}

#[cfg(not(unix))]
fn physical(_: &Path) -> Result<u64> {
    Err("On-device storage acceptance requires filesystem block allocation counts".into())
}

fn note(data: &Value) -> Result<&Value> {
    let mut hits = data["notes"]
        .as_array()
        .ok_or("Missing notes")?
        .iter()
        .filter(|n| n["title"] == PAGE_TITLE);
    let found = hits.next().ok_or("Expected page missing")?;
    if hits.next().is_some() {
        return Err("Duplicate fixture page".into());
    }
    Ok(found)
}

fn check_media(page: &Value, root: &Path, original: &str) -> Result<usize> {
    let versions = page["versions"]
        .as_array()
        .ok_or("Missing real page versions")?;
    if versions.len() < 2 {
        return Err("Word replacement did not retain two versions".into());
    }
    let mut current = false;
    let mut prior = false;
    for (index, record) in std::iter::once(page).chain(versions.iter()).enumerate()
    {
        let active = index == 0;
        for item in record["attachments"].as_array().into_iter().flatten() {
            let name = item["fileName"].as_str().ok_or("No attachment file name")?;
            if !matches!(
                &*Path::new(name).components().collect::<Vec<_>>(),
                [Component::Normal(_)]
            ) {
                return Err("Invalid media name".into());
            }
            let path = root.join(name);
            let info = fs::symlink_metadata(&path).map_err(|error| {
                let scope = if active { "current" } else { "historical" };
                let count = fs::read_dir(root).map(|entries| entries.count());
                format!("Missing {scope} attachment at record {index}, guest media entries={count:?}, original={}, expected bytes={}: {error}",
                    item["sha256"] == original, item["sizeBytes"])
            })?;
            if !info.is_file()
                || info.len() > 32 * 1024 * 1024
                || item["sizeBytes"].as_u64() != Some(info.len())
            {
                return Err("Unexpected retained media file or size".into());
            }
            let digest = hex(fs::read(path).map_err(|error|
                format!("Cannot read retained attachment at record {index}: {error}"))?);
            if item["sha256"].as_str() != Some(&digest) {
                return Err("Retained attachment hash mismatch".into());
            }
            if item["displayName"] == "tenrate_word_fixture.docx" {
                if active && digest != original {
                    current = true;
                }
                if !active && digest == original {
                    prior = true;
                }
            }
        }
    }
    if !current || !prior {
        return Err("Missing current replacement or original version attachment".into());
    }
    Ok(versions.len())
}

fn media_root(db: &Path) -> Result<std::path::PathBuf> {
    Ok(db
        .parent()
        .and_then(Path::parent)
        .ok_or("Missing app data directory")?
        .join("files/note_media/guest"))
}

fn readonly(path: &Path) -> Result<Connection> {
    let db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.execute_batch("PRAGMA query_only=ON; BEGIN")?;
    Ok(db)
}

fn seed_inner(
    path: &Path,
    reference: &Path,
    original: &str,
    count: u32,
    body_size: usize,
) -> Result<()> {
    if count == 0 || original.len() != 64 || !original.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Err("Invalid migration fixture".into());
    }
    let mut db = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    if db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))? != 5
        || db.query_row(
            "SELECT count(*) FROM sqlite_master WHERE name LIKE 'history_chunk_%'",
            [],
            |r| r.get::<_, i64>(0),
        )? != 0
    {
        return Err("Expected the pre-chunk Android schema".into());
    }
    let (schema, rev, items, time, initial): (i32,i64,i64,i64,String) = db.query_row(
        "SELECT schema_version,revision,item_count,updated_at_epoch_millis,app_data_json FROM current_snapshot WHERE workspace_key='guest'",
        [], |r| Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?)))?;
    let mut data: Value = serde_json::from_str(&initial)?;
    let page = note(&data)?;
    check_media(page, &media_root(path)?, original)
        .map_err(|e| format!("Before writing any legacy fixture rows: {e}"))?;
    fs::File::create_new(reference).map_err(|e| format!("Cannot create independent migration database: {e}"))?;
    let mut oracle = Connection::open(reference)?;
    oracle.execute_batch("CREATE TABLE source(first_id INTEGER, rows INTEGER, base BLOB, marker INTEGER, page TEXT, original TEXT, schema INTEGER, revision INTEGER, items INTEGER, stamp INTEGER);
        CREATE TABLE expected(id INTEGER PRIMARY KEY, digest TEXT NOT NULL UNIQUE, envelope TEXT NOT NULL);
        CREATE TABLE prior(id INTEGER PRIMARY KEY,owner TEXT,schema INTEGER,revision INTEGER,items INTEGER,stamp INTEGER,digest TEXT,envelope TEXT,payload BLOB);")?;
    let page_json = serde_json::to_string(page)?;
    let (mut payload, offset) = template(&mut data, body_size)?;
    let first: i64 = db.query_row(
        "SELECT coalesce(max(id),0)+1 FROM snapshot_history",
        [],
        |r| r.get(0),
    )?;
    if !(1..=4096).contains(&first) {
        return Err("Refuse to seed a non-fresh fixture database".into());
    }
    oracle.execute(
        "INSERT INTO source VALUES(?,?,?,?,?,?,?,?,?,?)",
        params![
            first,
            count,
            payload,
            i64::try_from(offset)?,
            page_json,
            original,
            schema,
            rev,
            items,
            time
        ],
    )?;
    {
        let tx = oracle.transaction()?;
        let mut q = db.prepare(SELECT_ROWS)?;
        let mut rows = q.query([])?;
        while let Some(r) = rows.next()? {
            let encoding: i32 = r.get(8)?;
            let stored: Vec<u8> = r.get(9)?;
            let bytes = match encoding {
                0 => stored,
                1 => android_snapshot_codec::decode(
                    std::str::from_utf8(&stored)?,
                    &[],
                    APP_DATA_SCHEMA_VERSION,
                )
                .ok_or("Unreadable pre-existing packed history")?
                .into_bytes(),
                _ => return Err("Unexpected chunk in original legacy schema".into()),
            };
            tx.execute(
                "INSERT INTO prior VALUES(?,?,?,?,?,?,?,?,?)",
                params![
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, i32>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                    r.get::<_, i64>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                    bytes
                ],
            )?;
        }
        tx.commit()?;
    }
    db.execute_batch("PRAGMA journal_mode=DELETE")?;
    for start in (0..count).step_by(16) {
        let tx = db.transaction()?;
        let expected = oracle.transaction()?;
        for i in start..(start + 16).min(count) {
            materialize(&mut payload, offset, i)?;
            let id = first + i64::from(i);
            let stamp = time - i64::from(count - i);
            let digest = hex(&payload);
            let prefix = header(id, OWNER, schema, rev, items, stamp);
            let proof = envelope(&prefix, &payload);
            let packed = if i % 16 == 0 {
                // A synthetic old installation key exercises independent validation
                // after a key change. It has no relationship to the APK signer.
                Some(
                    android_snapshot_codec::seal(
                        &payload,
                        &prefix,
                        &digest,
                        &proof,
                        APP_DATA_SCHEMA_VERSION,
                        &[31; 32],
                    )
                    .ok_or("Invalid v5 packed fixture")?,
                )
            } else {
                None
            };
            let stored = packed.as_deref().unwrap_or(std::str::from_utf8(&payload)?);
            tx.execute("INSERT INTO snapshot_history(id,workspace_key,schema_version,revision,item_count,created_at_epoch_millis,sha256,envelope_sha256,storage_encoding,app_data_json) VALUES(?,?,?,?,?,?,?,?,?,?)",
                params![id,OWNER,schema,rev,items,stamp,digest,proof,i32::from(packed.is_some()),stored])?;
            expected.execute(
                "INSERT INTO expected VALUES(?,?,?)",
                params![id, digest, proof],
            )?;
        }
        tx.commit()?;
        expected.commit()?;
    }
    Ok(())
}

pub fn seed(path: &Path, reference: &Path, original: &str) -> Result<()> {
    seed_inner(path, reference, original, ROWS, BODY_BYTES)?;
    let size = physical(path)?;
    if size < MIN_DISK {
        return Err("The original legacy database occupied less than 2 GiB".into());
    }
    let oracle = Connection::open_with_flags(reference, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    oracle.execute("CREATE TABLE original_size(bytes INTEGER NOT NULL)", [])?;
    oracle.execute(
        "INSERT INTO original_size VALUES(?)",
        [i64::try_from(size)?],
    )?;
    println!("legacy_schema=5 rows={ROWS} physical_bytes={size}");
    Ok(())
}

#[cfg(target_os = "android")]
pub fn reserve_space(length: i64) -> Result<()> {
    use std::os::fd::AsRawFd;
    // Android's NDK provides this interface on all supported emulator APIs.
    unsafe extern "C" {
        fn posix_fallocate64(fd: std::ffi::c_int, offset: i64, length: i64) -> std::ffi::c_int;
    }
    const RESERVATION: &str = "/data/local/tmp/tenrate_migration_test_reservation";
    if length <= 0 {
        return Err("Invalid reservation size".into());
    }
    let file = fs::File::create_new(RESERVATION)?;
    // This live, exclusively created file owns the descriptor throughout the call.
    let error = unsafe { posix_fallocate64(file.as_raw_fd(), 0, length) };
    if error != 0 {
        drop(file);
        fs::remove_file(RESERVATION)?;
        return Err(std::io::Error::from_raw_os_error(error).into());
    }
    Ok(())
}

fn recovered(
    db: &Connection,
    r: &rusqlite::Row<'_>,
    cache: &mut HashMap<Vec<u8>, Vec<u8>>,
) -> Result<Vec<u8>> {
    let stored: Vec<u8> = r.get(9)?;
    match r.get::<_, i32>(8)? {
        0 => Ok(stored),
        1 => Ok(android_snapshot_codec::decode(
            std::str::from_utf8(&stored)?,
            &[],
            APP_DATA_SCHEMA_VERSION,
        )
        .ok_or("Corrupt packed migration row")?
        .into_bytes()),
        2 if stored == CHUNK => {
            let (size,sum,ids):(i64,Vec<u8>,Vec<u8>)=db.query_row(
                "SELECT raw_bytes,raw_digest,ordered_ids FROM history_chunk_manifest WHERE workspace_key=? AND history_id=? AND raw_bytes BETWEEN 1 AND 2097152 AND length(ordered_ids)<=262144",
                params![r.get::<_,String>(1)?,r.get::<_,i64>(0)?], |m| Ok((m.get(0)?,m.get(1)?,m.get(2)?)))?;
            let size = usize::try_from(size)?;
            let plan = android_history_chunks::manifest_from_storage(size, &sum, &ids)
                .map_err(|_| "Invalid chunk manifest")?;
            let owner: String = r.get(1)?;
            let mut read = db.prepare(
                "SELECT payload FROM history_chunk_payload WHERE workspace_key=? AND digest=?",
            )?;
            let mut bytes = Vec::with_capacity(size);
            for digest in plan.chunks {
                // Resolve the same digest independently in each workspace.
                let mut key = owner.as_bytes().to_vec();
                key.push(0);
                key.extend_from_slice(&digest);
                if !cache.contains_key(&key) {
                    let part: Vec<u8> =
                        read.query_row(params![owner, digest.as_slice()], |row| row.get(0))?;
                    if part.is_empty() || part.len() > 2048 || Sha256::digest(&part)[..] != digest {
                        return Err("Chunk payload failed independent SHA256".into());
                    }
                    if cache.len() >= 8192 {
                        cache.clear();
                    }
                    cache.insert(key.clone(), part);
                }
                let part = &cache[&key];
                if part.len() > size - bytes.len() {
                    return Err("Chunk list exceeds original size".into());
                }
                bytes.extend_from_slice(part);
            }
            if bytes.len() != size || Sha256::digest(&bytes)[..] != sum {
                return Err("Invalid restored manifest bytes".into());
            }
            Ok(bytes)
        }
        _ => Err("Unknown history representation".into()),
    }
}

struct Counts {
    prior: u32,
    plain: u32,
    packed: u32,
    chunks: u32,
    versions: usize,
}

fn verify_inner(path: &Path, reference: &Path) -> Result<Counts> {
    let db = readonly(path)?;
    let oracle = readonly(reference)?;
    let (first, count, mut bytes, pos, page, original, schema, rev, items, base_time): (
        i64,
        u32,
        Vec<u8>,
        i64,
        String,
        String,
        i32,
        i64,
        i64,
        i64,
    ) = oracle.query_row(
        "SELECT first_id,rows,base,marker,page,original,schema,revision,items,stamp FROM source",
        [],
        |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
            ))
        },
    )?;
    let pos = usize::try_from(pos)?;
    let current: String = db.query_row(
        "SELECT app_data_json FROM current_snapshot WHERE workspace_key='guest'",
        [],
        |r| r.get(0),
    )?;
    let snapshot: Value = serde_json::from_str(&current)?;
    let current_page = note(&snapshot)?;
    if current_page != &serde_json::from_str::<Value>(&page)? {
        return Err("The original current page or a retained version changed".into());
    }
    let mut receipts = Counts {
        prior: 0,
        plain: 0,
        packed: 0,
        chunks: 0,
        versions: check_media(current_page, &media_root(path)?, &original)?,
    };
    let mut cache = HashMap::new();
    let mut q = db.prepare(SELECT_ROWS)?;
    let mut rows = q.query([])?;
    let mut seen = 0;
    let mut expected = oracle.prepare("SELECT digest,envelope FROM expected WHERE id=?")?;
    let mut prior = oracle.prepare(
        "SELECT owner,schema,revision,items,stamp,digest,envelope,payload FROM prior WHERE id=?",
    )?;
    while let Some(r) = rows.next()? {
        let id: i64 = r.get(0)?;
        if id < first {
            let mut reference = prior.query([id])?;
            let p = reference
                .next()?
                .ok_or("Unexpected pre-existing history ID")?;
            for idx in 1..=7 {
                if r.get_ref(idx)? != p.get_ref(idx - 1)? {
                    return Err(format!("Original metadata changed at id {id}").into());
                }
            }
            if recovered(&db, r, &mut cache)? != p.get_ref(7)?.as_blob()? {
                return Err(format!("Original history changed at id {id}").into());
            }
            receipts.prior += 1;
        } else if id < first + i64::from(count) {
            if id != first + i64::from(seen) {
                return Err("A seeded history ID disappeared".into());
            }
            materialize(&mut bytes, pos, seen)?;
            let time = base_time - i64::from(count - seen);
            let (d, e): (String, String) =
                expected.query_row([id], |p| Ok((p.get(0)?, p.get(1)?)))?;
            if r.get_ref(1)?.as_str()? != OWNER
                || r.get::<_, i32>(2)? != schema
                || r.get::<_, i64>(3)? != rev
                || r.get::<_, i64>(4)? != items
                || r.get::<_, i64>(5)? != time
                || r.get_ref(6)?.as_str()? != d
                || r.get_ref(7)?.as_str()? != e
                || hex(&bytes) != d
                || envelope(&header(id, OWNER, schema, rev, items, time), &bytes) != e
            {
                return Err(format!("Identity or independent digest mismatch at id {id}").into());
            }
            if recovered(&db, r, &mut cache)? != bytes {
                return Err(format!("Migration changed original bytes at id {id}").into());
            }
            match r.get::<_, i32>(8)? {
                0 => receipts.plain += 1,
                1 => receipts.packed += 1,
                2 => receipts.chunks += 1,
                _ => return Err("Encoding".into()),
            }
            seen += 1;
        }
    }
    if seen != count
        || oracle.query_row("SELECT count(*) FROM prior", [], |r| r.get::<_, u32>(0))?
            != receipts.prior
    {
        return Err("Retained row count changed".into());
    }
    if db.query_row("PRAGMA quick_check", [], |r| r.get::<_, String>(0))? != "ok" {
        return Err("SQLite quick_check failed".into());
    }
    Ok(receipts)
}

pub fn verify(path: &Path, reference: &Path, stage: &str) -> Result<()> {
    let counts = verify_inner(path, reference)?;
    let db = readonly(path)?;
    let size = physical(path)?;
    let original_bytes: i64 =
        readonly(reference)?.query_row("SELECT bytes FROM original_size", [], |r| r.get(0))?;
    let original_bytes = u64::try_from(original_bytes)?;
    let sum = counts.plain + counts.packed + counts.chunks;
    if sum != ROWS {
        return Err("Incomplete multi-GiB fixture".into());
    }
    match stage {
        "initial"
            if counts.packed == ROWS.div_ceil(16)
                && counts.plain + counts.packed == ROWS
                && size >= MIN_DISK
                && db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))? == 5 =>
        {
            ()
        }
        "interrupted" | "low-space" | "complete" => {
            if db.query_row("PRAGMA user_version", [], |r| r.get::<_, i32>(0))? < 11
                || counts.chunks == 0
            {
                return Err("No actual chunk upgrade".into());
            }
            let progress:Option<(i64,i64,i64,i64,i64)>=db.query_row(
                "SELECT through_id,after_id,examined,rewritten,baseline_bytes FROM history_storage_sweep WHERE owner_hash=?",
                [hex(OWNER.as_bytes())],|r|Ok((r.get(0)?,r.get(1)?,r.get(2)?,r.get(3)?,r.get(4)?))).optional()?;
            match (stage, progress) {
                ("interrupted", Some((high, after, examined, rewritten, _)))
                    if after > 0
                        && after < high
                        && examined >= rewritten
                        && rewritten > 0
                        && counts.plain > 0 =>
                {
                    ()
                }
                ("low-space", Some((high, after, examined, rewritten, baseline)))
                    if after == high
                        && examined >= rewritten
                        && rewritten > 0
                        && baseline >= MIN_DISK as i64 =>
                {
                    ()
                }
                ("complete", None) if counts.chunks == ROWS && size < original_bytes => (),
                _ => return Err(format!("Incomplete {stage} checkpoint: {progress:?}").into()),
            }
            let orphan:i32=db.query_row("SELECT EXISTS(SELECT 1 FROM history_chunk_payload p WHERE NOT EXISTS(SELECT 1 FROM history_chunk_reference r WHERE r.workspace_key=p.workspace_key AND r.digest=p.digest)) OR EXISTS(SELECT 1 FROM history_chunk_reference r WHERE NOT EXISTS(SELECT 1 FROM history_chunk_manifest m WHERE m.workspace_key=r.workspace_key AND m.history_id=r.history_id))",[],|r|r.get(0))?;
            if orphan != 0 {
                return Err("Unreferenced historical chunks or dangling references".into());
            }
        }
        _ => return Err("Unexpected migration stage or initial size".into()),
    }
    println!("stage={stage} verified_rows={sum} prior={} raw={} packed={} chunked={} versions={} current_and_historical_attachments=verified physical_bytes={size} quick_check=ok",counts.prior,counts.plain,counts.packed,counts.chunks,counts.versions);
    Ok(())
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::*;
    use gridtimer_native::android_history_sqlite;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn retained_files_and_independent_rows_survive_reopen_and_detect_damage() -> Result<()> {
        let root = std::env::temp_dir().join(format!(
            "tenrate-migration-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
        ));
        let store = root.join("databases/app_state.db");
        let media = media_root(&store)?;
        fs::create_dir_all(store.parent().unwrap())?;
        fs::create_dir_all(&media)?;
        let fixture = |name: &str, bytes: &[u8]| -> Result<Value> {
            fs::write(media.join(name), bytes)?;
            Ok(
                json!({"fileName":name,"displayName":"tenrate_word_fixture.docx","sizeBytes":bytes.len(),"sha256":hex(bytes)}),
            )
        };
        let first = fixture("original.docx", b"original Word attachment")?;
        let edited = fixture("edited.docx", b"edited Word attachment")?;
        let original = first["sha256"].as_str().unwrap();
        let current=json!({"schemaVersion":APP_DATA_SCHEMA_VERSION,"notes":[{"title":PAGE_TITLE,
            "document":{"blocks":[]},"attachments":[edited],"versions":[{"attachments":[first]},{"attachments":[edited]}]}]}).to_string();
        let mut db = Connection::open(&store)?;
        db.execute_batch("CREATE TABLE current_snapshot(workspace_key TEXT,schema_version INTEGER,revision INTEGER,item_count INTEGER,updated_at_epoch_millis INTEGER,app_data_json TEXT);
            CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY,workspace_key TEXT,schema_version INTEGER,revision INTEGER,item_count INTEGER,created_at_epoch_millis INTEGER,sha256 TEXT,envelope_sha256 TEXT,storage_encoding INTEGER,app_data_json TEXT);
            PRAGMA user_version=5;")?;
        db.execute(
            "INSERT INTO current_snapshot VALUES('guest',?,11,1,1000,?)",
            params![APP_DATA_SCHEMA_VERSION, current],
        )?;
        db.execute(
            "INSERT INTO snapshot_history VALUES(1,'guest',?,10,1,999,'','',0,?)",
            params![APP_DATA_SCHEMA_VERSION, current],
        )?;
        let reference = root.join("reference.sqlite");
        seed_inner(&store, &reference, original, 17, 16384)?;
        let counts = verify_inner(&store, &reference)?;
        assert_eq!(
            (
                counts.prior,
                counts.plain,
                counts.packed,
                counts.chunks,
                counts.versions
            ),
            (1, 15, 2, 0, 2)
        );
        android_history_sqlite::create_contract_schema(&db).unwrap();
        for id in 2..19 {
            android_history_sqlite::migrate_history(&mut db, OWNER, id, APP_DATA_SCHEMA_VERSION)
                .unwrap();
            db.execute(
                "UPDATE snapshot_history SET storage_encoding=2 WHERE id=?",
                [id],
            )?;
        }
        drop(db);
        assert_eq!(verify_inner(&store, &reference)?.chunks, 17);
        fs::remove_file(media.join("original.docx"))?;
        assert!(verify_inner(&store, &reference).is_err());
        fs::write(media.join("original.docx"), b"changed! Word attachment")?;
        assert!(verify_inner(&store, &reference).is_err());
        fs::write(media.join("original.docx"), b"original Word attachment")?;
        assert_eq!(verify_inner(&store, &reference)?.versions, 2);
        let db = Connection::open(&store)?;
        db.execute("DELETE FROM history_chunk_payload WHERE digest=(SELECT digest FROM history_chunk_payload LIMIT 1)",[])?;
        assert!(verify_inner(&store, &reference).is_err());
        fs::remove_dir_all(root)?;
        Ok(())
    }
}
