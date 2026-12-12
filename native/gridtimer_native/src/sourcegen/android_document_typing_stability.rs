// v3.0.3.42 - Complete a visible keyboard dismissal before leaving the editor.
// v3.0.3.39 - Keep unclassified virtual digit presses in the same edit stream.
// v3.0.3.34 - Route plain hardware digits through the live field before IME dispatch.
// v3.0.2.120 - Distinguish activity dispatch from body preview input without consuming any key.
// v3.0.2.119 - Verify late draft projection in the actual release pipeline, not the early transform fixture.
// v3.0.2.118 - One live draft snapshot for autosave and explicit document actions.
// v3.0.2.111 - Measure emulator input at the physical-key boundary and preserve pre-edit undo content.
// v3.0.2.110 - Read the live field directly at the leaf editor and avoid rebuilding Markdown derivations on each key.
// v3.0.2.85 - Authorize editor input and merge against live block identity and selection.
// v3.0.2.65 - Invalidate stale save receipts in the text input event and verify live captured content.
// v3.0.2.38 - Compose component-local hook and production source-generation regression.
// v3.0.2.37 - Current editor state owns composition, exact selection evidence, same-instant timer comparison.
// v3.0.2.13 - Retain exact autosave receipts for the full-entry exit guard.
//! Android document editing: keep keystrokes stationary and avoid phantom heading blocks.
//! This Rust source transform runs after the document drag and caret transforms.

pub const SCREEN: &str = "com/ofairyo/gridtimer/ui/NoteDocumentEditor.kt";

fn replace_once(source: &mut String, before: &str, after: &str) -> Result<(), String> {
    let count = source.matches(before).count();
    if count != 1 {
        return Err(format!("document typing stability: expected one anchor, found {count}: {before}"));
    }
    *source = source.replacen(before, after, 1);
    Ok(())
}

fn replace_between(
    source: &mut String,
    opening: &str,
    closing: &str,
    before: &str,
    after: &str,
) -> Result<(), String> {
    let from = source.find(opening).ok_or_else(|| format!("missing section start: {opening}"))?;
    let to = source[from..].find(closing)
        .map(|offset| from + offset)
        .ok_or_else(|| format!("missing section end: {closing}"))?;
    let mut section = source[from..to].to_owned();
    replace_once(&mut section, before, after)?;
    source.replace_range(from..to, &section);
    Ok(())
}

pub fn render(path: &str, input: &str) -> Result<String, String> {
    if path != SCREEN {
        return Ok(input.to_owned());
    }
    let mut source = input.to_owned();

    // A selection-only or heading transformation must not clear every sibling
    // TextFieldValue, IME composition, cursor and focus through applyDraftState.
    replace_between(
        &mut source,
        "    fun applyActiveTextAction(action: NoteTextAction): Boolean {",
        "    val activeTextFieldValue =",
        "        beginEditing(requestBodyFocus = true)",
        "        beginEditing()",
    )?;
    replace_between(
        &mut source,
        "    fun applyActiveTextAction(action: NoteTextAction): Boolean {",
        "    val activeTextFieldValue =",
        r#"        recordChange(currentDraftState().copy(blocks = nextBlocks))
        textFieldStates[textUpdate.first] = textUpdate.second
        return true"#,
        r#"        val before = currentDraftState()
        if (nextBlocks != before.blocks) {
            pushUndoState(before)
            redoStack.clear()
            blocks = nextBlocks
            resetTextEditBatch()
        }
        textFieldStates[textUpdate.first] = textUpdate.second
        // No new block was created: don't request a second list-level jump.
        pendingFocusBlockId = null
        return true"#,
    )?;

    // Inserting H1/H2 into an empty current block should reuse that block.
    // Keep explicitly written blank lines and nonempty paragraphs untouched.
    replace_once(
        &mut source,
        "    fun insertTranscriptionBlock(result: NoteMediaTranscriptionResult) {",
        r#"    fun insertHeadingAtActive(prefix: String) {
        val id = activeTextBlockId ?: run {
            insertTextBlockAfterActive(prefix)
            return
        }
        val index = blocks.indexOfFirst { it.id == id && it.type == NoteBlockType.TEXT }
        val field = textFieldStates[id]
        val text = field?.text ?: blocks.getOrNull(index)?.text
        if (index < 0 || text?.isEmpty() != true || field?.composition != null) {
            insertTextBlockAfterActive(prefix)
            return
        }
        beginEditing()
        val before = currentDraftState()
        val updated = before.blocks.toMutableList()
        updated[index] = updated[index].copy(text = prefix)
        pushUndoState(before)
        redoStack.clear()
        blocks = updated
        resetTextEditBatch()
        textFieldStates[id] = TextFieldValue(prefix, TextRange(prefix.length))
        pendingFocusBlockId = id
    }

    fun insertTranscriptionBlock(result: NoteMediaTranscriptionResult) {"#,
    )?;
    replace_once(
        &mut source,
        r###"if (!applyActiveTextAction(NoteTextAction.HEADING)) insertTextBlockAfterActive("# ")"###,
        r###"if (!applyActiveTextAction(NoteTextAction.HEADING)) insertHeadingAtActive("# ")"###,
    )?;
    replace_once(
        &mut source,
        r###"onAddHeadingOne = { insertTextBlockAfterActive("# ") }"###,
        r###"onAddHeadingOne = { insertHeadingAtActive("# ") }"###,
    )?;
    replace_once(
        &mut source,
        r###"onAddHeadingTwo = { insertTextBlockAfterActive("## ") }"###,
        r###"onAddHeadingTwo = { insertHeadingAtActive("## ") }"###,
    )?;

    // The drag grip is not a 44dp-high text line. Smaller minimum height and
    // text-local centering let the intrinsic line height determine block size.
    replace_between(
        &mut source,
        "private fun DocumentCanvasBlock(",
        "private fun DocumentInlineField(",
        ".padding(vertical = 4.dp),",
        ".padding(vertical = if (block.type == NoteBlockType.TEXT) 2.dp else 4.dp),",
    )?;
    replace_between(
        &mut source,
        "private fun DocumentCanvasBlock(",
        "private fun DocumentInlineField(",
        ".size(width = 34.dp, height = 44.dp)",
        ".size(width = 34.dp, height = if (block.type == NoteBlockType.TEXT) 30.dp else 44.dp)",
    )?;
    replace_between(
        &mut source,
        "private fun DocumentCanvasBlock(",
        "private fun DocumentInlineField(",
        ".heightIn(min = 52.dp)",
        ".heightIn(min = 36.dp)",
    )?;
    replace_between(
        &mut source,
        "private fun DocumentCanvasBlock(",
        "private fun DocumentInlineField(",
        ".weight(1f)\n                    .padding(end = 8.dp),\n                verticalArrangement = Arrangement.spacedBy(8.dp)",
        ".weight(1f)\n                    .padding(end = 8.dp),\n                verticalArrangement = Arrangement.spacedBy(4.dp)",
    )?;
    // Keep a little rhythm between paragraphs, without an extra blank row.
    replace_once(
        &mut source,
        "contentPadding = PaddingValues(start = 20.dp, top = 4.dp, end = 20.dp, bottom = 12.dp),\n            verticalArrangement = Arrangement.spacedBy(6.dp)",
        "contentPadding = PaddingValues(start = 20.dp, top = 4.dp, end = 20.dp, bottom = 12.dp),\n            verticalArrangement = Arrangement.spacedBy(3.dp)",
    )?;
    Ok(source)
}

// Apply to the fully assembled editor, after its workspace handoff and restore gates.
pub fn project_after_debounce(path: &str, source: &mut String) -> Result<(), String> {
    if path == "com/ofairyo/gridtimer/MainActivity.kt" {
        replace_once(source, "class MainActivity : AppCompatActivity() {", ACTIVITY_INPUT_AUDIT)?;
        return Ok(());
    }
    if path != SCREEN { return Ok(()); }
    let effect = source.find("        if (hierarchyHandedOff || isSavingDraft || pendingRevisionRestore != null) return@LaunchedEffect")
        .ok_or("missing document autosave effect")?;
    let start = source[effect..].find("        if (editorSession.canLeaveUnmodified(")
        .map(|index| effect + index).ok_or("missing document autosave entry guard")?;
    let end = source[start..].find("    val lastDurableExitDraft = editorSession.lastDurableExitDraft")
        .map(|index| start + index).ok_or("missing document autosave boundary")?;
    source.replace_range(start..end, AUTOSAVE_AND_PREVIEW);
    // Declare the single live capture before its first caller. Use the
    // current draft fields, not the last published NoteEntry properties.
    let effect = source[..start].rfind("    LaunchedEffect(")
        .ok_or("missing autosave effect for live draft capture")?;
    source.insert_str(effect, LIVE_DOCUMENT_DRAFT);
    replace_once(source, "import androidx.compose.ui.semantics.semantics\n",
        "import androidx.compose.ui.semantics.semantics\nimport androidx.compose.ui.semantics.testTag\nimport androidx.compose.ui.semantics.testTagsAsResourceId\n")?;
    replace_once(source, "modifier = Modifier.weight(1f).onSizeChanged { editorViewportHeightPx = it.height },",
        "modifier = Modifier.weight(1f).documentSaveReceipt(saveState).onSizeChanged { editorViewportHeightPx = it.height },")?;
    let helper = "private fun NoteDocument.ensureEditableBlocks(): NoteDocument {";
    replace_once(source, helper, &format!(r#"@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)
private fun Modifier.documentControlTarget(id: String): Modifier = semantics {{
    testTagsAsResourceId = true
    testTag = id
}}

private fun Modifier.documentSaveReceipt(state: DocumentEditorSaveState): Modifier =
    documentControlTarget("document_save_${{state.name.lowercase()}}")

{helper}"#))?;
    replace_once(source,
        r#"DocumentToolbarAction("插入", "＋", accent, onClick = onOpenInsert)"#,
        r#"DocumentToolbarAction("插入", "＋", accent, modifier = Modifier.documentControlTarget("document_insert"), onClick = onOpenInsert)"#)?;
    replace_between(source, "private fun DocumentToolbarAction(", "private fun DocumentInsertCommandDialog(",
        "    enabled: Boolean = true,", "    enabled: Boolean = true,\n    modifier: Modifier = Modifier,")?;
    replace_between(source, "private fun DocumentToolbarAction(", "private fun DocumentInsertCommandDialog(",
        "        modifier = Modifier\n", "        modifier = modifier\n")?;
    replace_between(source, "private fun DocumentInsertCommandDialog(", "private fun DocumentCommandRow(",
        "modifier = Modifier.weight(1f),",
        r#"modifier = Modifier.weight(1f).documentControlTarget("document_insert_commands"),"#)?;
    replace_once(source,
        "            .clickable(onClick = onClick)\n            .padding(horizontal = 12.dp, vertical = 10.dp),",
        r#"            .then(if (command.key == "file") Modifier.documentControlTarget("document_insert_file") else Modifier)
            .clickable(onClick = onClick)
            .padding(horizontal = 12.dp, vertical = 10.dp),"#)?;
    // Read the snapshot-map value at the leaf, not the parent LazyColumn
    // item invocation. A field invalidation can recompose the BasicTextField
    // directly and cannot feed it a previously captured parent projection.
    replace_once(source,
        "                textFieldState = textFieldStates[block.id] ?: TextFieldValue(block.text),",
        "                readTextFieldState = { textFieldStates[block.id] ?: TextFieldValue(block.text) },")?;
    replace_between(source, "private fun DocumentCanvasBlock(", "private fun DocumentInlineField(",
        "    textFieldState: TextFieldValue,",
        "    readTextFieldState: () -> TextFieldValue,")?;
    replace_between(source, "private fun DocumentCanvasBlock(", "private fun DocumentInlineField(",
        "    val focusWorkspaceKey = LocalNoteMediaWorkspaceKey.current",
        "    val textFieldState = readTextFieldState()\n    val focusWorkspaceKey = LocalNoteMediaWorkspaceKey.current")?;
    // Raw Markdown/source text is authoritative. Predictive autocorrection on
    // Enter previously changed the literal heading (StableHeading -> Stable heading).
    // Use the Compose 1.6 KeyboardOptions API from the pinned BOM.
    replace_once(source, "                            value = textFieldState,\n                            onValueChange = onTextChanged,",
        "                            value = textFieldState,\n                            keyboardOptions = androidx.compose.foundation.text.KeyboardOptions(autoCorrect = false),\n                            onValueChange = onTextChanged,")?;
    // The editor owns the latest TextFieldValue; a block's recomposed value is
    // only a projection. Focus loss must never replay that potentially stale
    // projection, especially after splitting a block or finishing an IME edit.
    replace_once(source, "                onFocused = { activeTextBlockId = block.id },",
        r#"                onFocused = { activeTextBlockId = block.id },
                onCompositionCommit = {
                    windowBodyAudit?.blurred(block.id)
                    if (documentTransitionActive && !isSavingDraft) {
                        val latest = textFieldStates[block.id]
                        if (latest?.composition != null) {
                            textFieldStates[block.id] = latest.copy(composition = null)
                            updateTextBlock(block.id, latest.text)
                        }
                    }
                },"#)?;
    // Image insertion and drag reorder legitimately extend the parameter list.
    // Only the stable focus parameter inside this component owns the new hook.
    replace_between(source, "private fun DocumentCanvasBlock(", "private fun DocumentInlineField(",
        "    onFocused: () -> Unit,\n",
        "    onFocused: () -> Unit,\n    onCompositionCommit: () -> Unit,\n")?;
    replace_once(source, "                                    } else if (textFieldState.composition != null) {\n                                        onTextChanged(textFieldState.copy(composition = null))\n                                    }",
        "                                    } else {\n                                        onCompositionCommit()\n                                    }")?;
    // Observe even the presses handled directly by the focused field. Keep
    // the optional emulator counters independent of production key routing.
    replace_once(source, "import androidx.compose.ui.input.key.onPreviewKeyEvent",
        "import androidx.compose.ui.input.key.onPreInterceptKeyBeforeSoftKeyboard\nimport androidx.compose.ui.input.key.onPreviewKeyEvent")?;
    replace_once(source, "import androidx.compose.foundation.layout.imePadding\n",
        "import androidx.compose.foundation.layout.imePadding\nimport androidx.compose.foundation.layout.ime\n")?;
    source.push_str(r#"
// A completed hardware Back press can close one visible keyboard, never
// both the keyboard and the page. The existing BackHandler owns page exit.
internal class DocumentKeyboardBack {
    private var pressedAt: Long? = null
    fun begin(time: Long, visible: Boolean, field: TextFieldValue): Boolean {
        pressedAt = time.takeIf { visible && field.composition == null && field.selection.collapsed }
        return pressedAt != null
    }
    fun owns(time: Long): Boolean = pressedAt == time
    fun release(time: Long, cancelled: Boolean, field: TextFieldValue): Boolean {
        if (!owns(time)) return false
        pressedAt = null
        return !cancelled && field.composition == null && field.selection.collapsed
    }
}

@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class, androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
@Composable
private fun Modifier.dismissDocumentKeyboard(read: () -> TextFieldValue, audit: Boolean): Modifier {
    val focus = LocalFocusManager.current
    val keyboard = LocalSoftwareKeyboardController.current
    val density = LocalDensity.current
    val insets = WindowInsets.ime
    val active = LocalDocumentTransitionActive.current
    val press = remember(active) { DocumentKeyboardBack() }
    return onPreInterceptKeyBeforeSoftKeyboard { event ->
        val key = event.nativeKeyEvent
        if (!active || key.keyCode != android.view.KeyEvent.KEYCODE_BACK ||
            !key.hasNoModifiers() || key.flags and android.view.KeyEvent.FLAG_SOFT_KEYBOARD != 0
        ) return@onPreInterceptKeyBeforeSoftKeyboard false
        when (key.action) {
            android.view.KeyEvent.ACTION_DOWN -> {
                if (key.repeatCount != 0) press.owns(key.downTime)
                else press.begin(key.downTime, insets.getBottom(density) > 0, read())
            }
            android.view.KeyEvent.ACTION_UP -> {
                if (!press.owns(key.downTime)) return@onPreInterceptKeyBeforeSoftKeyboard false
                if (press.release(key.downTime, key.isCanceled, read())) {
                    keyboard?.hide()
                    focus.clearFocus(force = true)
                    if (audit) android.util.Log.i("NoteSaveLatency", "phase=document_keyboard_dismissed")
                }
                true
            }
            else -> false
        }
    }
}

@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)
private fun Modifier.auditBodyBeforeIme(counts: LongArray?): Modifier {
    if (counts == null) return this
    return onPreInterceptKeyBeforeSoftKeyboard { event ->
        val key = event.nativeKeyEvent
        if (key.keyCode in android.view.KeyEvent.KEYCODE_0..android.view.KeyEvent.KEYCODE_9) {
            when (key.action) {
                android.view.KeyEvent.ACTION_DOWN -> counts[0]++
                android.view.KeyEvent.ACTION_UP -> counts[1]++
            }
        }
        false
    }
}

// A direct text event stream can contain letters, spaces and digits in the
// same burst. Sending one half through the IME and committing the other half
// here can reorder callbacks and overwrite the latest selection. Soft input,
// physical keyboard composition, dead keys and shortcuts remain IME-owned.
internal fun directDocumentEdit(
    live: TextFieldValue, source: Int, virtual: Boolean, soft: Boolean,
    plain: Boolean, shifted: Boolean, keyCode: Int, value: Int
): TextFieldValue? {
    if (soft || live.composition != null) return null
    val keyboard = android.view.InputDevice.SOURCE_KEYBOARD
    val fromKeyboard = (source and keyboard) == keyboard
    val number = plain && value in '0'.code..'9'.code &&
        keyCode in android.view.KeyEvent.KEYCODE_0..android.view.KeyEvent.KEYCODE_9
    // Android can deliver a coherent numeric key event with no declared source.
    // Limit this case to the virtual device and an exact key/character pair.
    val unclassifiedDigit = source == android.view.InputDevice.SOURCE_UNKNOWN &&
        virtual && number && keyCode - android.view.KeyEvent.KEYCODE_0 == value - '0'.code
    val directText = virtual && (plain || shifted) && value in ' '.code..'~'.code
    if (!unclassifiedDigit && !(fromKeyboard && (directText || number))) return null
    val from = live.selection.min
    val next = live.text.replaceRange(from, live.selection.max, value.toChar().toString())
    return TextFieldValue(next, TextRange(from + 1))
}

@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)
private fun Modifier.bodyDirectKeys(
    counts: LongArray?,
    read: () -> TextFieldValue,
    change: (TextFieldValue) -> Unit
): Modifier = onPreInterceptKeyBeforeSoftKeyboard { event ->
    val key = event.nativeKeyEvent
    if (key.action != android.view.KeyEvent.ACTION_DOWN || key.isCanceled)
        return@onPreInterceptKeyBeforeSoftKeyboard false
    val next = directDocumentEdit(read(), key.source,
        key.deviceId == android.view.KeyCharacterMap.VIRTUAL_KEYBOARD,
        key.flags and android.view.KeyEvent.FLAG_SOFT_KEYBOARD != 0,
        key.hasNoModifiers(), key.hasModifiers(android.view.KeyEvent.META_SHIFT_ON),
        key.keyCode, key.unicodeChar) ?: return@onPreInterceptKeyBeforeSoftKeyboard false
    change(next)
    if (counts != null && key.keyCode in android.view.KeyEvent.KEYCODE_0..android.view.KeyEvent.KEYCODE_9) {
        counts[2]++
        if (key.source == android.view.InputDevice.SOURCE_UNKNOWN) counts[3]++
    }
    true
}
"#);
    // Observe the physical input boundary without consuming or replaying keys.
    replace_once(source, "                onFocused = { activeTextBlockId = block.id },",
        "                onFocused = { activeTextBlockId = block.id; windowBodyAudit?.focused(block.id) },\n                preImeKeyCounts = preImeKeyCounts,\n                onNumericKeyDown = { if (auditPhysicalKeys) editorPhysicalKeyDowns[0]++ },")?;
    replace_between(source, "private fun DocumentCanvasBlock(", "private fun DocumentInlineField(",
        "    onCompositionCommit: () -> Unit,",
        "    onCompositionCommit: () -> Unit,\n    preImeKeyCounts: LongArray?,\n    onNumericKeyDown: () -> Unit,")?;
    replace_between(source, "private fun DocumentCanvasBlock(", "private fun DocumentInlineField(",
        "                                .onPreviewKeyEvent { event ->",
        r#"                                .auditBodyBeforeIme(preImeKeyCounts)
                                .dismissDocumentKeyboard(readTextFieldState, preImeKeyCounts != null)
                                .bodyDirectKeys(preImeKeyCounts, readTextFieldState, onTextChanged)
                                .onPreviewKeyEvent { event ->
                                    if (event.type == KeyEventType.KeyDown &&
                                        event.nativeKeyEvent.keyCode in android.view.KeyEvent.KEYCODE_0..android.view.KeyEvent.KEYCODE_9) {
                                        onNumericKeyDown()
                                    }"#)?;
    replace_once(source,
        r#"        android.util.Log.i("NoteSaveLatency", "phase=document_exit_requested")"#,
        r#"        android.util.Log.i("NoteSaveLatency", "phase=document_exit_requested")
        if (auditPhysicalKeys) android.util.Log.i("NoteSaveLatency",
            "phase=document_exit_input_boundary numericKeyDowns=${editorPhysicalKeyDowns[0]} " +
                "bodyFocusedActivityNumericDowns=${windowBodyAudit?.count() ?: -1L} " +
                "preImeBodyDowns=${preImeKeyCounts?.get(0)} preImeBodyUps=${preImeKeyCounts?.get(1)} " +
                "directDigits=${preImeKeyCounts?.get(2)} unclassifiedDigits=${preImeKeyCounts?.get(3)} " +
                "bodyFocusSegments=${windowBodyAudit?.segments ?: 0} " +
                "activitySessionNumericDowns=${com.ofairyo.gridtimer.EmulatorNumericInputAudit.numericDowns - activityInputBaseline}")"#)?;
    // Hardware Backspace must be authorized by the live editor field, not
    // the block's last composed selection. Reject events from removed blocks.
    replace_once(source, "                onMergeBackward = { mergeTextBlockBackward(block.id) },",
        r#"                onMergeBackward = {
                    val live = textFieldStates[block.id]
                    if (!documentTransitionActive || isSavingDraft || live == null ||
                        live.composition != null || !live.selection.collapsed ||
                        live.selection.start != 0) false
                    else mergeTextBlockBackward(block.id)
                },"#)?;
    replace_once(source, "                    activeTextBlockId = block.id\n                    val previous = textFieldStates[block.id] ?: TextFieldValue(block.text)",
        r#"                    // A queued IME callback for a removed block cannot recreate
                    // its field or switch the active editor back to a dead block.
                    if (blocks.none { it.id == block.id && it.type == NoteBlockType.TEXT }) return@textChange
                    activeTextBlockId = block.id
                    val previous = textFieldStates[block.id] ?: TextFieldValue(block.text)"#)?;
    // Expose only offsets/length, not contents, via the existing semantics ID
    // system. The field itself remains the authority for accessibility text.
    replace_once(source, "                                .onFocusChanged { focusState ->\n                                    caretVisibility.focused = focusState.isFocused",
        r#"                                .semantics {
                                    testTag = "document_body_cursor_${textFieldState.selection.start}_${textFieldState.selection.end}_${textFieldState.text.length}_${if (textFieldState.composition == null) "committed" else "composing"}"
                                }
                                .onFocusChanged { focusState ->
                                    caretVisibility.focused = focusState.isFocused"#)?;
    replace_once(source, "encrypted = previewNote.encryption != null,", "encrypted = note.encryption != null,")?;
    replace_between(source, "            DocumentCanvasBlock(", "                active = ",
        "note = previewNote,", "note = note,")?;
    replace_once(source, "    fun ensureTextStates(currentBlocks: List<NoteBlock>) {",
        r#"    val reconciledBlocks = remember(editorSession) { java.util.concurrent.atomic.AtomicReference<List<NoteBlock>?>() }
    val lastTextIndex = remember(editorSession) { intArrayOf(-1) }
    // Emulator-only aggregate: no key values, text, IDs or per-key logging.
    val auditPhysicalKeys = remember { com.ofairyo.gridtimer.EmulatorNumericInputAudit.enabled }
    val editorPhysicalKeyDowns = remember(editorSession) { longArrayOf(0L) }
    val preImeKeyCounts = remember(editorSession) { if (auditPhysicalKeys) LongArray(4) else null }
    val activityInputBaseline = remember(editorSession) { com.ofairyo.gridtimer.EmulatorNumericInputAudit.numericDowns }
    val windowBodyAudit = remember(editorSession) {
        if (auditPhysicalKeys) com.ofairyo.gridtimer.EmulatorBodyInputWindow() else null
    }

    fun ensureTextStates(currentBlocks: List<NoteBlock>) {"#)?;
    replace_once(source, "    LaunchedEffect(blocks) {\n        ensureTextStates(blocks)\n    }",
        r#"    LaunchedEffect(blocks) {
        if (reconciledBlocks.get() !== blocks) {
            ensureTextStates(blocks)
            reconciledBlocks.set(blocks)
        }
    }"#)?;
    replace_between(source, "    fun updateTextBlock(", "    fun insertBlockAfterActive(",
        "        val index = blocks.indexOfFirst { block -> block.id == blockId && block.type == NoteBlockType.TEXT }",
        r#"        val cached = lastTextIndex[0]
        val index = if (blocks.getOrNull(cached)?.let { it.id == blockId && it.type == NoteBlockType.TEXT } == true) cached
            else blocks.indexOfFirst { it.id == blockId && it.type == NoteBlockType.TEXT }.also { lastTextIndex[0] = it }"#)?;
    // The live field is already updated when the text-block callback runs.
    // Reconstruct the previous committed text for the undo batch; never store
    // the just-entered text as the state that Undo is supposed to restore.
    replace_between(source, "    fun updateTextBlock(", "    fun insertBlockAfterActive(",
        "            pushUndoState()",
        r#"            val prior = currentDraftState()
            val committed = blocks[index]
            val selection = prior.selections[blockId]
            val previousSelection = TextRange(
                (selection?.start ?: committed.text.length).coerceIn(0, committed.text.length),
                (selection?.end ?: committed.text.length).coerceIn(0, committed.text.length)
            )
            pushUndoState(prior.copy(
                blocks = prior.blocks.map { if (it.id == blockId) committed else it },
                selections = prior.selections + (blockId to previousSelection)
            ))"#)?;
    // An IME edit and a previous asynchronous save callback can arrive
    // before the next composition/effect. Invalidate the old receipt in the
    // input event itself, not only when the debounce effect starts.
    replace_between(source, "    fun updateTextBlock(", "    fun insertBlockAfterActive(",
        "        blocks = nextBlocks",
        "        saveRequestGeneration += 1L\n        saveState = DocumentEditorSaveState.SAVING\n        reconciledBlocks.compareAndSet(blocks, nextBlocks)\n        blocks = nextBlocks")?;
    replace_between(source, "    fun recordTitleChange(", "    fun updateBlock(",
        "        titleText = nextTitle",
        "        saveRequestGeneration += 1L\n        saveState = DocumentEditorSaveState.SAVING\n        titleText = nextTitle")?;
    Ok(())
}

// Counts are main-thread, process-local and emulator-only. No text or individual
// key values are retained. Activity dispatch is downstream of system/IME
// routing; it is not proof that every injected key reached the app window.
const ACTIVITY_INPUT_AUDIT: &str = r#"internal object EmulatorNumericInputAudit {
    val enabled = android.os.Build.HARDWARE == "ranchu" || android.os.Build.HARDWARE == "goldfish"
    var numericDowns: Long = 0L
        private set

    fun observe(event: android.view.KeyEvent) {
        if (enabled && event.action == android.view.KeyEvent.ACTION_DOWN &&
            event.keyCode in android.view.KeyEvent.KEYCODE_0..android.view.KeyEvent.KEYCODE_9) {
            numericDowns++
        }
    }
}

// Per-editor focus intervals exclude title digits and other windows when the
// body is not focused. A late blur from another block cannot close this one.
internal class EmulatorBodyInputWindow {
    private var owner: String? = null
    private var start: Long = 0L
    private var total: Long = 0L
    var segments: Int = 0
        private set

    fun focused(block: String) {
        if (owner == block) return
        if (owner != null) total += EmulatorNumericInputAudit.numericDowns - start
        owner = block
        start = EmulatorNumericInputAudit.numericDowns
        segments++
    }

    fun blurred(block: String) {
        if (owner != block) return
        total += EmulatorNumericInputAudit.numericDowns - start
        owner = null
    }

    fun count(): Long = total + if (owner == null) 0L else EmulatorNumericInputAudit.numericDowns - start
}

class MainActivity : AppCompatActivity() {
    override fun dispatchKeyEvent(event: android.view.KeyEvent): Boolean {
        EmulatorNumericInputAudit.observe(event)
        return super.dispatchKeyEvent(event)
    }
"#;

const LIVE_DOCUMENT_DRAFT: &str = r#"    fun captureLiveDocumentDraft(): NoteEntry {
        val base = latestNote
        val document = base.document.copy(markdownEnabled = markdownEnabled, blocks = materializedTextBlocks().ifEmpty { listOf(NoteBlock(type = NoteBlockType.TEXT)) })
        return base.copy(title = titleText, document = document, accentSeed = accentSeed,
            pinned = pinned, folderId = folderId)
    }

"#;

const AUTOSAVE_AND_PREVIEW: &str = r#"        val entry = editorSession.initialContentSnapshot
        if (saveRequestGeneration == 0L && editorSession.canLeaveUnmodified(
                current = entry.copy(title = titleText, accentSeed = accentSeed, pinned = pinned,
                    folderId = folderId, markdownEnabled = markdownEnabled, blocks = blocks),
                requiresBlankDeletion = false,
                workspaceMatches = viewModel.currentWorkspaceKey() == editorWorkspaceKey
            )) return@LaunchedEffect
        saveState = DocumentEditorSaveState.SAVING
        saveRequestGeneration += 1L
        val generation = saveRequestGeneration
        delay(520L)
        if (hierarchyHandedOff || isSavingDraft || pendingRevisionRestore != null ||
            generation != saveRequestGeneration || viewModel.currentWorkspaceKey() != editorWorkspaceKey) return@LaunchedEffect
        val draft = captureLiveDocumentDraft()
        // A generation alone cannot prove the live draft still matches the
        // captured entry (e.g. another UI mutation before its effect runs).
        fun capturedContentStillCurrent(): Boolean =
            titleText == draft.title && accentSeed == draft.accentSeed &&
                pinned == draft.pinned && markdownEnabled == draft.document.markdownEnabled &&
                folderId == draft.folderId && materializedTextBlocks() == draft.document.blocks
        val nextNote = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.Default) {
            draft.copy(content = draft.document.toStorageContent())
        }
        if (hierarchyHandedOff || isSavingDraft || pendingRevisionRestore != null ||
            generation != saveRequestGeneration || viewModel.currentWorkspaceKey() != editorWorkspaceKey) return@LaunchedEffect
        viewModel.upsertNoteAutosave(nextNote, expectedWorkspaceKey = editorWorkspaceKey,
            onDurableEpoch = { epoch ->
                if (editorSaveCallbackActive.get() && !isSavingDraft && !hierarchyHandedOff &&
                    pendingRevisionRestore == null && generation == saveRequestGeneration &&
                    capturedContentStillCurrent() &&
                    viewModel.currentWorkspaceKey() == editorWorkspaceKey &&
                    editorSession.exitSaveGate.recordAutosaveReceipt(epoch, viewModel.noteMutationEpoch())) {
                    editorSession.lastDurableExitDraft.value = nextNote
                }
            }
        ) { saved ->
            if (editorSaveCallbackActive.get() && viewModel.currentWorkspaceKey() == editorWorkspaceKey &&
                generation == saveRequestGeneration && capturedContentStillCurrent()) {
                saveState = if (saved) DocumentEditorSaveState.LOCAL_SAVED else DocumentEditorSaveState.FAILED
            }
        }
    }

    val editorAccent = accentFor(accentSeed)
    val previewNote by remember(editorSession) {
        derivedStateOf {
            val draft = captureLiveDocumentDraft()
            draft.copy(content = draft.document.toStorageContent())
        }
    }
"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> String {
        let initial = super::super::kotlin_sources::SOURCES.iter()
            .find(|item| item.path == SCREEN).expect("document editor").contents;
        let caret = super::super::android_document_caret::render(SCREEN, initial)
            .expect("caret");
        let markdown = super::super::android_document_markdown::render(SCREEN, &caret)
            .expect("markdown");
        let alignment = super::super::android_document_block_alignment::render(SCREEN, &markdown)
            .expect("alignment");
        let images = super::super::android_document_image_insertion::render(SCREEN, &alignment)
            .expect("image insertion");
        let drag = super::super::android_document_drag_reorder::render(SCREEN, &images)
            .expect("drag");
        render(SCREEN, &drag).expect("stable typing transform")
    }

    #[test]
    fn empty_heading_reuses_current_block_without_dropping_composition() {
        let output = editor();
        assert!(output.contains("text?.isEmpty() != true || field?.composition != null"));
        assert!(output.contains("updated[index] = updated[index].copy(text = prefix)"));
        assert!(output.contains(r###"onAddHeadingOne = { insertHeadingAtActive("# ") }"###));
        assert!(output.contains(r###"onAddHeadingTwo = { insertHeadingAtActive("## ") }"###));
    }

    #[test]
    fn formatting_keeps_sibling_ime_state_and_cursor_in_place() {
        let output = editor();
        let start = output.find("    fun applyActiveTextAction(").unwrap();
        let end = output[start..].find("    val activeTextFieldValue =").unwrap() + start;
        let action = &output[start..end];
        assert!(action.contains("pushUndoState(before)"));
        assert!(action.contains("textFieldStates[textUpdate.first] = textUpdate.second"));
        assert!(!action.contains("recordChange(currentDraftState().copy(blocks = nextBlocks))"));
        assert!(!action.contains("beginEditing(requestBodyFocus = true)"));
    }

    #[test]
    fn typing_has_compact_blocks_without_position_animation() {
        let output = editor();
        assert!(output.contains(".heightIn(min = 36.dp)"));
        assert!(output.contains("height = if (block.type == NoteBlockType.TEXT) 30.dp else 44.dp"));
        assert!(!output.contains(".animateItemPlacement()"));
        // Late draft projection requires workspace handoff and restore gates.
        // Its contract is verified against the actual generated release editor
        // by production_base_source_pipeline_generates_release_editor_and_database.
        // This fixture deliberately covers only the early typing transform.
        assert_eq!(render("other.kt", &output).unwrap(), output);
        assert!(render(SCREEN, &output).is_err());
    }
}
