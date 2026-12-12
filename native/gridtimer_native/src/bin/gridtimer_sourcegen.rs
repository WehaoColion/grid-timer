// v3.0.2.119 - Check the live draft contract on the complete generated editor.
// v3.0.2.38 - Compose component-local hook and production source-generation regression.
// v3.0.2.33 - Canonical Android release identity and checked update history.
// v3.0.2.3 - Bound the sticky home preview through the Rust-generated UI.
// v2.23.2.56 - Open existing sticky notes in editable source by default.
// v2.23.2.6 - Generate offline Markdown and formula reading with safe render boundaries.
// v2.23.2.3 - Generate usable AI entry points, request boundaries and safe sync failures.
// v2.23.2.2 - Generate Android AI connection state and business tests.
// v2.23.2 - Generate complete knowledge groups and workspace filter recovery.
// v2.23.1.1 - Generate Android report synchronization without editing Kotlin outputs.
// v2.23.1 - Generate the Android update history for the My page.
// v2.22.49.11 - Generate faster Android note save paths.
// v2.22.49.5 - Generate lightweight note queries and cached summaries.
// v2.22.49 - Generate bounded parallel verification and fully drawn startup reporting.
// v2.22.48 - Generate run-bound rest bells and phase-correct reminders.
// v2.22.45 - Generate transaction-scoped local startup verification.
// v2.22.44 - Retain note navigation when switching Android applications.
// v2.22.43 - Generate stable timer geometry and pause controls.
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

#[path = "../sourcegen/android_cold_start.rs"]
mod android_cold_start;
#[path = "../sourcegen/android_local_read_efficiency.rs"]
mod android_local_read_efficiency;
#[path = "../sourcegen/android_ai_answer_ui.rs"]
mod android_ai_answer_ui;
#[path = "../sourcegen/android_ai_image_picker.rs"]
mod android_ai_image_picker;
#[path = "../sourcegen/android_agent_workspace_ui.rs"]
mod android_agent_workspace_ui;
#[path = "../sourcegen/android_agent_mobile_ux.rs"]
mod android_agent_mobile_ux;
#[path = "../sourcegen/android_ai_workflow.rs"]
mod android_ai_workflow;
#[path = "../sourcegen/android_backup_availability.rs"]
mod android_backup_availability;
#[path = "../sourcegen/android_canvas_ui.rs"]
mod android_canvas_ui;
#[path = "../sourcegen/android_device_timer_sync.rs"]
mod android_device_timer_sync;
#[path = "../sourcegen/android_blank_document_lifecycle.rs"]
mod android_blank_document_lifecycle;
#[path = "../sourcegen/android_document_block_alignment.rs"]
mod android_document_block_alignment;
#[path = "../sourcegen/android_document_caret.rs"]
mod android_document_caret;
#[path = "../sourcegen/android_document_drag_reorder.rs"]
mod android_document_drag_reorder;
#[path = "../sourcegen/android_document_typing_stability.rs"]
mod android_document_typing_stability;
#[path = "../sourcegen/android_document_image_insertion.rs"]
mod android_document_image_insertion;
#[path = "../sourcegen/android_document_collection_work.rs"]
mod android_document_collection_work;
#[path = "../sourcegen/android_document_exit_feedback.rs"]
mod android_document_exit_feedback;
#[path = "../sourcegen/android_document_markdown.rs"]
mod android_document_markdown;
#[path = "../sourcegen/android_sticky_edit_first.rs"]
mod android_sticky_edit_first;
#[path = "../sourcegen/android_document_transition.rs"]
mod android_document_transition;
#[path = "../sourcegen/android_finance_workspace.rs"]
mod android_finance_workspace;
#[path = "../sourcegen/android_finance_navigation.rs"]
mod android_finance_navigation;
#[path = "../sourcegen/android_history_storage.rs"]
mod android_history_storage;
#[path = "../sourcegen/android_jvm_test_sources.rs"]
mod android_jvm_test_sources;
#[path = "../sourcegen/android_knowledge_compat.rs"]
mod android_knowledge_compat;
#[path = "../sourcegen/android_knowledge_directory_order.rs"]
mod android_knowledge_directory_order;
#[path = "../sourcegen/android_knowledge_filters.rs"]
mod android_knowledge_filters;
#[path = "../sourcegen/android_knowledge_hierarchy.rs"]
mod android_knowledge_hierarchy;
#[path = "../sourcegen/android_knowledge_hierarchy_ui.rs"]
mod android_knowledge_hierarchy_ui;
#[path = "../sourcegen/android_knowledge_save_v2.rs"]
mod android_knowledge_save_v2;
#[path = "../sourcegen/android_move_history.rs"]
mod android_move_history;
#[path = "../sourcegen/android_knowledge_navigation.rs"]
mod android_knowledge_navigation;
#[path = "../sourcegen/android_legal_integration.rs"]
mod android_legal_integration;
#[path = "../sourcegen/android_legal_workflow.rs"]
mod android_legal_workflow;
#[path = "../sourcegen/android_local_startup.rs"]
mod android_local_startup;
#[path = "../sourcegen/android_note_background.rs"]
mod android_note_background;
#[path = "../sourcegen/android_trash_retention.rs"]
mod android_trash_retention;
#[path = "../sourcegen/android_image_import_performance.rs"]
mod android_image_import_performance;
#[path = "../sourcegen/android_note_collection_recovery.rs"]
mod android_note_collection_recovery;
#[path = "../sourcegen/android_sticky_home_summary.rs"]
mod android_sticky_home_summary;
#[path = "../sourcegen/android_note_latency.rs"]
mod android_note_latency;
#[path = "../sourcegen/android_note_list_performance.rs"]
mod android_note_list_performance;
#[path = "../sourcegen/android_note_persist_debounce.rs"]
mod android_note_persist_debounce;
#[path = "../sourcegen/android_note_persist_preflight.rs"]
mod android_note_persist_preflight;
#[path = "../sourcegen/android_note_save_failure.rs"]
mod android_note_save_failure;
#[path = "../sourcegen/android_note_save_performance.rs"]
mod android_note_save_performance;
#[path = "../sourcegen/android_note_save_queue.rs"]
mod android_note_save_queue;
#[path = "../sourcegen/android_performance_override.rs"]
mod android_performance_override;
#[path = "../sourcegen/android_privacy_generation.rs"]
mod android_privacy_generation;
#[path = "../sourcegen/android_responsiveness.rs"]
mod android_responsiveness;
#[path = "../sourcegen/android_rest_bell.rs"]
mod android_rest_bell;
#[path = "../sourcegen/android_snapshot_memory.rs"]
mod android_snapshot_memory;
#[path = "../sourcegen/android_snapshot_row_read.rs"]
mod android_snapshot_row_read;
#[path = "../sourcegen/android_sources.rs"]
mod android_sources;
#[path = "../sourcegen/android_startup_decode.rs"]
mod android_startup_decode;
#[path = "../sourcegen/android_startup_loading.rs"]
mod android_startup_loading;
#[path = "../sourcegen/android_startup_stream.rs"]
mod android_startup_stream;
#[path = "../sourcegen/android_startup_shell.rs"]
mod android_startup_shell;
#[path = "../sourcegen/android_progressive_startup.rs"]
mod android_progressive_startup;
#[path = "../sourcegen/android_sync_failure.rs"]
mod android_sync_failure;
#[path = "../sourcegen/android_test_fixes.rs"]
mod android_test_fixes;
#[path = "../sourcegen/android_timer_action.rs"]
mod android_timer_action;
#[path = "../sourcegen/android_timer_latency.rs"]
mod android_timer_latency;
#[path = "../sourcegen/android_timer_layout.rs"]
mod android_timer_layout;
#[path = "../sourcegen/android_game_mode.rs"]
mod android_game_mode;
#[path = "../sourcegen/android_ui_localization.rs"]
mod android_ui_localization;
#[path = "../sourcegen/android_english_home.rs"]
mod android_english_home;
#[path = "../sourcegen/android_header_single_row.rs"]
mod android_header_single_row;
#[path = "../sourcegen/android_update_history_source.rs"]
mod android_update_history_source;
#[path = "../sourcegen/diagnostics_collection_backend.rs"]
mod diagnostics_collection_backend;
#[path = "../sourcegen/diagnostics_export_backend.rs"]
mod diagnostics_export_backend;
#[path = "../sourcegen/diagnostics_export_ui.rs"]
mod diagnostics_export_ui;
#[path = "../sourcegen/finance_money_source.rs"]
mod finance_money_source;
#[path = "../sourcegen/finance_risk_v2_ui_source.rs"]
mod finance_risk_v2_ui_source;
#[path = "../sourcegen/kotlin_android_test_sources.rs"]
mod kotlin_android_test_sources;
#[path = "../sourcegen/kotlin_sources.rs"]
mod kotlin_sources;
#[path = "../sourcegen/legal_report_sync_source.rs"]
mod legal_report_sync_source;
#[path = "../sourcegen/legal_risk_ui_source.rs"]
mod legal_risk_ui_source;
#[path = "../sourcegen/legal_storage_source.rs"]
mod legal_storage_source;
#[path = "../sourcegen/my_account_source.rs"]
mod my_account_source;
#[path = "../sourcegen/remote_sync_source.rs"]
mod remote_sync_source;

fn main() {
    if let Err(error) = run() {
        eprintln!("source generation failed: {error}");
        std::process::exit(1);
    }
}

fn run() -> io::Result<()> {
    let checked_update_history = android_update_history_source::checked_contents()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let output_root = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing output directory"))?;
    let android_test_output_root = env::args_os().nth(2).map(PathBuf::from);
    let unit_test_output_root = env::args_os().nth(3).map(PathBuf::from);
    let rendezvous_identity = read_android_discovery_identity()?;
    let bootstrap_public_sync_server_url = read_bootstrap_public_sync_server_url()?;

    if output_root.exists() {
        fs::remove_dir_all(&output_root)?;
    }
    fs::create_dir_all(&output_root)?;

    if let Some(unit_test_output_root) = unit_test_output_root {
        write_source(
            &unit_test_output_root,
            android_knowledge_directory_order::TEST_PATH,
            android_knowledge_directory_order::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_knowledge_hierarchy::TEST_PATH,
            android_knowledge_hierarchy::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_move_history::TEST_PATH,
            android_move_history::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_knowledge_compat::TEST_PATH,
            android_knowledge_compat::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_knowledge_compat::EDIT_TEST_PATH,
            android_knowledge_compat::EDIT_TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_knowledge_navigation::TEST_PATH,
            android_knowledge_navigation::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_knowledge_navigation::SNAPSHOT_TEST_PATH,
            android_knowledge_navigation::SNAPSHOT_TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_document_exit_feedback::SHARE_RASTER_TEST_PATH,
            android_document_exit_feedback::SHARE_RASTER_TESTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_document_markdown::TEST_PATH,
            android_document_markdown::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_finance_workspace::TEST_PATH,
            android_finance_workspace::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_finance_navigation::TEST_PATH,
            android_finance_navigation::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_document_caret::TEST_PATH,
            android_document_caret::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_document_image_insertion::TEST_PATH,
            android_document_image_insertion::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_ai_answer_ui::TEST_PATH,
            android_ai_answer_ui::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_ai_workflow::TEST_PATH,
            android_ai_workflow::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_sync_failure::TEST_PATH,
            android_sync_failure::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            my_account_source::AI_TEST_PATH,
            my_account_source::AI_TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            finance_money_source::TEST_PATH,
            finance_money_source::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_jvm_test_sources::PATH,
            &android_jvm_test_sources::render(),
        )?;
        write_source(
            &unit_test_output_root,
            android_canvas_ui::TEST_PATH,
            android_canvas_ui::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_note_list_performance::TEST_PATH,
            android_note_list_performance::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_game_mode::TEST_PATH,
            android_game_mode::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_note_save_queue::TEST_PATH,
            android_note_save_queue::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_note_persist_debounce::TEST_PATH,
            android_note_persist_debounce::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_note_persist_preflight::TEST_PATH,
            android_note_persist_preflight::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_startup_stream::PIPELINE_TEST_PATH,
            android_startup_stream::PIPELINE_TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_local_read_efficiency::TEST_PATH,
            android_local_read_efficiency::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_startup_stream::TEST_PATH,
            android_startup_stream::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_snapshot_row_read::TEST_PATH,
            android_snapshot_row_read::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_document_transition::TEST_PATH,
            android_document_transition::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_document_collection_work::TEST_PATH,
            android_document_collection_work::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_note_save_queue::EXIT_SAVE_GATE_TEST_PATH,
            android_note_save_queue::EXIT_SAVE_GATE_TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_note_collection_recovery::TEST_PATH,
            android_note_collection_recovery::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_knowledge_filters::TEST_PATH,
            android_knowledge_filters::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_startup_decode::TEST_PATH,
            android_startup_decode::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            legal_risk_ui_source::TEST_PATH,
            legal_risk_ui_source::TEST_CONTENTS,
        )?;
        write_source(
            &unit_test_output_root,
            android_legal_integration::TEST_PATH,
            android_legal_integration::TEST_CONTENTS,
        )?;
    }

    write_source(
        &output_root,
        android_game_mode::PATH,
        android_game_mode::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_knowledge_directory_order::PATH,
        android_knowledge_directory_order::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_knowledge_hierarchy::PATH,
        android_knowledge_hierarchy::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_knowledge_hierarchy_ui::PATH,
        android_knowledge_hierarchy_ui::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_move_history::PATH,
        android_move_history::CONTENTS,
    )?;

    write_source(
        &output_root,
        android_document_transition::PATH,
        android_document_transition::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_note_save_queue::EXIT_SAVE_GATE_PATH,
        android_note_save_queue::EXIT_SAVE_GATE_CONTENTS,
    )?;
    write_source(
        &output_root,
        android_note_persist_debounce::PATH,
        android_note_persist_debounce::CONTENTS,
    )?;

    write_source(
        &output_root,
        android_document_caret::POLICY_PATH,
        android_document_caret::POLICY_CONTENTS,
    )?;
    write_source(
        &output_root,
        android_document_caret::UI_PATH,
        android_document_caret::UI_CONTENTS,
    )?;

    write_source(
        &output_root,
        android_knowledge_navigation::INDEX_PATH,
        android_knowledge_navigation::INDEX_CONTENTS,
    )?;
    write_source(
        &output_root,
        android_knowledge_navigation::UI_PATH,
        android_knowledge_navigation::UI_CONTENTS,
    )?;

    write_source(
        &output_root,
        android_knowledge_compat::POLICY_PATH,
        android_knowledge_compat::POLICY_CONTENTS,
    )?;
    write_source(
        &output_root,
        android_knowledge_compat::EDIT_PATH,
        android_knowledge_compat::EDIT_CONTENTS,
    )?;

    write_base_sources(&output_root, &rendezvous_identity, &bootstrap_public_sync_server_url)?;

    write_source(
        &output_root,
        android_trash_retention::JOB_PATH,
        android_trash_retention::JOB_CONTENTS,
    )?;

    write_source(
        &output_root,
        android_note_collection_recovery::HELPER_PATH,
        android_note_collection_recovery::HELPER_CONTENTS,
    )?;
    write_source(
        &output_root,
        android_knowledge_filters::PATH,
        android_knowledge_filters::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_note_background::PATH,
        android_note_background::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_legal_integration::HELPER_PATH,
        android_legal_integration::HELPER_CONTENTS,
    )?;

    write_source(
        &output_root,
        diagnostics_export_ui::PATH,
        &android_ui_localization::render(
            diagnostics_export_ui::PATH,
            diagnostics_export_ui::CONTENTS,
        ),
    )?;

    write_source(
        &output_root,
        my_account_source::PATH,
        &android_ui_localization::render(my_account_source::PATH, my_account_source::CONTENTS),
    )?;
    write_source(
        &output_root,
        android_ai_workflow::PATH,
        android_ai_workflow::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_ai_image_picker::PATH,
        android_ai_image_picker::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_ai_answer_ui::PATH,
        android_ai_answer_ui::CONTENTS,
    )?;
    write_source(
        &output_root,
        android_ai_answer_ui::BOUNDARY_PATH,
        android_ai_answer_ui::BOUNDARY_CONTENTS,
    )?;
    write_source(
        &output_root,
        my_account_source::AI_CONTROLLER_PATH,
        my_account_source::AI_CONTROLLER_CONTENTS,
    )?;

    write_source(
        &output_root,
        finance_money_source::PATH,
        finance_money_source::CONTENTS,
    )?;

    write_source(
        &output_root,
        android_update_history_source::PATH,
        checked_update_history,
    )?;

    write_source(
        &output_root,
        legal_storage_source::PATH,
        legal_storage_source::CONTENTS,
    )?;
    write_source(
        &output_root,
        legal_storage_source::KNOWLEDGE_EXCLUSIONS_PATH,
        legal_storage_source::KNOWLEDGE_EXCLUSIONS_CONTENTS,
    )?;

    write_source(
        &output_root,
        legal_report_sync_source::PATH,
        legal_report_sync_source::CONTENTS,
    )?;

    write_source(
        &output_root,
        legal_risk_ui_source::PATH,
        legal_risk_ui_source::CONTENTS,
    )?;

    write_source(
        &output_root,
        finance_risk_v2_ui_source::PATH,
        finance_risk_v2_ui_source::CONTENTS,
    )?;

    write_source(
        &output_root,
        remote_sync_source::PATH,
        &render_source(
            remote_sync_source::CONTENTS,
            &rendezvous_identity,
            &bootstrap_public_sync_server_url,
        )?,
    )?;

    write_source(
        &output_root,
        android_knowledge_compat::PATH,
        &android_ui_localization::render(
            android_knowledge_compat::PATH,
            android_knowledge_compat::CONTENTS,
        ),
    )?;

    for source in android_sources::SOURCES {
        let rendered = android_trash_retention::render_manifest(source.path, source.contents)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_game_mode::render_manifest(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        write_source(&output_root, source.path, &rendered)?;
    }

    write_source(
        &output_root,
        android_canvas_ui::PATH,
        &android_ui_localization::render(android_canvas_ui::PATH, android_canvas_ui::CONTENTS),
    )?;

    write_source(
        &output_root,
        android_ui_localization::KOTLIN_PATH,
        android_ui_localization::KOTLIN_CONTENTS,
    )?;
    for &(path, contents) in android_ui_localization::RESOURCES {
        let rendered = android_ui_localization::render_resource(path, contents)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        write_source(&output_root, path, &rendered)?;
    }

    if let Some(android_test_output_root) = android_test_output_root {
        if android_test_output_root.exists() {
            fs::remove_dir_all(&android_test_output_root)?;
        }
        fs::create_dir_all(&android_test_output_root)?;
        for source in kotlin_android_test_sources::SOURCES {
            write_source(
                &android_test_output_root,
                source.path,
                &render_source(
                    source.contents,
                    &rendezvous_identity,
                    &bootstrap_public_sync_server_url,
                )?,
            )?;
        }
    }

    Ok(())
}

// Android only embeds public discovery metadata. CI must never generate a new
// desktop identity or need the desktop service's private signing key.
struct AndroidDiscoveryIdentity {
    public_key_base64: String,
    topic: String,
}

fn public_discovery_identity(key: String) -> io::Result<AndroidDiscoveryIdentity> {
    let topic = gridtimer_native::sync_rendezvous::topic_from_public_key_base64(&key)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    Ok(AndroidDiscoveryIdentity {
        public_key_base64: key,
        topic,
    })
}

fn read_android_discovery_identity() -> io::Result<AndroidDiscoveryIdentity> {
    match env::var("GRID_TIMER_ANDROID_RENDEZVOUS_PUBLIC_KEY") {
        Ok(key) => public_discovery_identity(key),
        Err(env::VarError::NotPresent) if env::var_os("CI").is_none() => {
            let identity = gridtimer_native::sync_rendezvous::ensure_local_rendezvous_identity()
                .map_err(|error| io::Error::new(io::ErrorKind::Other, error))?;
            public_discovery_identity(identity.public_key_base64.clone())
        }
        Err(_) => Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "CI requires the existing Android discovery public key",
        )),
    }
}

// The release build and its pre-signing regression use the same full source
// generation pipeline, including every transform before write_source.
fn write_base_sources(
    output_root: &Path,
    rendezvous_identity: &AndroidDiscoveryIdentity,
    bootstrap_public_sync_server_url: &str,
) -> io::Result<()> {
    for source in kotlin_sources::SOURCES {
        let rendered = render_source(
            source.contents,
            &rendezvous_identity,
            &bootstrap_public_sync_server_url,
        )?;
        let rendered = android_performance_override::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_responsiveness::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = diagnostics_export_backend::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = diagnostics_collection_backend::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = diagnostics_export_ui::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_snapshot_memory::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_backup_availability::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_timer_latency::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_note_latency::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_test_fixes::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_startup_loading::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_privacy_generation::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_timer_action::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_timer_layout::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_note_background::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_local_startup::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_note_save_performance::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_note_save_queue::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_device_timer_sync::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_knowledge_compat::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_canvas_ui::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_rest_bell::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_startup_stream::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        // Consume the verified hydration guard before later screen rewrites
        // change the exact textual anchors of the startup loader.
        let rendered = android_startup_shell::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_history_storage::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_startup_decode::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_note_list_performance::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_ui_localization::render(source.path, &rendered);
        let rendered = android_legal_integration::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_note_collection_recovery::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_sticky_home_summary::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_knowledge_filters::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_ai_workflow::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_sync_failure::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = legal_report_sync_source::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_note_persist_debounce::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_note_persist_preflight::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_cold_start::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_local_read_efficiency::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_image_import_performance::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_trash_retention::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_english_home::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_header_single_row::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_knowledge_save_v2::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_game_mode::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let rendered = android_progressive_startup::render(source.path, &rendered)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        write_source(&output_root, source.path, &rendered)?;
    }
    Ok(())
}

fn render_source(
    contents: &str,
    identity: &AndroidDiscoveryIdentity,
    bootstrap_public_sync_server_url: &str,
) -> io::Result<String> {
    let bootstrap_url_literal = kotlin_string_literal(bootstrap_public_sync_server_url);
    let rendered = contents
        .replace(
            "__GRIDTIMER_RENDEZVOUS_PUBLIC_KEY_BASE64__",
            &identity.public_key_base64,
        )
        .replace("__GRIDTIMER_RENDEZVOUS_TOPIC__", &identity.topic)
        .replace(
            "__GRIDTIMER_RENDEZVOUS_SYNC_PROTOCOL_VERSION__",
            &gridtimer_native::sync_core::SYNC_PROTOCOL_VERSION.to_string(),
        )
        .replace(
            "__GRIDTIMER_BOOTSTRAP_PUBLIC_SYNC_SERVER_URL_LITERAL__",
            &bootstrap_url_literal,
        );
    if rendered.contains("__GRIDTIMER_RENDEZVOUS_")
        || rendered.contains("__GRIDTIMER_BOOTSTRAP_PUBLIC_SYNC_SERVER_URL_")
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unresolved sync discovery source placeholder",
        ));
    }
    Ok(rendered)
}

fn read_bootstrap_public_sync_server_url() -> io::Result<String> {
    let configured_path = env::var_os("GRID_TIMER_PUBLIC_SERVER_URL_FILE")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("LOCALAPPDATA").map(|local_app_data| {
                PathBuf::from(local_app_data)
                    .join("GridTimerSync")
                    .join("sync_public_server_url.txt")
            })
        });
    let Some(path) = configured_path else {
        return Ok(String::new());
    };
    if !path.is_file() {
        return Ok(String::new());
    }
    let raw = fs::read_to_string(&path)?;
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let normalized = gridtimer_native::sync_rendezvous::validate_https_server_url(trimmed)
        .map_err(|error| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "invalid bootstrap public sync URL in {}: {error}",
                    path.display()
                ),
            )
        })?;
    if normalized != trimmed {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "bootstrap public sync URL in {} is not canonical",
                path.display()
            ),
        ));
    }
    Ok(normalized)
}

fn kotlin_string_literal(value: &str) -> String {
    let mut literal = String::with_capacity(value.len() + 2);
    literal.push('"');
    for character in value.chars() {
        match character {
            '\\' => literal.push_str("\\\\"),
            '"' => literal.push_str("\\\""),
            '$' => literal.push_str("\\$"),
            '\n' => literal.push_str("\\n"),
            '\r' => literal.push_str("\\r"),
            '\t' => literal.push_str("\\t"),
            value if value.is_control() => {
                use std::fmt::Write as _;
                write!(&mut literal, "\\u{:04x}", value as u32)
                    .expect("writing to a String cannot fail");
            }
            value => literal.push(value),
        }
    }
    literal.push('"');
    literal
}

fn write_source(output_root: &Path, relative_path: &str, contents: &str) -> io::Result<()> {
    let destination = source_destination(output_root, relative_path);

    if let Some(parent) = destination.parent() {
        fs::create_dir_all(parent)?;
    }

    // Apply the legal workflow last, including the separately emitted screen and tests.
    let contents = android_legal_workflow::render(relative_path, contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_document_caret::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_finance_workspace::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_document_markdown::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_sticky_edit_first::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_document_exit_feedback::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_document_transition::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_document_collection_work::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_document_block_alignment::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_knowledge_navigation::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_knowledge_hierarchy_ui::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_blank_document_lifecycle::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_note_save_failure::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_snapshot_row_read::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_agent_workspace_ui::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_agent_mobile_ux::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_finance_navigation::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_document_image_insertion::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_document_drag_reorder::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let mut contents = android_document_typing_stability::render(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    android_document_typing_stability::project_after_debounce(relative_path, &mut contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = contents
        .replace("十倍率", "tenfold")
        .replace("grid_timer_data_", "tenfold_data_")
        .replace("grid_timer_log_", "tenfold_log_");
    let contents = android_local_read_efficiency::finalize_storage(relative_path, &contents)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let contents = android_ui_localization::finalize_ui(relative_path, &contents);
    fs::write(destination, contents.trim_start())
}

fn source_destination(output_root: &Path, relative_path: &str) -> PathBuf {
    relative_path
        .split('/')
        .fold(output_root.to_path_buf(), |path, segment| {
            path.join(segment)
        })
}

#[cfg(test)]
mod tests {
    #[test]
    fn release_hierarchy_source_includes_the_formatted_pdf_drawing_adapter() {
        use super::android_knowledge_hierarchy_ui as hierarchy;
        let source = hierarchy::render(hierarchy::PATH, hierarchy::CONTENTS).unwrap();
        for token in ["private class WordPrintPages","private suspend fun drawWordLayoutPdf","drawWordLayoutPdf(html)","preserveFormatting = draft == null"] {
            assert!(source.contains(token), "{token}");
        }
        assert!(!source.contains("__WORD_PDF_DRAWING__"));
    }

    #[test]
    fn public_android_discovery_preserves_the_existing_key_and_topic() {
        let key = "B_bNXMMqkLjbwJeFouOFQyODcdzRtjL-ApRdtVEFx14";
        let identity = super::public_discovery_identity(key.to_string()).unwrap();
        assert_eq!(identity.public_key_base64, key);
        assert_eq!(
            identity.topic,
            "2b91568570d864be134fb6392e68d135cde0ea3a60f85166bc1e9d015adfaa49"
        );
        let source = super::render_source(
            "__GRIDTIMER_RENDEZVOUS_PUBLIC_KEY_BASE64__ __GRIDTIMER_RENDEZVOUS_TOPIC__ __GRIDTIMER_BOOTSTRAP_PUBLIC_SYNC_SERVER_URL_LITERAL__",
            &identity,
            "https://example.com",
        ).unwrap();
        assert!(source.contains(key));
        assert!(source.contains(&identity.topic));
        assert!(source.ends_with("\"https://example.com\""));
        assert!(!source.contains("__GRIDTIMER_"));
    }

    #[test]
    fn public_android_discovery_rejects_missing_malformed_or_noncanonical_keys() {
        for key in [
            "",
            "invalid",
            "B_bNXMMqkLjbwJeFouOFQyODcdzRtjL-ApRdtVEFx14=",
            " B_bNXMMqkLjbwJeFouOFQyODcdzRtjL-ApRdtVEFx14",
        ] {
            assert!(super::public_discovery_identity(key.to_string()).is_err());
        }
    }

    #[test]
    fn android_update_history_starts_with_the_release_version() {
        let release_version = gridtimer_native::product_identity::ANDROID_APP_VERSION;
        assert_eq!(
            super::android_update_history_source::LATEST_VERSION,
            release_version
        );
        let history = super::android_update_history_source::CONTENTS
            .split("internal val androidUpdateHistory: List<AndroidUpdateEntry> = listOf(")
            .nth(1)
            .expect("generated Android history list");
        let first_version = history
            .split("version = \"")
            .nth(1)
            .and_then(|value| value.split('"').next())
            .expect("first Android history entry version");
        assert_eq!(first_version, release_version);
    }

    #[test]
    fn production_base_source_pipeline_generates_release_editor_and_database() {
        use std::{fs, time::{SystemTime, UNIX_EPOCH}};
        let root = std::env::temp_dir().join(format!(
            "tenrate-sourcegen-{}-{}", std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        let identity = super::public_discovery_identity(
            "B_bNXMMqkLjbwJeFouOFQyODcdzRtjL-ApRdtVEFx14".to_owned()
        ).unwrap();
        let generated = (|| -> std::io::Result<()> {
            // This is the exact release path, not a hand-selected subset of
            // transforms. 3.0.2.37 passed unit tests yet failed this path.
            super::write_base_sources(&root, &identity, "")?;
            let editor = fs::read_to_string(super::source_destination(
                &root, super::android_document_typing_stability::SCREEN
            ))?;
            assert_eq!(editor.matches("onCompositionCommit: () -> Unit,").count(), 1);
            assert_eq!(editor.matches("onCompositionCommit = {").count(), 1);
            assert!(editor.contains("onCompositionCommit()"));
            assert!(!editor.contains("onTextChanged(textFieldState.copy(composition = null))"));
            assert!(editor.contains("document_body_cursor_"));
            assert!(editor.contains("KeyboardOptions(autoCorrect = false)"));
            assert_eq!(editor.matches(".auditBodyBeforeIme(preImeKeyCounts)").count(), 1);
            assert!(editor.contains("if (counts == null) return this"));
            let audit = editor.split_once("private fun Modifier.auditBodyBeforeIme(").unwrap().1;
            let pre_ime = audit.split("return onPreInterceptKeyBeforeSoftKeyboard { event ->").nth(1).unwrap()
                .split("\n}").next().unwrap();
            assert!(pre_ime.contains("ACTION_DOWN -> counts[0]++"));
            assert!(pre_ime.contains("ACTION_UP -> counts[1]++"));
            assert!(pre_ime.trim_end().ends_with("false\n    }"));
            assert!(editor.contains("preImeBodyDowns="));
            // 3.0.2.118 regression: the early typing fixture does not run
            // project_after_debounce. Only the release pipeline owns the
            // complete workspace/restore gates and the final draft projection.
            let capture_marker = "fun captureLiveDocumentDraft(): NoteEntry {";
            assert_eq!(editor.matches(capture_marker).count(), 1,
                "Release editor must have exactly one live draft capture");
            let (before_capture, after_capture) = editor.split_once(capture_marker)
                .expect("Run project_after_debounce in the release source pipeline");
            assert!(!before_capture.contains("captureLiveDocumentDraft()"),
                "Declare the live draft before any caller");
            let (capture, consumers) = after_capture.split_once("\n    }")
                .expect("Live draft capture body");
            assert!(capture.contains("pinned = pinned, folderId = folderId"));
            assert!(capture.contains("blocks = materializedTextBlocks()"));
            assert!(capture.contains("title = titleText"));
            assert!(capture.contains("accentSeed = accentSeed"));
            let (autosave, preview) = consumers.split_once("val previewNote by remember(editorSession)")
                .expect("Preview must use the live draft projection");
            assert!(autosave.contains("val draft = captureLiveDocumentDraft()"));
            assert!(autosave.contains("folderId == draft.folderId"));
            assert!(!autosave.contains("folderId == base.folderId"));
            assert!(autosave.contains("materializedTextBlocks() == draft.document.blocks"));
            assert!(preview.contains("val draft = captureLiveDocumentDraft()"));
            assert!(preview.contains("draft.document.toStorageContent()"));
            // The production editor and its Activity must both expose the
            // non-consuming aggregate; the body focus boundary is distinct
            // from the whole-session counter (numeric titles are allowed).
            let activity = fs::read_to_string(root.join("com/ofairyo/gridtimer/MainActivity.kt"))?;
            assert_eq!(activity.matches("override fun dispatchKeyEvent(").count(), 1);
            assert!(activity.contains("EmulatorNumericInputAudit.observe(event)\n        return super.dispatchKeyEvent(event)"));
            assert!(activity.contains("if (enabled && event.action == android.view.KeyEvent.ACTION_DOWN"));
            assert!(activity.contains("if (owner != block) return"));
            assert!(editor.contains("windowBodyAudit?.focused(block.id)"));
            assert!(editor.contains("windowBodyAudit?.blurred(block.id)"));
            assert!(editor.contains("bodyFocusedActivityNumericDowns="));
            assert!(editor.contains("activitySessionNumericDowns="));
            // The actual release pipeline must preserve the insertion action
            // when attachment support and the image insertion transform compose.
            assert_eq!(editor.matches("onInsertAfter = { insertTextBlockAfter(block.id) }").count(), 1);
            assert!(editor.contains(".clickable(onClick = onInsertAfter)"));
            assert!(editor.contains(r#"modifier = Modifier.documentControlTarget("document_insert"), onClick = onOpenInsert"#));
            assert!(editor.contains(r#"Modifier.weight(1f).documentControlTarget("document_insert_commands")"#));
            assert!(editor.contains(r#"if (command.key == "file") Modifier.documentControlTarget("document_insert_file")"#));
            assert!(editor.contains(r#"onPickFile?.let { DocumentInsertCommand("file", "#));
            assert!(editor.contains("onPickFile = if (note.encryption == null)"));
            let db = fs::read_to_string(root.join("com/ofairyo/gridtimer/data/AppStateDatabase.kt"))?;
            assert!(db.contains("snapshot_history_header_guard"));
            assert!(db.contains("storage_encoding ASC, id ASC"));
            assert!(db.contains("verifyNativeSnapshotRows(workspaceKey)"));
            // The migration producer must use the pinned payload reader for
            // both source and readback, even after its transaction shape changes.
            let background = db.split_once("fun compactHistoryBatch(").unwrap().1
                .split_once("\n    }\n").unwrap().0;
            assert!(background.contains("compactHistoryRow(database, workspaceKey, id, manual = false)"));
            let manual = db.split_once("fun advanceStorageSweep(").unwrap().1
                .split_once("\n    }\n").unwrap().0;
            assert!(manual.contains("compactHistoryRow(db, workspaceKey, id, manual = true)"));
            assert!(manual.contains("check(db.inTransaction())"));
            let compaction = db.split_once("private fun compactHistoryRow(").unwrap().1
                .split_once("\n    }\n").unwrap().0;
            assert!(compaction.contains("database.querySnapshotRows(HISTORY_TABLE, HISTORY_QUERY_COLUMNS"));
            assert!(compaction.contains("NativeSnapshotVerifier.publishHistoryChunks(database, workspaceKey, id,"));
            assert!(db.contains("if (oldVersion < 11) NativeSnapshotVerifier.installHistoryChunkSchema(database)"));
            let publish = db.split_once("fun publishHistoryChunks(").unwrap().1.split_once("fun readPersistedHistoryChunks(").unwrap().0;
            assert!(publish.find("check(restored.contentEquals(raw))").unwrap() < publish.find("put(\"storage_encoding\", 2)").unwrap());
            assert!(db.contains("materializeBackupHistory(database)"));
            assert!(db.contains("PRAGMA app_state_backup.user_version=10"));
            assert!(compaction.contains("val roundTrip = database.querySnapshotRows(HISTORY_TABLE, arrayOf(\"app_data_json\")"));
            assert!(!compaction.contains("val roundTrip = database.rawQuery("));
            // Read-only quarantined-current visitor must never reserve a writer on API 35+.
            assert!(db.contains("null, null, \"quarantined_at_epoch_millis DESC, id DESC\", readOnlyCursor = true"));
            assert!(db.contains("(isReadOnly || readOnlyCursor)"));
            assert!(db.contains("val ownsTransaction = !inTransaction() && (!isReadOnly || pinReadOnly)"));
            assert!(!compaction.contains("readOnlyCursor = true"));
            let screen = fs::read_to_string(root.join("com/ofairyo/gridtimer/ui/GridTimerScreen.kt"))?;
            let dock = screen.split_once("private fun HomeNavigationDock(").unwrap().1
                .split_once("\n}\n").unwrap().0;
            assert_eq!(dock.matches("CompositingStrategy.Offscreen").count(), 1);
            assert!(dock.contains("modifier = if (selectedDestination == HomeNavigationDestination.NOTEBOOK || selectedDestination == HomeNavigationDestination.BOARD)\n            modifier.graphicsLayer {"));
            assert!(dock.contains("} else modifier,\n        shape = RoundedCornerShape(32.dp)"));
            assert!(dock.contains("activeCount > 0 && selectedDestination != HomeNavigationDestination.NOTEBOOK"));
            let sticky = fs::read_to_string(root.join("com/ofairyo/gridtimer/ui/SmartisanNoteUi.kt"))?;
            assert!(sticky.contains("fun authoredBody(document: NoteDocument)"));
            Ok(())
        })();
        let _ = fs::remove_dir_all(&root);
        generated.expect("all production base sources must generate before signing");
    }

    #[test]
    fn performance_override_is_applied_before_sources_are_written() {
        let generator = include_str!("gridtimer_sourcegen.rs");
        let base_sources = generator
            .find("for source in kotlin_sources::SOURCES")
            .expect("base Kotlin source loop");
        let override_render = generator
            .find("android_performance_override::render(source.path, &rendered)")
            .expect("checked Android performance override");
        let source_write = generator[override_render..]
            .find("write_source(&output_root, source.path, &rendered)")
            .map(|offset| override_render + offset)
            .expect("base Kotlin source write");
        assert!(base_sources < override_render);
        assert!(override_render < source_write);
    }
}
