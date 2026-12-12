// v3.0.3.31 - Reject nested knowledge returns without an explicit reverse-transition signal.
// v3.0.2.45 - Replay stale accessibility evidence failure before signing.
// v3.0.2.39 - Compact AI conversation layout, independent history and real emulator gate.
// v3.0.2.35 - Preserve the baseline and add million-row stress with exact receipts.
//! Cheap fail-closed checks run before any signing or simulator work.
#[allow(dead_code)]
#[path = "../native/gridtimer_native/src/android_release_identity.rs"]
mod android_release_identity;
#[cfg(test)]
mod android_directory_evidence;
#[cfg(test)]
mod android_fresh_hierarchy;
#[cfg(test)]
mod android_probe_root;
use android_release_identity::{ANDROID_APP_VERSION, ANDROID_RELEASE};
#[allow(dead_code)]
mod android_stress_profile;
use android_stress_profile::{BASELINE, EXTREME, HISTORY_PADDING_BYTES, SAVE_BUDGET_MS, RECOVERY_BUDGET_SECONDS};

const WORKFLOW: &str = include_str!("../.github/workflows/android-release.yml");
const HISTORY_MIGRATION_SOURCE: &str = include_str!("../native/gridtimer_native/src/android_history_sqlite.rs");
const HISTORY: &str = include_str!("../native/gridtimer_native/src/sourcegen/android_update_history_source.rs");
const RELEASE_INDEX: &str = include_str!("../documents/releases/README.md");
const CANDIDATE_PUBLISHER: &str = include_str!("android_candidate_publish.rs");
const HIERARCHY_UI_SOURCE: &str = include_str!("../native/gridtimer_native/src/sourcegen/android_knowledge_hierarchy_ui.rs");
const DOCUMENT_TRANSITION_SOURCE: &str = include_str!("../native/gridtimer_native/src/sourcegen/android_document_transition.rs");
const PERFORMANCE_OVERRIDE_SOURCE: &str = include_str!("../native/gridtimer_native/src/sourcegen/android_performance_override.rs");
const SNAPSHOT_WRITE_SOURCE: &str = include_str!("../native/gridtimer_native/src/sourcegen/android_timer_latency.rs");
#[cfg(test)]
#[path = "android_ai_probe_text.rs"]
mod android_ai_probe_text;
#[cfg(test)]
#[path = "android_locale_probe_text.rs"]
mod android_locale_probe_text;
#[cfg(test)]
const AI_PROBE_SOURCE: &str = include_str!("android_ai_conversation_probe.rs");
#[cfg(test)]
const LOCALE_PROBE_SOURCE: &str = include_str!("android_locale_probe.rs");
#[cfg(test)]
#[path = "android_ime_marker.rs"]
mod android_ime_marker;
#[cfg(test)]
#[path = "android_ime_paced_text.rs"]
mod android_ime_paced_text;
#[cfg(test)]
#[path = "android_heading_ink.rs"]
mod android_heading_ink;
#[cfg(test)]
const DOCUMENT_TYPING_PROBE: &str = include_str!("android_document_typing_probe.rs");
#[cfg(test)]
const SHARE_PROBE: &str = include_str!("android_knowledge_share_probe.rs");
#[cfg(test)]
const MOTION_PROBE: &str = include_str!("android_knowledge_motion_probe.rs");
#[cfg(test)]
#[path = "android_save_exit_policy.rs"]
mod android_save_exit_policy;
const SAVE_PROBE: &str = include_str!("android_knowledge_save_probe.rs");
const PDF_MEDIA_SOURCE: &str = include_str!("../native/gridtimer_native/src/sourcegen/android_image_import_performance.rs");


fn require_release_index_head(index: &str, version: &str) -> Result<(), String> {
    let first = index.lines().find(|line| !line.trim().is_empty())
        .ok_or("Android release index is empty; add the current release as its first entry")?;
    let expected = format!("[Android {version} ");
    if !first.starts_with(&expected) {
        return Err(format!("Android release index is stale: expected {version} as its first entry; never infer the current version from a PR title or branch name"));
    }
    let relative = format!("android/release_notes_v{version}.md");
    if !first.contains(&relative) {
        return Err(format!("Android release index head must link {relative}"));
    }
    let note = std::path::Path::new("documents/releases").join(&relative);
    if !note.is_file() {
        return Err(format!("Missing current Android release note: {}", note.display()));
    }
    Ok(())
}

fn require_candidate_publisher_identity(source: &str) -> Result<(), String> {
    for required in [
        "env::var(\"GITHUB_SHA\")",
        "ANDROID_RELEASE.candidate_tag(&commit)?",
        "version != ANDROID_APP_VERSION",
        "\"--target\", &commit",
    ] {
        if !source.contains(required) {
            return Err(format!("Candidate publisher must use the checked-out Gradle identity and exact build SHA; missing {required}"));
        }
    }
    for forbidden in ["GITHUB_HEAD_REF", "GITHUB_REF_NAME", "pull_request.title"] {
        if source.contains(forbidden) {
            return Err(format!("Candidate publisher must not infer Android version from {forbidden}; use app/build.gradle at the checked-out commit"));
        }
    }
    Ok(())
}

fn indentation(line: &str) -> usize { line.len() - line.trim_start().len() }

fn job_lines<'a>(yaml: &'a str, name: &str) -> Result<Vec<&'a str>, String> {
    let title = format!("{name}:");
    let mut lines = yaml.lines();
    let header = lines.find(|line| line.trim() == title)
        .ok_or_else(|| format!("Missing required Android workflow job {name}; restore the core emulator gate"))?;
    let indent = indentation(header);
    Ok(lines.take_while(|line| line.trim().is_empty() || line.trim_start().starts_with('#') || indentation(line) > indent)
        .filter(|line| !line.trim().is_empty() && !line.trim_start().starts_with('#')).collect())
}

fn require_core_job(yaml: &str, name: &str, dual_api: bool) -> Result<(), String> {
    let lines = job_lines(yaml, name)?;
    let field_indent = lines.iter().map(|line| indentation(line)).min().ok_or("Empty required job")?;
    if lines.iter().any(|line| indentation(line) == field_indent && line.trim_start().starts_with("if:")) {
        return Err(format!("{name} is conditional; remove the job-level if so all signed builds execute emulator acceptance"));
    }
    if dual_api {
        let mut api = lines.iter().filter_map(|line| line.trim().strip_prefix("api:"));
        let value = api.next().ok_or("Knowledge save matrix is missing; require both API 35 and 36")?;
        let compact: String = value.chars().filter(|c| !c.is_whitespace()).collect();
        if (compact != "[35,36]" && compact != "[36,35]") || api.next().is_some() {
            return Err("Knowledge save matrix must include API 35 and 36 for every signed build; remove branch-specific matrix expressions".into());
        }
    }
    Ok(())
}

fn require_stress_profiles(yaml: &str) -> Result<(), String> {
    let lines = job_lines(yaml, "knowledge-save-emulator")?;
    let history = lines.iter().filter_map(|line| line.trim().strip_prefix("history:")).collect::<Vec<_>>();
    if history.len() != 1 || history[0].chars().filter(|c| !c.is_whitespace()).collect::<String>() != "[baseline,extreme]" {
        return Err("Knowledge save must run both baseline and extreme on each API; restore history: [baseline, extreme]".into());
    }
    if BASELINE.history_rows < 500_000 || EXTREME.history_rows < 1_000_000
        || BASELINE.edit_rounds < 12 || EXTREME.edit_rounds < 48
        || BASELINE.burst_rounds < 30 || EXTREME.burst_rounds < 90
        || BASELINE.sticky_rounds < 24 || EXTREME.sticky_rounds < 48
        || HISTORY_PADDING_BYTES < 16 * 1024 || SAVE_BUDGET_MS > 8_000 || RECOVERY_BUDGET_SECONDS > 600 {
        return Err("Stress workload or deadline was weakened; restore the baseline and million-row profile in tools/android_stress_profile.rs".into());
    }
    Ok(())
}

fn require_device_reclaim_gate(yaml: &str) -> Result<(),String> {
    let job=job_lines(yaml,"knowledge-save-emulator")?;
    for expected in [
        r#"test "${{ matrix.history }}" != baseline || ./knowledge_save_probe migration_evidence --storage-migration || touch migration_failed"#,
        "test ! -f migration_failed",
        r#"test "${{ matrix.history }}" != baseline || test -s migration_evidence/verified_complete.txt"#,
        "migration_evidence/",
    ] {
        if !job.iter().any(|line| line.trim() == expected) {
            return Err(format!("Missing mandatory dual-API legacy storage evidence: {expected}"));
        }
    }
    Ok(())
}

#[cfg(unix)]
fn require_emulator_command_syntax(yaml: &str) -> Result<(), String> {
    let mut script_indent = None;
    for (index, line) in yaml.lines().enumerate() {
        let command = line.trim();
        if command.is_empty() || command.starts_with('#') { continue; }
        let indent = indentation(line);
        if script_indent.is_some_and(|parent| indent > parent) {
            // The emulator action invokes a fresh /usr/bin/sh for every line.
            // Parse exactly one line, without running it or expanding any inputs.
            let checked = std::process::Command::new("sh").args(["-n", "-c", command]).output()
                .map_err(|error| format!("Could not check Android emulator commands with sh -n ({error})"))?;
            if !checked.status.success() || command.ends_with('\\') {
                let detail = String::from_utf8_lossy(&checked.stderr);
                return Err(format!("Write one complete shell command per Android emulator script line. Fix workflow line {} ({})", index + 1, detail.trim()));
            }
        } else {
            script_indent = command.starts_with("script: |").then_some(indent);
        }
    }
    Ok(())
}

fn require_knowledge_motion_architecture(source: &str) -> Result<(), String> {
    if source.contains("AnimatedContent(")
        || source.contains("navigationOffset: () -> Float")
        || source.contains("translationX = size.width * navigationOffset()")
    {
        return Err("Knowledge directory motion must be owned by KnowledgeDirectoryMotion and applied only to the bounded archive identity row; never animate the full-screen LazyColumn".into());
    }
    let marker = "pub const CONTENTS: &str = r####\"";
    let start = source.find(marker).map(|index| index + marker.len())
        .ok_or("Knowledge hierarchy source has no Rust-owned CONTENTS; keep the motion contract in the generator")?;
    let end = source[start..].find("\"####;")
        .map(|index| start + index)
        .ok_or("Knowledge hierarchy CONTENTS terminator is missing")?;
    let contents = &source[start..end];
    let motion = contents.split_once("private class KnowledgeDirectoryMotion(")
        .and_then(|(_, tail)| tail.split_once("suspend fun settle("))
        .map(|(drawing, _)| drawing)
        .ok_or("Keep the knowledge title drawing in KnowledgeDirectoryMotion")?;
    if !motion.contains("val titleLayer: Modifier = Modifier.graphicsLayer")
        || !motion.contains("compositingStrategy = androidx.compose.ui.graphics.CompositingStrategy.Auto")
        || motion.contains("drawWithContent") {
        return Err("Use the retained title layer in KnowledgeDirectoryMotion.titleLayer; avoid per-frame draw recording and forced offscreen buffers".into());
    }
    for required in [
        "size.width * translation.value",
        "translation.animateTo(0f, spring(",
        "titleMotion = motion.titleLayer",
        "Row(modifier = titleMotion.fillMaxWidth(),",
    ] {
        if !contents.contains(required) {
            return Err(format!("Knowledge directory motion contract missing {required}; draw the spring offset only on the archive identity row"));
        }
    }
    if contents.matches("modifier = titleMotion").count() != 1 {
        return Err("Apply titleMotion only to the archive identity row; keep card chrome and action buttons stationary".into());
    }
    let browser = contents.split_once("internal fun KnowledgeHierarchyBrowser(")
        .and_then(|(_, tail)| tail.split_once("private fun KnowledgeHierarchyBrowserFrame("))
        .map(|(browser, _)| browser)
        .ok_or("Keep one retained KnowledgeHierarchyBrowserFrame")?;
    if browser.contains("key(workspace, parentId)") || browser.contains(".knowledgeNavigationSurface()") {
        return Err("Retain KnowledgeHierarchyBrowserFrame across folders and let the document transition own the background".into());
    }
    for route_scope in [
        "key(workspace, parentId) { rememberCoroutineScope() }",
        "key(workspace, parentId) { rememberLazyListState() }",
        "key(workspace, parentId) { KnowledgeWordPreviewAction",
    ] {
        if !contents.contains(route_scope) {
            return Err(format!("Keep directory work and Word state scoped to the current folder: {route_scope}"));
        }
    }
    let viewport_clips = contents.matches(".clipToBounds()").count();
    if viewport_clips != 1 {
        return Err(format!("Knowledge directory must retain exactly one outer viewport clip, found {viewport_clips}; remove the redundant inner full-screen clip"));
    }
    Ok(())
}

fn require_explicit_knowledge_transition_direction(hierarchy: &str, transition: &str) -> Result<(), String> {
    for required in [
        "var knowledgeNavigationBackward by rememberSaveable(workspaceKey) { mutableStateOf(false) }",
        "knowledgeNavigationBackward = false",
        "knowledgeNavigationBackward = true",
    ] {
        if !hierarchy.contains(required) {
            return Err(format!("Knowledge navigation history must preserve explicit Push/Pop direction; missing {required}"));
        }
    }
    for required in [
        "KnowledgeDocumentTransitionTarget(it, transitionEntryKey, knowledgeNavigationBackward)",
        "explicitBackward = targetState?.backward == true",
        "knowledgeDocumentTransitionBackward(",
        "): Boolean = targetIsRoot || explicitBackward",
    ] {
        if !transition.contains(required) {
            return Err(format!("Document transition must consume explicit navigation direction; missing {required}"));
        }
    }
    Ok(())
}

fn require_single_archive_row_surface(source: &str) -> Result<(), String> {
    let row = source.split_once("private fun KnowledgeHierarchyRow(")
        .and_then(|(_, tail)| tail.split_once("private fun KnowledgeHierarchyInlineRow("))
        .map(|(body, _)| body)
        .ok_or("Missing ordinary archive row; preserve the direct cached-draw row architecture")?;
    if row.contains("ListItem(") || row.contains("Surface(") || row.contains(".graphicsLayer") {
        return Err("Ordinary knowledge rows must use a direct Row with cached chrome; remove the nested ListItem, Surface or graphics layer".into());
    }
    if !row.contains(".archiveRowChrome(") || !row.contains(".clickable(") {
        return Err("Ordinary knowledge rows must retain cached chrome and the native clickable boundary".into());
    }
    let chrome = source.split_once("private fun Modifier.archiveRowChrome(")
        .and_then(|(_, tail)| tail.split_once("private fun KnowledgeHierarchyRow("))
        .map(|(body, _)| body)
        .ok_or("Missing cached archive chrome")?;
    if !chrome.contains("drawWithCache") || !chrome.contains("clipPath(outline)") || chrome.contains(".graphicsLayer") {
        return Err("Archive chrome must clip ripple/content in the cached draw scope, not a separate graphics layer".into());
    }
    Ok(())
}

fn require_knowledge_render_profile(source: &str) -> Result<(), String> {
    for required in [
        "shadowElevation = if (selectedDestination == HomeNavigationDestination.NOTEBOOK || selectedDestination == HomeNavigationDestination.BOARD) 0.dp else 20.dp",
        "shadowElevation = if (selectedDestination == HomeNavigationDestination.NOTEBOOK || selectedDestination == HomeNavigationDestination.BOARD) 0.dp else indicatorLift",
        "selectedDestination != HomeNavigationDestination.NOTEBOOK",
        "livePulse = if (selectedDestination == HomeNavigationDestination.NOTEBOOK) null else runningPulse",
    ] {
        if !source.contains(required) {
            return Err(format!("Knowledge destination render profile is expensive: missing {required}; keep the knowledge dock at zero elevation with no ambient backdrop or live pulse"));
        }
    }
    Ok(())
}

fn require_device_history_readback(yaml: &str, probe: &str) -> Result<(), String> {
    require_core_job(yaml, "history-readback-probe", false)?;
    let build = job_lines(yaml, "history-readback-probe")?.join("\n");
    let devices = job_lines(yaml, "knowledge-save-emulator")?.join("\n");
    let java = build.lines().position(|line| line.trim() == "- uses: actions/setup-java@v4");
    let java17 = build.lines().position(|line| line.trim() == "java-version: '17'");
    let setup = build.lines().position(|line| line.trim() == "- uses: android-actions/setup-android@v3");
    let ndk = build.lines().position(|line| line.trim() == "packages: 'ndk;27.1.12297006'");
    let compiler = build.lines().position(|line| line.trim() == r#"test -x "$tools/x86_64-linux-android26-clang""#);
    if !matches!((java, java17, setup), (Some(j), Some(v), Some(s)) if j < v && v < s) {
        return Err("Android command-line tools require Java 17 before SDK setup".into());
    }
    if !matches!((setup, ndk, compiler), (Some(s), Some(n), Some(c)) if s < n && n < c) {
        return Err("Install the pinned NDK before compiling the Android history verifier".into());
    }
    if !build.contains("--target x86_64-linux-android -p android_history_fixture --features device-readback")
        || !devices.contains("needs: [release, history-readback-probe]")
        || !devices.lines().any(|line| line.trim() == "adb push readback_probe/android_history_fixture /data/local/tmp/tenrate_history_readback")
        || !probe.contains("require_stopped_app()?;\n    let readback = cmd(&[\"shell\", \"/data/local/tmp/tenrate_history_readback\", \"--verify-stopped\"")
        || !probe.contains("if readback.trim() != wanted") {
        return Err("All four signed device stress runs must execute and check the Android read-only history verifier after process death".into());
    }
    let cleanup_command = r#"cmd(&["shell", "rm", DEVICE_MANIFEST])"#;
    let seed = probe.find("let manifest_sha = seed_history(root)?");
    let compare = probe.find("if device_manifest_sha256()? != manifest_sha");
    let receipt = probe.find(r#"fs::write(root.join("stopped_history_readback.txt")"#);
    let cleanup = probe.find(cleanup_command);
    if !matches!((seed, compare, receipt, cleanup),
        (Some(a), Some(b), Some(c), Some(d)) if a < b && b < c && c < d)
        || probe.matches(cleanup_command).count() != 1 {
        return Err("Retain the original manifest until exact post-restart readback completes".into());
    }
    Ok(())
}

fn require_history_reclaim_gate(yaml: &str, source: &str) -> Result<(), String> {
    require_core_job(yaml, "history-reclaim-extreme", false)?;
    let lines = job_lines(yaml, "history-reclaim-extreme")?;
    let job = lines.join("\n");
    if !job.contains("physical_sqlite_reclaim_retains_all_100000_verified_history_rows -- --ignored --exact --nocapture")
        || !job.contains("Select-String -Path history_reclaim_100000.txt -Pattern '^verified_history_rows=100000$'")
        || !job.contains("Select-String -Path history_reclaim_100000.txt -SimpleMatch 'test result: ok. 1 passed'") {
        return Err("Run the independent 100000-row recovery test and verify its own completed row count and test result".into());
    }
    if !job.contains("physical_sqlite_reclaim_retains_all_500000_verified_history_rows -- --ignored --exact --nocapture")
        || !job.contains("verified_history_rows=500000")
        || !job.contains("test result: ok. 1 passed")
        || !source.contains("fn physical_sqlite_reclaim_retains_all_500000_verified_history_rows() {\n        physical_reclaim(500_000);")
        || !source.contains("physical_reclaim(100_000);")
        || !source.contains("physical_reclaim(2500);") {
        return Err("Restore the independent 500000-row physical migration and full readback gate; keep the 100000-row and 2500-row regressions".into());
    }
    Ok(())
}

fn require_snapshot_write_retry(source: &str) -> Result<(), String> {
    let acquire = source.split_once("private fun beginSnapshotWriteTransaction(")
        .and_then(|(_, rest)| rest.split_once("fun <T> withSnapshotWriteTransaction("))
        .map(|(acquire, _)| acquire)
        .ok_or("Use beginSnapshotWriteTransaction for a transient external SQLite writer")?;
    if acquire.matches("database.beginTransactionNonExclusive()").count() != 2
        || !acquire.contains("catch (locked: android.database.sqlite.SQLiteDatabaseLockedException)")
        || !acquire.contains("database.inTransaction() || android.os.Looper.myLooper() == android.os.Looper.getMainLooper()") {
        return Err("Retry one database lock failure at transaction acquisition on the worker; never retry the mutation or a nested transaction".into());
    }
    let owner = source.split_once("private fun <T> withSnapshotWriteTransactionLocked(")
        .map(|(_, owner)| owner).ok_or("Keep the serialized snapshot transaction owner")?;
    if !matches!((owner.find("beginSnapshotWriteTransaction(database)"), owner.find("val result = action()")),
        (Some(acquire), Some(action)) if acquire < action) {
        return Err("Acquire the SQLite transaction before running the snapshot mutation".into());
    }
    Ok(())
}

fn require_pdf_semantics_opt_in(source: &str) -> Result<(), String> {
    // Compose requires a scoped opt-in for testTagsAsResourceId. The previous
    // candidate compiled the Rust generator but failed compileReleaseKotlin.
    let reader = source.split_once("const LOCAL_PDF_READER: &str")
        .map(|(_, rest)| rest).ok_or("Missing local PDF reader source")?;
    let target = reader.split_once("private fun Modifier.localPdfTarget(")
        .ok_or("Use the scoped localPdfTarget helper for PDF controls")?;
    if !target.0.trim_end().ends_with("@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)")
        || !target.1.starts_with("id: String): Modifier = semantics {\n    testTagsAsResourceId = true\n    testTag = id\n}") {
        return Err("PDF resource IDs require @OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class) on localPdfTarget; do not remove the resource IDs or globally suppress the experimental API".into());
    }
    Ok(())
}

fn check_repository() -> Result<(), String> {
    require_pdf_semantics_opt_in(PDF_MEDIA_SOURCE)?;
    require_history_reclaim_gate(WORKFLOW, HISTORY_MIGRATION_SOURCE)?;
    require_device_history_readback(WORKFLOW, SAVE_PROBE)?;
    ANDROID_RELEASE.require_history_head(HISTORY)?;
    require_release_index_head(RELEASE_INDEX, ANDROID_APP_VERSION)?;
    require_candidate_publisher_identity(CANDIDATE_PUBLISHER)?;
    require_core_job(WORKFLOW, "knowledge-save-emulator", true)?;
    require_core_job(WORKFLOW, "knowledge-motion-emulator", false)?;
    require_core_job(WORKFLOW, "ai-conversation-emulator", true)?;
    require_core_job(WORKFLOW, "localization-emulator", true)?;
    require_stress_profiles(WORKFLOW)?;
    require_device_reclaim_gate(WORKFLOW)?;
    #[cfg(unix)]
    require_emulator_command_syntax(WORKFLOW)?;
    require_knowledge_motion_architecture(HIERARCHY_UI_SOURCE)?;
    require_explicit_knowledge_transition_direction(HIERARCHY_UI_SOURCE, DOCUMENT_TRANSITION_SOURCE)?;
    require_single_archive_row_surface(HIERARCHY_UI_SOURCE)?;
    require_knowledge_render_profile(PERFORMANCE_OVERRIDE_SOURCE)?;
    require_snapshot_write_retry(SNAPSHOT_WRITE_SOURCE)?;
    let _ = job_lines(WORKFLOW, "publish-signed-test-candidate")?;
    for old in ["publish-build37-download", "publish-signed-motion-test-candidate", "publish-knowledge-save-candidate", "publish-candidate"] {
        if job_lines(WORKFLOW, old).is_ok() {
            return Err(format!("Obsolete publisher {old}; use only publish-signed-test-candidate and tools/android_candidate_publish.rs"));
        }
    }
    Ok(())
}

#[cfg(not(test))]
fn main() {
    if let Err(error) = check_repository() {
        eprintln!("Android repository contract failed: {error}");
        std::process::exit(1);
    }
    println!("Android repository contract passed");
}

#[cfg(test)]
mod tests {
    use super::*;
    use android_release_identity::parse_android_release;
    use android_directory_evidence::prove_directory;

    #[test]
    fn historical_pdf_resource_id_without_scoped_opt_in_is_rejected() {
        assert!(require_pdf_semantics_opt_in(PDF_MEDIA_SOURCE).is_ok());
        let historical = PDF_MEDIA_SOURCE.replace(
            "@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)\nprivate fun Modifier.localPdfTarget",
            "private fun Modifier.localPdfTarget");
        assert_ne!(historical, PDF_MEDIA_SOURCE);
        assert!(require_pdf_semantics_opt_in(&historical).unwrap_err().contains("require @OptIn"));
        let no_ids = PDF_MEDIA_SOURCE.replace("testTagsAsResourceId = true", "testTagsAsResourceId = false");
        assert!(require_pdf_semantics_opt_in(&no_ids).is_err());
    }

    #[test]
    fn both_baselines_must_reach_actual_physical_reclaim() {
        assert!(require_device_reclaim_gate(WORKFLOW).is_ok());
        assert!(require_device_reclaim_gate(&WORKFLOW.replace("test ! -f migration_failed","true")).is_err());
        assert!(require_device_reclaim_gate(&WORKFLOW.replace("verified_complete.txt","verified_initial.txt")).is_err());
    }

    #[test]
    fn historical_stale_release_index_is_rejected() {
        let stale = "[Android 3.0.2.15 知识模块连续动效修订](android/release_notes_v3.0.2.15.md)。";
        let error = require_release_index_head(stale, ANDROID_APP_VERSION).unwrap_err();
        assert!(error.contains("stale"));
        assert!(require_release_index_head(RELEASE_INDEX, ANDROID_APP_VERSION).is_ok());
    }

    #[test]
    fn stale_branch_label_cannot_choose_the_candidate_version() {
        let historical_branch = "fix/android-knowledge-motion-v3.0.2.15";
        let tag = ANDROID_RELEASE.candidate_tag("0cbb8089c76df2431b504f5af063a101af273bdd").unwrap();
        assert!(historical_branch.ends_with("3.0.2.15"));
        assert!(tag.starts_with(&format!("v{}-candidate-", ANDROID_APP_VERSION)));
        assert!(!tag.contains("3.0.2.15"));
        require_candidate_publisher_identity(CANDIDATE_PUBLISHER).unwrap();
    }

    fn motion_probe_has_unrelated_settings_gate(source: &str) -> bool {
        [
            "排除法律风险分析",
            "Legal analysis exclusion",
            "知识设置",
            "文件夹设置",
            "管理当前页面或文件夹",
        ].iter().any(|needle| source.contains(needle))
    }

    #[test]
    fn historical_motion_probe_legal_settings_gate_is_rejected() {
        // Replays the actual 3.0.2.49 API 35 failure before any motion frames were measured.
        let historical = r#"
            if !tap_any(&["知识设置"])? { return Err("Root knowledge settings entry is not visible".into()); }
            if !legal_menu.contains("排除法律风险分析") {
                return Err("Legal analysis exclusion is not reachable from knowledge settings".into());
            }
            if !settings_menu.contains("排除法律风险分析") {
                return Err("Folder legal exclusion is not reachable from its settings".into());
            }
        "#;
        assert!(motion_probe_has_unrelated_settings_gate(historical));
        assert!(!motion_probe_has_unrelated_settings_gate(MOTION_PROBE));
        assert!(MOTION_PROBE.contains("open_folder_with_motion(root)?"));
    }

    #[test]
    fn historical_english_ai_composer_fixture_is_recognized() {
        // Exact visible strings from the 3.0.2.49 API 35 screenshot and accessibility tree.
        let fixture = r#"<node text="Enter a question"/><node text="+ Image"/>"#;
        assert!(!fixture.contains("输入问题") && !fixture.contains("继续追问"));
        assert!(android_ai_probe_text::composer_visible(fixture));
        assert!(android_ai_probe_text::COMPOSER_LABELS.contains(&"Enter a question"));
        assert!(android_ai_probe_text::image_action_visible(fixture));
    }

    #[test]
    fn historical_japanese_knowledge_navigation_alias_is_recognized() {
        // Exact visible label from the 3.0.2.49 API 35/36 screenshots and accessibility trees.
        let fixture = r#"<node text="知識"/>"#;
        assert_eq!(
            android_locale_probe_text::matched_navigation_label("ja-JP", "ナレッジ", fixture),
            Some("知識")
        );
        assert_eq!(
            android_locale_probe_text::matched_navigation_label("en-US", "Knowledge", r#"<node text="Knowledge"/>"#),
            Some("Knowledge")
        );
        assert_eq!(
            android_locale_probe_text::matched_navigation_label("fr-FR", "Connaissances", fixture),
            None
        );
    }

    #[test]
    fn nested_editor_exit_sends_second_android_system_back() {
        assert!(android_save_exit_policy::should_send_editor_exit_back(false, true, false));
        assert!(!android_save_exit_policy::should_send_editor_exit_back(false, true, true));
        assert!(!android_save_exit_policy::should_send_editor_exit_back(true, false, false));
        assert!(SAVE_PROBE.contains("should_send_editor_exit_back(is_parent, editor, back_sent)"));
        assert!(SAVE_PROBE.contains(r#"cmd(&["shell", "input", "keyevent", "4"])?;"#));
    }

    #[test]
    fn standalone_probes_use_role_scoped_text_helpers() {
        assert!(AI_PROBE_SOURCE.contains("mod android_ai_probe_text;"));
        assert!(!AI_PROBE_SOURCE.contains("mod android_locale_probe_text;"));
        assert!(LOCALE_PROBE_SOURCE.contains("mod android_locale_probe_text;"));
        assert!(!LOCALE_PROBE_SOURCE.contains("mod android_ai_probe_text;"));
        // 3.0.2.57 signing failed when the save probe imported both marker roles.
        assert!(SAVE_PROBE.contains("mod android_ime_paced_text;"));
        assert!(!SAVE_PROBE.contains("mod android_ime_marker;"));
        assert!(DOCUMENT_TYPING_PROBE.contains("mod android_ime_marker;"));
        assert!(!DOCUMENT_TYPING_PROBE.contains("mod android_ime_paced_text;"));
    }

    #[test]
    fn document_typing_uses_compile_time_ime_stable_markers() {
        for historical in ["StableHeading", "Stable heading", "StableParagraph", "NoJump", "HotSave", "ExitSave"] {
            assert!(!android_ime_marker::is_ime_stable_marker(historical));
            assert!(!DOCUMENT_TYPING_PROBE.contains(historical));
            assert!(!SHARE_PROBE.contains(historical));
        }
        for (name, call) in [
            ("HEADING_TEXT", "write_marker(HEADING_TEXT)"),
            ("PARAGRAPH_TEXT", "write_marker(PARAGRAPH_TEXT)"),
            ("NO_JUMP_TEXT", "write_marker(NO_JUMP_TEXT)"),
        ] {
            assert!(DOCUMENT_TYPING_PROBE.contains(&format!(
                "const {name}: ImeStableMarker = ImeStableMarker::new("
            )));
            assert!(DOCUMENT_TYPING_PROBE.contains(call));
        }
        assert!(DOCUMENT_TYPING_PROBE.contains("HOT_SAVE_TEXT.as_str()"));
        assert!(DOCUMENT_TYPING_PROBE.contains("EXIT_SAVE_TEXT.as_str()"));
        assert!(SHARE_PROBE.contains("PARAGRAPH_TEXT.as_str()"));
        assert!(SHARE_PROBE.contains("NO_JUMP_TEXT.as_str()"));
    }

    #[test]
    fn historical_wrapped_share_paragraph_does_not_shift_heading_detection() {
        // API 35/36 artifacts 15234674079 and 15235331537 contain the same
        // 12 ink bands. The original paragraph wraps to two lines, so the old
        // fixed get(4..10) offset selected the paragraph tail as the first H1.
        let bands = [58, 25, 37, 24, 24, 37, 30, 24, 37, 30, 24, 22];
        let sample = android_heading_ink::select_heading_ink_sequence(&bands).unwrap();
        assert_eq!((sample.first_h1, sample.first_h2, sample.first_body), (37, 30, 24));
        assert_eq!((sample.second_h1, sample.second_h2, sample.second_body), (37, 30, 24));
        assert!(SHARE_PROBE.contains("select_heading_ink_sequence(&heights)"));
        assert!(!SHARE_PROBE.contains("heights.get(4..10)"));
    }

    #[test]
    fn historical_full_screen_directory_animation_is_rejected() {
        // The pre-d21b5bfe source kept two complete LazyColumns inside
        // AnimatedContent. That commit removed the duplicate live directory.
        let historical = r#"AnimatedContent(targetState = parentId,
            modifier = Modifier.fillMaxSize().clipToBounds())
            navigationOffset: () -> Float
            translationX = size.width * navigationOffset()"#;
        let error = require_knowledge_motion_architecture(historical).unwrap_err();
        assert!(error.contains("KnowledgeDirectoryMotion"));
        assert!(require_knowledge_motion_architecture(HIERARCHY_UI_SOURCE).is_ok());
    }

    #[test]
    fn visual_style_changes_do_not_break_motion_architecture() {
        let styled = HIERARCHY_UI_SOURCE.replace("archive.paper", "archive.inline");
        assert!(require_knowledge_motion_architecture(&styled).is_ok());
    }

    #[test]
    fn busy_writer_recovery_is_scoped_to_transaction_acquisition() {
        assert!(require_snapshot_write_retry(SNAPSHOT_WRITE_SOURCE).is_ok());
        // 3.0.2.120 attempted BEGIN once, then the API 36 editor showed
        // Could not save after the external SQLite writer was released.
        let historical = SNAPSHOT_WRITE_SOURCE.replace(
            "        beginSnapshotWriteTransaction(database)\n        snapshotWriteOwner",
            "        database.beginTransactionNonExclusive()\n        snapshotWriteOwner");
        assert!(require_snapshot_write_retry(&historical).unwrap_err().contains("before running"));
        let main_thread_retry = SNAPSHOT_WRITE_SOURCE.replace(
            "database.inTransaction() || android.os.Looper.myLooper() == android.os.Looper.getMainLooper()",
            "database.inTransaction()");
        assert!(require_snapshot_write_retry(&main_thread_retry).unwrap_err().contains("worker"));
    }

    #[test]
    fn historical_directory_redraw_and_whole_card_motion_are_rejected_before_signing() {
        // The 3.0.2.121 API 35 comparison measured 87 slow draw submissions
        // in 95 frames, with the title's offset sampled during drawing.
        let start = HIERARCHY_UI_SOURCE.find("    val titleLayer:").unwrap();
        let end = start + HIERARCHY_UI_SOURCE[start..].find("    suspend fun settle(").unwrap();
        let mut historical = HIERARCHY_UI_SOURCE.to_owned();
        historical.replace_range(start..end, r#"    val titleDraw: Modifier = Modifier.drawWithContent {
        val offset = size.width * translation.value
        if (offset == 0f) {
            drawContent()
        } else {
            clipRect { translate(left = offset) { this@drawWithContent.drawContent() } }
        }
    }

"#);
        let error = require_knowledge_motion_architecture(&historical).unwrap_err();
        assert!(error.contains("Use the retained title layer"));
        let remount = HIERARCHY_UI_SOURCE.replace(
            "        KnowledgeHierarchyBrowserFrame(index, parentId, busy, message, currentScope,",
            "        key(workspace, parentId) { KnowledgeHierarchyBrowserFrame(index, parentId, busy, message, currentScope,");
        assert!(require_knowledge_motion_architecture(&remount).unwrap_err().contains("Retain KnowledgeHierarchyBrowserFrame"));
        let shared_word_state = HIERARCHY_UI_SOURCE.replace("key(workspace, parentId) { KnowledgeWordPreviewAction", "run { KnowledgeWordPreviewAction");
        assert!(require_knowledge_motion_architecture(&shared_word_state).unwrap_err().contains("Word state scoped"));
        // Restore the pre-3.0.2.108 whole-card motion attachment. The
        // guard must reject it while leaving visual-only style changes valid.
        let whole_card = HIERARCHY_UI_SOURCE.replace(
            "Row(modifier = titleMotion.fillMaxWidth(),",
            "Row(modifier = Modifier.fillMaxWidth(),")
            .replace("modifier = Modifier.fillMaxWidth().drawWithCache {",
                "modifier = titleMotion.fillMaxWidth().drawWithCache {");
        assert!(require_knowledge_motion_architecture(&whole_card).unwrap_err().contains("identity row"));
    }

    #[test]
    fn nested_page_return_motion_requires_the_real_pop_direction() {
        assert!(require_explicit_knowledge_transition_direction(HIERARCHY_UI_SOURCE, DOCUMENT_TRANSITION_SOURCE).is_ok());
        let lost_pop = HIERARCHY_UI_SOURCE.replace("knowledgeNavigationBackward = true", "knowledgeNavigationBackward = false");
        assert!(require_explicit_knowledge_transition_direction(&lost_pop, DOCUMENT_TRANSITION_SOURCE).is_err());
        let target_null_only = DOCUMENT_TRANSITION_SOURCE.replace(
            "explicitBackward = targetState?.backward == true",
            "explicitBackward = false");
        assert!(require_explicit_knowledge_transition_direction(HIERARCHY_UI_SOURCE, &target_null_only).is_err());
    }

    #[test]
    fn nested_archive_list_surface_regression_is_rejected() {
        assert!(require_single_archive_row_surface(HIERARCHY_UI_SOURCE).is_ok());
        let historical = HIERARCHY_UI_SOURCE.replace(
            "Row(modifier.fillMaxWidth()\n        .archiveRowChrome(",
            "Surface(modifier.fillMaxWidth()\n        .archiveRowChrome(");
        assert!(require_single_archive_row_surface(&historical).unwrap_err().contains("Surface"));
        let unclipped = HIERARCHY_UI_SOURCE.replace("clipPath(outline) { this@onDrawWithContent.drawContent() }", "drawContent()");
        assert!(require_single_archive_row_surface(&unclipped).unwrap_err().contains("clip ripple/content"));
        let styled = HIERARCHY_UI_SOURCE.replace("min = 72.dp", "min = 76.dp");
        assert!(require_single_archive_row_surface(&styled).is_ok());
    }

    #[test]
    fn knowledge_dock_shadow_regression_is_rejected() {
        assert!(require_knowledge_render_profile(PERFORMANCE_OVERRIDE_SOURCE).is_ok());
        let historical = PERFORMANCE_OVERRIDE_SOURCE.replace(
            "shadowElevation = if (selectedDestination == HomeNavigationDestination.NOTEBOOK || selectedDestination == HomeNavigationDestination.BOARD) 0.dp else 20.dp",
            "shadowElevation = if (selectedDestination == HomeNavigationDestination.NOTEBOOK) 2.dp else 20.dp");
        assert!(require_knowledge_render_profile(&historical).unwrap_err().contains("zero elevation"));
    }

    #[test]
    fn sticky_long_input_is_paced_and_verified_before_version_creation() {
        // API 35 artifact 15234674079 observed 247/249 bytes when a 40-digit
        // row was sent in one shell command; API 36 artifact 15235331537 passed.
        // Pace the same exact marker in chunks and verify each authored row.
        assert!(SAVE_PROBE.contains("ImeStableText::new(row)"));
        assert!(SAVE_PROBE.contains("stable.chunks(10)"));
        assert!(SAVE_PROBE.contains("verify_sticky_body_progress(&evidence, index, &expected)?;"));
        assert!(!SAVE_PROBE.contains("cmd(&[\"shell\",\"input\",\"text\",&sticky_authored_row(index)])?;"));
    }

    #[test]
    fn current_repository_contract() { check_repository().unwrap(); }

    #[test]
    fn history_readback_cannot_be_replaced_by_a_host_check_or_skipped() {
        assert!(require_device_history_readback(WORKFLOW, SAVE_PROBE).is_ok());
        assert!(require_device_history_readback(&WORKFLOW.replace("--target x86_64-linux-android -p", "-p"), SAVE_PROBE).is_err());
        let early_cleanup = SAVE_PROBE.replace("let manifest_sha = device_manifest_sha256()?",
            r#"cmd(&["shell", "rm", DEVICE_MANIFEST])?; let manifest_sha = device_manifest_sha256()?"#);
        assert!(require_device_history_readback(WORKFLOW, &early_cleanup).is_err());
        let old_java = WORKFLOW.replacen("java-version: '17'", "java-version: '11'", 1);
        assert!(require_device_history_readback(&old_java, SAVE_PROBE).is_err());
        let missing_sdk = WORKFLOW.replacen("android-actions/setup-android@v3", "actions/checkout@v4", 1);
        assert!(require_device_history_readback(&missing_sdk, SAVE_PROBE).is_err());
        assert!(require_device_history_readback(&WORKFLOW.replace("  history-readback-probe:", "  history-readback-probe:\n    if: false"), SAVE_PROBE).is_err());
        assert!(require_device_history_readback(WORKFLOW, &SAVE_PROBE.replace("if readback.trim() != wanted", "if false")).is_err());
    }

    #[test]
    fn reduced_history_reclaim_workload_is_rejected() {
        let old = HISTORY_MIGRATION_SOURCE.replace("physical_reclaim(500_000);", "physical_reclaim(100_000);");
        assert!(require_history_reclaim_gate(WORKFLOW, &old).is_err());
        let smaller = WORKFLOW.replace("verified_history_rows=500000", "verified_history_rows=100000");
        assert!(require_history_reclaim_gate(&smaller, HISTORY_MIGRATION_SOURCE).is_err());
        let skipped = WORKFLOW.replace("  history-reclaim-extreme:", "  omitted-history-reclaim:");
        assert!(require_history_reclaim_gate(&skipped, HISTORY_MIGRATION_SOURCE).is_err());
    }

    #[test]
    fn compiling_the_independent_100000_row_test_is_insufficient() {
        let compile_only = WORKFLOW.replace(
            "physical_sqlite_reclaim_retains_all_100000_verified_history_rows -- --ignored --exact --nocapture",
            "physical_sqlite_reclaim_retains_all_100000_verified_history_rows --no-run",
        );
        assert!(require_history_reclaim_gate(&compile_only, HISTORY_MIGRATION_SOURCE).is_err());
        let wrong_count = WORKFLOW.replace("^verified_history_rows=100000$", "^verified_history_rows=500000$");
        assert!(require_history_reclaim_gate(&wrong_count, HISTORY_MIGRATION_SOURCE).is_err());
    }

    #[test]
    fn historical_single_workload_is_rejected() {
        // 3.0.2.34 ran only one 500,000-row workload on both APIs.
        let previous = "  knowledge-save-emulator:\n    needs: release\n    strategy:\n      matrix:\n        api: [35, 36]\n";
        assert!(require_stress_profiles(previous).unwrap_err().contains("baseline and extreme"));
        assert!(require_stress_profiles(WORKFLOW).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn historical_multiline_word_gate_fails_in_the_android_emulator_runner() {
        // Actual failing 3.0.2.123 command block. The APK installed, but the
        // runner sent the first if line alone to /usr/bin/sh and never launched it.
        let previous = "          script: |\n            if [ \"${{ matrix.history }}\" = baseline ]; then\n              adb shell cmd locale set-app-locales com.ofairyo.gridtimer --locales zh-CN || true\n              ./knowledge_save_probe word_evidence --word || touch word_failed\n              adb shell pm clear com.ofairyo.gridtimer\n            fi\n";
        assert!(require_emulator_command_syntax(previous).unwrap_err().contains("one complete shell command"));
        assert!(require_emulator_command_syntax(WORKFLOW).is_ok());
    }

    #[test]
    fn historical_8f4b42d54bd3_stale_native_identity_is_rejected() {
        // Exact packaging and native values from commit 8f4b42d54bd395b1838e5fc29b2d1f7b30d850ce.
        let release = parse_android_release("        versionCode 30018\n        versionName '3.0.2.16'\n");
        let error = release.require_observed("3.0.2.15", 30017).unwrap_err();
        assert!(error.contains("identity mismatch"));
        assert!(release.require_observed("3.0.2.16", 30018).is_ok());
        println!("Historical 8f4b42d54bd3 rejected: {error}");
    }

    #[test]
    fn historical_3e9f16081e1e_stale_history_is_rejected() {
        // Exact declarations and first two entries from 3e9f16081e1eff2bcacb73190f1dcb826065b728.
        let release = parse_android_release("        versionCode 30020\n        versionName '3.0.2.18'\n");
        let old = "        version = \"3.0.2.15\",\n        version = \"3.0.2.14\",\n";
        let error = release.require_history_head(old).unwrap_err();
        assert!(error.contains("history is stale"));
        assert!(release.require_history_head("        version = \"3.0.2.18\",\n        version = \"3.0.2.17\",\n").is_ok());
        println!("Historical 3e9f16081e1e rejected: {error}");
    }

    #[test]
    fn historical_branch_only_gates_are_rejected() {
        // Actual job fields from d964144d3ab8aacad7c9be2e8fa241e625ecc1c4.
        let old_save = "  knowledge-save-emulator:\n    if: github.ref == 'refs/heads/main' || startsWith(github.ref, 'refs/heads/perf/android-knowledge-commit-') || github.ref == 'refs/heads/perf/android-save-preflight-current-v3.0.2.4' || github.ref == 'refs/heads/fix/android-knowledge-motion-v3.0.2.15'\n    needs: release\n    strategy:\n      matrix:\n        api: ${{ fromJSON(github.ref == 'refs/heads/fix/android-knowledge-motion-v3.0.2.15' && '[35,36]' || '[35]') }}\n";
        let old_motion = "  knowledge-motion-emulator:\n    name: Android signed APK continuous knowledge motion on API 35\n    if: github.ref == 'refs/heads/fix/android-knowledge-motion-v3.0.2.15'\n    needs: release\n";
        for (old, job, matrix) in [(old_save, "knowledge-save-emulator", true), (old_motion, "knowledge-motion-emulator", false)] {
            let err = require_core_job(old, job, matrix).unwrap_err();
            println!("Historical d964144d3ab8 rejected: {err}");
        }
        let without_if = old_save.lines().filter(|line| !line.trim_start().starts_with("if:")).collect::<Vec<_>>().join("\n");
        assert!(require_core_job(&without_if, "knowledge-save-emulator", true).is_err());
    }

    #[test]
    fn approved_word_layout_lane_does_not_allow_arbitrary_version_jumps() {
        let release = parse_android_release("versionCode 30135\nversionName '3.0.3.1'\n");
        let history = |old: &str| format!("        version = \"3.0.3.1\",\n        version = \"{old}\",\n");
        assert!(release.require_history_head(&history("3.0.2.132")).is_ok());
        assert!(release.require_history_head(&history("3.0.2.131")).is_err());
        let next = parse_android_release("versionCode 30136\nversionName '3.0.3.2'\n");
        assert!(next.require_history_head("version = \"3.0.3.2\",\nversion = \"3.0.3.1\",\n").is_ok());
        assert!(next.require_history_head("version = \"3.0.3.2\",\nversion = \"3.0.2.132\",\n").is_err());
    }

    #[test]
    fn same_version_candidates_have_distinct_immutable_tags() {
        // Both commits are in the original 3.0.2.15 revision sequence.
        let release = parse_android_release("versionCode 30017\nversionName '3.0.2.15'\n");
        let a = release.candidate_tag("e2e3b7ac410daaed4b3ebecb2446b764428c22d0").unwrap();
        let b = release.candidate_tag("6d7629db6d5c562d83c324966a6a9c81c2582c34").unwrap();
        // The retired unscoped publisher used 'v' + version for both.
        assert_ne!(a, b);
        assert_ne!(a, "v3.0.2.15");
        assert_ne!(b, "v3.0.2.15");
    }

    #[test]
    fn breadcrumb_and_inline_editor_controls_are_not_directory_evidence() {
        // Reconstruct the false positive corrected by 6d7629db6d5c562d83c324966a6a9c81c2582c34.
        // Old predicate: ui.contains(NESTED_FOLDER) && ui.contains("新建子页面").
        // The fixture models that documented state; it is not an archived screenshot.
        fn node(text: &str, desc: &str, class: &str) -> String {
            format!("<node text=\"{text}\" content-desc=\"{desc}\" class=\"{class}\" package=\"com.ofairyo.gridtimer\" bounds=\"[0,0][100,50]\"/>")
        }
        let title = "7391804025006005";
        let folder = [node(title,"","android.widget.TextView"), node("新建子页面","","android.widget.Button"),
            node("新建子文件夹","","android.widget.Button"),node("","文件夹设置","android.widget.Button")].concat();
        let editor = folder.clone() + &node("正文","","android.widget.EditText");
        assert!(editor.contains(title) && editor.contains("新建子页面"));
        assert!(!prove_directory(&editor, Some(title)));
        assert!(prove_directory(&folder, Some(title)));
        assert!(!prove_directory(&folder.replace("[0,0][100,50]", "[0,0][0,0]"), Some(title)));
    }
}
