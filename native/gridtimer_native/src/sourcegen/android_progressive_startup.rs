// Expose start and pause only for the restored workspace while its journals are cleaned up.
const REPOSITORY: &str = "com/ofairyo/gridtimer/data/TimerRepository.kt";
const VIEW_MODEL: &str = "com/ofairyo/gridtimer/ui/TimerViewModel.kt";
const SCREEN: &str = "com/ofairyo/gridtimer/ui/GridTimerScreen.kt";

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    if source.matches(old).count() != 1 {
        return Err(format!("progressive startup anchor is not unique: {old}"));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}
pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
    match path {
        REPOSITORY => {
            replace(&mut source,
                "    val isInitialized: StateFlow<Boolean> = _isInitialized.asStateFlow()",
                r####"    val isInitialized: StateFlow<Boolean> = _isInitialized.asStateFlow()
    private val _timerStartupWorkspace = MutableStateFlow<String?>(null)
    val timerStartupWorkspace = _timerStartupWorkspace.asStateFlow()"####)?;
            replace(&mut source,
                "            _isInitialized.value = true",
                "            _isInitialized.value = true\n            _timerStartupWorkspace.value = null")?;
            replace(&mut source,
                "        var durableForMediaPrune = false",
                "        var durableForMediaPrune = false\n        var restoredWorkspace: String? = null")?;
            replace(&mut source,
                "loadPersistedData() ?: AppData.default()",
                "loadPersistedData()?.also { restoredWorkspace = activeWorkspaceKey } ?: AppData.default()")?;
            // Perform the last startup reads of the original snapshot before
            // accepting a command. Never replay a stale alarm after a pause.
            let tail = "            scheduleEncryptedSnapshotRedactionScan(activeWorkspaceKey, data)\n            syncMicroBreakAlarm(data)\n            syncTimerLiveUpdate()";
            replace(&mut source, tail, "")?;
            let start = "        hydratedData?.let { data ->\n            if (durableForMediaPrune) {";
            let durable = "                durableForMediaPrune = flushPersistLocked(resolved)";
            if source.matches(durable).count() != 1 || !source.split_once(start)
                .is_some_and(|(before, _)| before.contains(durable))
            {
                return Err("timer startup requires the initial durable write".into());
            }
            replace(&mut source, start, &[
                "        hydratedData?.let { data ->",
                tail,
                r####"            if (durableForMediaPrune) {
                if (restoredWorkspace == activeWorkspaceKey && !loadedFromRecoveryCandidate &&
                    futureSchemaVersion == null && persistenceWriteBlockedReason == null) {
                    _timerStartupWorkspace.value = activeWorkspaceKey
                }"####,
            ].join("\n"))?;
            // Workspace-aware signatures were added by android_timer_action.
            // Retain its account guard immediately after the hydration wait.
            for old in [
                "    suspend fun startSlot(slotId: Int, expectedWorkspaceKey: String = currentWorkspaceKey()) {\n        awaitInitialized()\n        if (activeWorkspaceKey != expectedWorkspaceKey) return",
                "    suspend fun pauseSlots(slotIds: Collection<Int>, expectedWorkspaceKey: String = currentWorkspaceKey()) {\n        awaitInitialized()\n        if (activeWorkspaceKey != expectedWorkspaceKey) return",
            ] {
                replace(&mut source, old, &old.replace(
                    "        awaitInitialized()",
                    "        if (_timerStartupWorkspace.value != expectedWorkspaceKey) awaitInitialized()",
                ))?;
            }
        }
        VIEW_MODEL => {
            replace(&mut source,
                "    val isInitialized = repository.isInitialized",
                "    val isInitialized = repository.isInitialized\n    val timerStartupWorkspace = repository.timerStartupWorkspace")?;
        }
        SCREEN => {
            // Keep the compact, non-interactive four-module shell while restoring.
            // Only replace its status panel once the repository grants access.
            let status = "                    // Content-sized status only;";
            replace(&mut source, status, &format!("{READY_PANEL}\n{status}"))?;
            let end = "                }\n            }\n        }\n        return\n    }\n    val appData by viewModel.appData.collectAsState()";
            replace(&mut source, end, &format!("                    }}\n{end}"))?;
        }
        _ => {}
    }
    Ok(source)
}

const READY_PANEL: &str = r####"                    val readyWorkspace = viewModel.timerStartupWorkspace.collectAsState().value
                    if (readyWorkspace != null && readyWorkspace == viewModel.currentWorkspaceKey()) {
                        val startupTimerData by viewModel.appData.collectAsState()
                        LazyColumn(
                            modifier = Modifier.fillMaxWidth().weight(1f),
                            verticalArrangement = Arrangement.spacedBy(6.dp)
                        ) {
                            items(startupTimerData.orderedSlots(), key = { slot -> slot.id }) { slot ->
                                val running = slot.runningSinceEpochMillis != null
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    Text(localizedHomeSlotTitle(slot), modifier = Modifier.weight(1f), maxLines = 1)
                                    androidx.compose.material3.TextButton(
                                        onClick = { viewModel.toggleSlotRunning(slot.id, running, readyWorkspace) }
                                    ) {
                                        Text(if (running) "暂停" else "开始")
                                    }
                                }
                            }
                        }
                    } else {"####;
