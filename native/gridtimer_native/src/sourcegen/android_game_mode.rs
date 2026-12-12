// v3.0.3.41 - Route a claimed game interval through the shared alarm-stream break bell.
// v3.0.3.34 - Keep reminder delivery optional when notifications are disabled or revoked.
// v3.0.3.33 - Check exact-alarm access before scheduling game reminders.
// Re-arm game alarms from repository lifecycle and device-boot events.
const SCREEN: &str = "com/ofairyo/gridtimer/ui/GridTimerScreen.kt";
const REPOSITORY: &str = "com/ofairyo/gridtimer/data/TimerRepository.kt";
const MICRO_BREAKS: &str = "com/ofairyo/gridtimer/data/MicroBreaks.kt";
const APPLICATION: &str = "com/ofairyo/gridtimer/MainActivity.kt";
const MANIFEST: &str = "AndroidManifest.xml";

fn replace(source: &mut String, old: &str, new: &str) -> Result<(), String> {
    let count = source.matches(old).count();
    if count != 1 {
        return Err(format!("game timer source anchor must occur once (found {count}): {old}"));
    }
    *source = source.replacen(old, new, 1);
    Ok(())
}

fn insert_before_in_function(
    source: &mut String,
    function_start: &str,
    function_end: &str,
    anchor: &str,
    insertion: &str,
    description: &str,
) -> Result<(), String> {
    let start = source
        .find(function_start)
        .ok_or_else(|| format!("game timer function missing for {description}: {function_start}"))?;
    let end = source[start..]
        .find(function_end)
        .map(|offset| start + offset)
        .ok_or_else(|| format!("game timer function boundary missing for {description}: {function_end}"))?;
    let mut function = source[start..end].to_owned();
    let count = function.matches(anchor).count();
    if count != 1 {
        return Err(format!(
            "game timer anchor must occur once within {description} (found {count}): {anchor}"
        ));
    }
    function = function.replacen(anchor, &format!("{insertion}{anchor}"), 1);
    source.replace_range(start..end, &function);
    Ok(())
}

pub fn render(path: &str, base: &str) -> Result<String, String> {
    let mut source = base.to_owned();
    match path {
        "com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt" => {
            replace(
                &mut source,
                "    fun verifySyncRendezvousSignature(",
                r####"    @JvmStatic
    private external fun nativeUseGameBreakBell(
        api: Int, importance: Int, userSetSound: Boolean, defaultUri: Boolean
    ): Boolean

    fun useGameBreakBell(channel: android.app.NotificationChannel): Boolean =
        nativeAvailable && runCatching {
            nativeUseGameBreakBell(
                android.os.Build.VERSION.SDK_INT, channel.importance,
                android.os.Build.VERSION.SDK_INT >= android.os.Build.VERSION_CODES.R && channel.hasUserSetSound(),
                channel.sound == android.provider.Settings.System.DEFAULT_NOTIFICATION_URI
            )
        }.getOrDefault(false)

    fun verifySyncRendezvousSignature("####,
            )?;
        }
        SCREEN => {
            replace(
                &mut source,
                "package com.ofairyo.gridtimer.ui\n",
                "package com.ofairyo.gridtimer.ui\n\nimport androidx.compose.foundation.layout.fillMaxHeight\nimport androidx.compose.foundation.selection.selectable\nimport androidx.compose.foundation.selection.selectableGroup\nimport androidx.compose.ui.semantics.testTagsAsResourceId\nimport com.ofairyo.gridtimer.GridTimerApplication\nimport com.ofairyo.gridtimer.data.GameTimerMode\nimport com.ofairyo.gridtimer.data.GameTimerModeStore\n",
            )?;
            replace(
                &mut source,
                "    val contentPadding = if (compactLayout) 16.dp else 20.dp\n    val contentSpacing = if (compactLayout) 14.dp else 16.dp\n",
                r####"    val contentPadding = if (compactLayout) 16.dp else 20.dp
    val contentSpacing = if (compactLayout) 14.dp else 16.dp
    val context = LocalContext.current
    var gameTimerMode by remember(slot.id) {
        mutableStateOf(GameTimerModeStore.modeForSlot(context, slot.id))
    }
    val modePreferences = remember(context) {
        context.getSharedPreferences("tenfold_game_timer_mode_v1", Context.MODE_PRIVATE)
    }
    DisposableEffect(modePreferences, slot.id) {
        val listener = android.content.SharedPreferences.OnSharedPreferenceChangeListener { _, key ->
            if (key == "mode" || key == "slot_id") {
                gameTimerMode = GameTimerModeStore.modeForSlot(context, slot.id)
            }
        }
        modePreferences.registerOnSharedPreferenceChangeListener(listener)
        onDispose { modePreferences.unregisterOnSharedPreferenceChangeListener(listener) }
    }
    var modeChangePending by remember(slot.id) { mutableStateOf(false) }
    val gameModeScope = rememberCoroutineScope()
    val modeHaptic = rememberHapticPerformer()
"####,
            )?;
            replace(
                &mut source,
                "                Spacer(modifier = Modifier.width(12.dp))\n                SlotBadge(id = slot.id)",
                r####"                Row(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    GameTimerModeFanSelector(
                        mode = gameTimerMode,
                        enabled = !modeChangePending,
                        onSelect = { nextMode ->
                            if (nextMode != gameTimerMode && !modeChangePending) {
                                modeHaptic()
                                modeChangePending = true
                                gameModeScope.launch {
                                    val changed = runCatching {
                                        GridTimerApplication.timerRepository(context)
                                            .setGameTimerMode(slot.id, nextMode)
                                    }.getOrDefault(false)
                                    if (changed) {
                                        gameTimerMode = nextMode
                                    } else {
                                        gameTimerMode = GameTimerModeStore.modeForSlot(context, slot.id)
                                        com.ofairyo.gridtimer.i18n.localizedToast(context, "模式切换失败，请重试", Toast.LENGTH_SHORT).show()
                                    }
                                    modeChangePending = false
                                }
                            }
                        }
                    )
                    SlotBadge(id = slot.id)
                }"####,
            )?;
            replace(
                &mut source,
                ",\n                    onClick = onPrimaryAction",
                r####"
                        .timerControlTag(when (suggestion.kind) {
                            HomeFocusKind.START_FRESH -> "focus_timer_start"
                            HomeFocusKind.RUNNING -> "focus_timer_pause"
                            HomeFocusKind.RESUME -> "focus_timer_resume"
                        }),
                    onClick = onPrimaryAction"####,
            )?;
            source.push_str(FAN_SELECTOR);
        }
        REPOSITORY => {
            replace(
                &mut source,
                "    private val appContext = context.applicationContext\n",
                "    private val appContext = context.applicationContext\n    init { GameTimerModeStore.install(appContext) }\n",
            )?;
            replace(
                &mut source,
                "    private val microBreakMonitorJob = scope.launch {\n        initializationJob.join()\n        launch(Dispatchers.Default) { monitorBellDeadlines() }\n        monitorMicroBreaks()\n    }",
                "    private val microBreakMonitorJob = scope.launch {\n        initializationJob.join()\n        GameTimerReminderScheduler.sync(appContext, _appData.value)\n        launch(Dispatchers.Default) { monitorBellDeadlines() }\n        monitorMicroBreaks()\n    }",
            )?;
            replace(
                &mut source,
                "            decodeNativeAppData(\n                NativeOptimizerBridge.startSlotAppDataJson(",
                "            if (!GameTimerModeStore.isGameSlot(slotId)) decodeNativeAppData(\n                NativeOptimizerBridge.startSlotAppDataJson(",
            )?;
            insert_before_in_function(
                &mut source,
                "    suspend fun startSlot(",
                "    suspend fun pauseSlot(",
                "        syncTimerLiveUpdate()",
                "        GameTimerReminderScheduler.sync(appContext, _appData.value)\n",
                "startSlot",
            )?;
            replace(
                &mut source,
                "decodeNativeAppData(\n                NativeOptimizerBridge.pauseSlotsAppDataJson(",
                "if (targetSlotIds.none { GameTimerModeStore.isGameSlot(it) }) decodeNativeAppData(\n                NativeOptimizerBridge.pauseSlotsAppDataJson(",
            )?;
            insert_before_in_function(
                &mut source,
                "    suspend fun pauseSlots(",
                "    suspend fun resetSlot(",
                "        syncTimerLiveUpdate()",
                "        GameTimerReminderScheduler.sync(appContext, _appData.value)\n",
                "pauseSlots",
            )?;
            replace(
                &mut source,
                "decodeNativeAppData(\n                NativeOptimizerBridge.resetSlotAppDataJson(",
                "if (!GameTimerModeStore.isGameSlot(slotId)) decodeNativeAppData(\n                NativeOptimizerBridge.resetSlotAppDataJson(",
            )?;
            insert_before_in_function(
                &mut source,
                "    suspend fun resetSlot(",
                "    suspend fun archiveSlot(",
                "        MicroBreakReminderNotifier.cancelSlot(appContext, slotId)",
                "        if (GameTimerModeStore.isGameSlot(slotId)) withContext(Dispatchers.IO) { GameTimerModeStore.setBaseline(appContext, 0L) }\n",
                "resetSlot baseline",
            )?;
            insert_before_in_function(
                &mut source,
                "    suspend fun resetSlot(",
                "    suspend fun archiveSlot(",
                "        syncTimerLiveUpdate()",
                "        GameTimerReminderScheduler.sync(appContext, _appData.value)\n",
                "resetSlot scheduler",
            )?;
            replace(
                &mut source,
                "            NativeOptimizerBridge.archiveSlotAppDataJson(\n                appDataJson = json.encodeToString(resolved),",
                "            if (!GameTimerModeStore.isGameSlot(slotId)) NativeOptimizerBridge.archiveSlotAppDataJson(\n                appDataJson = json.encodeToString(resolved),",
            )?;
            insert_before_in_function(
                &mut source,
                "    suspend fun archiveSlot(",
                "    suspend fun restoreArchivedTask(",
                "        MicroBreakReminderNotifier.cancelSlot(appContext, slotId)",
                "        if (GameTimerModeStore.isGameSlot(slotId)) _appData.value.slots.firstOrNull { it.id == slotId }?.let { current -> withContext(Dispatchers.IO) { GameTimerModeStore.select(appContext, GameTimerMode.WORK, current, now) } }\n",
                "archiveSlot mode reset",
            )?;
            insert_before_in_function(
                &mut source,
                "    suspend fun archiveSlot(",
                "    suspend fun restoreArchivedTask(",
                "        syncTimerLiveUpdate()",
                "        GameTimerReminderScheduler.sync(appContext, _appData.value)\n",
                "archiveSlot scheduler",
            )?;
            replace(
                &mut source,
                "    private fun AppData.nextMicroBreakDelayMillis(now: Long): Long? {\n        NativeOptimizerBridge.nextMicroBreakDelayMillis(\n            slotIds = IntArray(slots.size) { index -> slots[index].id },\n            runningSinceEpochMillis = LongArray(slots.size) { index ->\n                slots[index].runningSinceEpochMillis ?: -1L\n            },\n            phaseCodes = IntArray(slots.size) { index ->\n                when (slots[index].microBreakPhase) {\n                    MicroBreakPhase.FOCUS -> 0\n                    MicroBreakPhase.BREAK -> 1\n                }\n            },\n            cycleIndices = IntArray(slots.size) { index -> slots[index].microBreakCycleIndex },\n            phaseProgressMillis = LongArray(slots.size) { index -> slots[index].microBreakPhaseProgressMillis },",
                "    private fun AppData.nextMicroBreakDelayMillis(now: Long): Long? {\n        val workSlots = slots.filterNot { GameTimerModeStore.isGameSlot(it.id) }\n        if (workSlots.isEmpty()) return null\n        NativeOptimizerBridge.nextMicroBreakDelayMillis(\n            slotIds = IntArray(workSlots.size) { index -> workSlots[index].id },\n            runningSinceEpochMillis = LongArray(workSlots.size) { index ->\n                workSlots[index].runningSinceEpochMillis ?: -1L\n            },\n            phaseCodes = IntArray(workSlots.size) { index ->\n                when (workSlots[index].microBreakPhase) {\n                    MicroBreakPhase.FOCUS -> 0\n                    MicroBreakPhase.BREAK -> 1\n                }\n            },\n            cycleIndices = IntArray(workSlots.size) { index -> workSlots[index].microBreakCycleIndex },\n            phaseProgressMillis = LongArray(workSlots.size) { index -> workSlots[index].microBreakPhaseProgressMillis },",
            )?;
            replace(
                &mut source,
                "        return slots\n            .asSequence()\n            .filter { it.runningSinceEpochMillis != null }",
                "        return workSlots\n            .asSequence()\n            .filter { it.runningSinceEpochMillis != null }",
            )?;
            let anchor = "    suspend fun resetSlot(";
            let method = r####"    internal suspend fun setGameTimerMode(slotId: Int, mode: GameTimerMode): Boolean {
        awaitInitialized()
        val previousMode = GameTimerModeStore.read(appContext)
        val previousGameSlotId = if (previousMode == GameTimerMode.GAME) {
            GameTimerModeStore.selectedSlotId(appContext)
        } else null
        if (previousMode == mode &&
            (mode == GameTimerMode.WORK || previousGameSlotId == slotId)
        ) return true

        val affectedIds = setOfNotNull(previousGameSlotId, slotId)
        val now = now()
        val wasRunning = _appData.value.slots
            .filter { it.id in affectedIds && it.runningSinceEpochMillis != null }
            .map(TimerSlot::id)
            .toSet()

        updateData { data ->
            val resolved = data.resolveMicroBreaks(now).data
            val sessions = mutableListOf<TimerSession>()
            val pausedSlots = resolved.slots.map { current ->
                if (current.id !in affectedIds) current
                else current.pauseMicroBreak(now).let { result ->
                    result.session?.let(sessions::add)
                    result.slot
                }
            }
            resolved.copy(
                slots = pausedSlots,
                sessions = sessions.sortedByDescending(TimerSession::endedAtEpochMillis) + resolved.sessions
            )
        }
        if (!persistNow("timer_mode_switch_pause")) {
            wasRunning.forEach { runningId -> runCatching { startSlot(runningId) } }
            return false
        }

        if (_appData.value.slots.none { it.id == slotId }) return false
        updateData { data ->
            data.copy(slots = data.slots.map { current ->
                if (current.id in affectedIds) {
                    current.copy(
                        microBreakPhase = MicroBreakPhase.FOCUS,
                        microBreakCycleIndex = 0,
                        microBreakPhaseProgressMillis = 0L
                    ).let { if (current.id in wasRunning) it.resumeMicroBreak(now) else it }
                } else current
            })
        }
        if (!persistNow("timer_mode_switch_resume")) {
            schedulePersistRetry()
            return false
        }

        val selectedSlot = _appData.value.slots.firstOrNull { it.id == slotId } ?: return false
        GameTimerModeStore.select(appContext, mode, selectedSlot, now)
        affectedIds.forEach { MicroBreakReminderNotifier.cancelSlot(appContext, it) }
        syncMicroBreakAlarm()
        syncTimerLiveUpdate()
        return true
    }

"####;
            let anchor_count = source.matches(anchor).count();
            if anchor_count != 1 {
                return Err(format!("game timer reset method insertion anchor must occur once (found {anchor_count})"));
            }
            let anchor_index = source.find(anchor).ok_or("game timer reset method insertion anchor disappeared")?;
            source.insert_str(anchor_index, &method);
            replace(
                &mut source,
                "        GameTimerModeStore.select(appContext, mode, selectedSlot, now)\n        affectedIds.forEach { MicroBreakReminderNotifier.cancelSlot(appContext, it) }",
                "        val modeSaved = withContext(Dispatchers.IO) { GameTimerModeStore.select(appContext, mode, selectedSlot, now) }\n        if (!modeSaved) return false\n        GameTimerReminderScheduler.sync(appContext, _appData.value)\n        affectedIds.forEach { MicroBreakReminderNotifier.cancelSlot(appContext, it) }",
            )?;
        }
        MICRO_BREAKS => {
            replace(
                &mut source,
                "        val resolution = slot.resolveMicroBreak(now)\n        resolvedSlots += resolution.slot\n        generatedSessions += resolution.sessions\n        transitions += resolution.transitions",
                r####"        if (GameTimerModeStore.isGameSlot(slot.id)) {
            val normalized = slot.sanitizedMicroBreakState(now).copy(
                microBreakPhase = MicroBreakPhase.FOCUS,
                microBreakCycleIndex = 0,
                microBreakPhaseProgressMillis = 0L
            )
            resolvedSlots += normalized
        } else {
            val resolution = slot.resolveMicroBreak(now)
            resolvedSlots += resolution.slot
            generatedSessions += resolution.sessions
            transitions += resolution.transitions
        }"####,
            )?;
            replace(
                &mut source,
                "    NativeOptimizerBridge.pauseMicroBreak(\n        now = now,\n        slotId = normalized.id,",
                "    if (GameTimerModeStore.isGameSlot(normalized.id)) return normalized.pauseGameTimer(now)\n    NativeOptimizerBridge.pauseMicroBreak(\n        now = now,\n        slotId = normalized.id,",
            )?;
            source.push_str(PAUSE_GAME_HELPER);
        }
        APPLICATION => {
            replace(
                &mut source,
                "import com.ofairyo.gridtimer.data.TimerRepository",
                "import com.ofairyo.gridtimer.data.TimerRepository\nimport com.ofairyo.gridtimer.data.GameTimerModeStore",
            )?;
            replace(
                &mut source,
                "        TimerBellPlayer.preload(this)",
                "        GameTimerModeStore.install(this)\n        TimerBellPlayer.preload(this)",
            )?;
        }
        _ => {}
    }
    Ok(source)
}


pub fn render_manifest(path: &str, base: &str) -> Result<String, String> {
    if path != MANIFEST {
        return Ok(base.to_owned());
    }
    let mut source = base.to_owned();
    let boot_permission = "    <uses-permission android:name=\"android.permission.RECEIVE_BOOT_COMPLETED\" />";
    let boot_permission_count = source.matches(boot_permission).count();
    match boot_permission_count {
        0 => replace(
            &mut source,
            "    <uses-permission android:name=\"android.permission.POST_NOTIFICATIONS\" />",
            &format!("    <uses-permission android:name=\"android.permission.POST_NOTIFICATIONS\" />\n{boot_permission}"),
        )?,
        1 => {}
        _ => return Err("duplicate RECEIVE_BOOT_COMPLETED permission in generated Android manifest".into()),
    }
    replace(
        &mut source,
        "        <receiver\n            android:name=\".notifications.TimerNotificationActionReceiver\"",
        "        <receiver android:name=\".data.GameTimerReminderReceiver\" android:exported=\"false\">\n            <intent-filter>\n                <action android:name=\"android.intent.action.BOOT_COMPLETED\" />\n            </intent-filter>\n        </receiver>\n        <receiver android:name=\".data.GameTimerReminderActionReceiver\" android:exported=\"false\" />\n        <receiver\n            android:name=\".notifications.TimerNotificationActionReceiver\"",
    )?;
    replace(
        &mut source,
        "        <receiver android:name=\".data.GameTimerReminderReceiver\"",
        "        <service android:name=\".data.GameTimerRecoveryService\" android:permission=\"android.permission.BIND_JOB_SERVICE\" android:exported=\"true\" />\n        <receiver android:name=\".data.GameTimerReminderReceiver\"",
    )?;
    Ok(source)
}

pub const PATH: &str = "com/ofairyo/gridtimer/data/GameTimerMode.kt";
pub const CONTENTS: &str = r####"package com.ofairyo.gridtimer.data

import android.annotation.SuppressLint
import android.app.AlarmManager
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.PersistableBundle
import android.util.Log
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import com.ofairyo.gridtimer.GridTimerApplication
import com.ofairyo.gridtimer.MainActivity
import com.ofairyo.gridtimer.R
import com.ofairyo.gridtimer.i18n.localizedUiText
import com.ofairyo.gridtimer.notifications.TimerBellKind
import com.ofairyo.gridtimer.notifications.TimerBellPlayer
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

internal enum class GameTimerMode { WORK, GAME }

internal const val GAME_TIMER_INTERVAL_MILLIS = 10L * 60L * 1_000L

internal fun gameReminderDelayMillis(currentElapsedMillis: Long, baselineElapsedMillis: Long): Long {
    val elapsed = (currentElapsedMillis - baselineElapsedMillis).coerceAtLeast(0L)
    return (GAME_TIMER_INTERVAL_MILLIS - elapsed).coerceAtLeast(0L)
}

internal fun gameReminderCanUseExactAlarm(apiLevel: Int, permissionAvailable: Boolean): Boolean =
    apiLevel < Build.VERSION_CODES.S || permissionAvailable

internal fun gameModeUsesWorkMicroBreak(mode: GameTimerMode, slotId: Int, gameSlotId: Int?): Boolean =
    mode != GameTimerMode.GAME || gameSlotId != slotId

internal fun TimerSlot.activeElapsedAt(now: Long): Long {
    val running = runningSinceEpochMillis?.let { (now - it).coerceAtLeast(0L) } ?: 0L
    return (accumulatedMillis.coerceAtLeast(0L) + running).coerceAtMost(10L * 365L * 24L * 60L * 60L * 1_000L)
}

internal object GameTimerModeStore {
    private const val PREFERENCES = "tenfold_game_timer_mode_v1"
    private const val MODE = "mode"
    private const val SLOT_ID = "slot_id"
    private const val BASELINE = "baseline_elapsed"
    @Volatile private var appContext: Context? = null

    fun install(context: Context) {
        appContext = context.applicationContext
    }

    fun read(context: Context): GameTimerMode {
        install(context)
        return runCatching {
            if (context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
                    .getString(MODE, GameTimerMode.WORK.name) == GameTimerMode.GAME.name
            ) GameTimerMode.GAME else GameTimerMode.WORK
        }.getOrDefault(GameTimerMode.WORK)
    }

    fun selectedSlotId(context: Context): Int? =
        context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
            .getInt(SLOT_ID, -1).takeIf { it > 0 }

    fun modeForSlot(context: Context, slotId: Int): GameTimerMode =
        if (read(context) == GameTimerMode.GAME && selectedSlotId(context) == slotId) {
            GameTimerMode.GAME
        } else {
            GameTimerMode.WORK
        }

    fun isGameSlot(slotId: Int): Boolean {
        val context = appContext ?: return false
        return !gameModeUsesWorkMicroBreak(read(context), slotId, selectedSlotId(context))
    }

    fun baselineElapsedMillis(context: Context): Long =
        context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
            .getLong(BASELINE, 0L).coerceAtLeast(0L)

    @Synchronized fun select(context: Context, mode: GameTimerMode, slot: TimerSlot, now: Long): Boolean {
        install(context)
        val preferences = context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
        val previousSlot = selectedSlotId(context)
        val changed = read(context) != mode || previousSlot != slot.id
        val editor = preferences.edit()
            .putString(MODE, mode.name)
            .putInt(SLOT_ID, slot.id)
        if (mode == GameTimerMode.GAME && changed) {
            editor.putLong(BASELINE, slot.activeElapsedAt(now))
        }
        if (!editor.commit()) return false
        if (changed && previousSlot != null) GameTimerReminderNotification.cancel(context, previousSlot)
        if (mode == GameTimerMode.WORK) GameTimerReminderScheduler.cancel(context)
        return true
    }

    fun bind(context: Context, mode: GameTimerMode, slot: TimerSlot, now: Long) {
        if (mode == GameTimerMode.GAME && selectedSlotId(context) != slot.id) {
            select(context, mode, slot, now)
        }
    }

    @Synchronized fun setBaseline(context: Context, elapsedMillis: Long): Boolean =
        context.getSharedPreferences(PREFERENCES, Context.MODE_PRIVATE)
            .edit().putLong(BASELINE, elapsedMillis.coerceAtLeast(0L)).commit()

    // Two alarm deliveries can race after a cold start. Check and advance once.
    @Synchronized fun claimInterval(context: Context, slotId: Int, elapsed: Long): Boolean =
        isGameSlot(slotId) && gameReminderDelayMillis(elapsed, baselineElapsedMillis(context)) == 0L &&
            setBaseline(context, elapsed)
}

internal object GameTimerReminderScheduler {
    private const val ACTION = "com.ofairyo.gridtimer.action.GAME_TIMER_REMINDER"
    private const val REQUEST_CODE = 73_210

    fun cancel(context: Context) {
        val alarmManager = context.getSystemService(AlarmManager::class.java) ?: return
        alarmManager.cancel(pendingIntent(context))
    }

    fun sync(context: Context, snapshot: AppData) {
        val slotId = GameTimerModeStore.selectedSlotId(context)
        val slot = slotId?.let { id -> snapshot.slots.firstOrNull { it.id == id } }
        if (GameTimerModeStore.read(context) != GameTimerMode.GAME ||
            slot == null || slot.runningSinceEpochMillis == null
        ) {
            cancel(context)
            if (slotId != null) GameTimerReminderNotification.cancel(context, slotId)
            return
        }
        sync(context, slot)
    }

    @SuppressLint("ScheduleExactAlarm")
    fun sync(context: Context, slot: TimerSlot) {
        if (GameTimerModeStore.read(context) != GameTimerMode.GAME ||
            GameTimerModeStore.selectedSlotId(context) != slot.id ||
            slot.runningSinceEpochMillis == null
        ) {
            cancel(context)
            return
        }
        val now = System.currentTimeMillis()
        val remaining = gameReminderDelayMillis(
            slot.activeElapsedAt(now),
            GameTimerModeStore.baselineElapsedMillis(context)
        )
        val triggerAt = now + remaining.coerceAtLeast(750L)
        val alarmManager = context.getSystemService(AlarmManager::class.java) ?: return
        val operation = pendingIntent(context)
        val exactScheduled = runCatching {
            if (canScheduleExactAlarm(alarmManager)) {
                alarmManager.setExactAndAllowWhileIdle(
                    AlarmManager.RTC_WAKEUP,
                    triggerAt,
                    operation
                )
                true
            } else {
                false
            }
        }.onFailure { throwable ->
            Log.w("GameTimerReminder", "Could not schedule the exact game reminder.", throwable)
        }.getOrDefault(false)

        if (!exactScheduled) {
            runCatching {
                alarmManager.setAndAllowWhileIdle(
                    AlarmManager.RTC_WAKEUP,
                    triggerAt,
                    operation
                )
            }.onFailure { throwable ->
                Log.w("GameTimerReminder", "Could not schedule the fallback game reminder.", throwable)
            }
        }
    }

    private fun canScheduleExactAlarm(alarmManager: AlarmManager): Boolean {
        val permissionAvailable = Build.VERSION.SDK_INT < Build.VERSION_CODES.S ||
            alarmManager.canScheduleExactAlarms()
        return gameReminderCanUseExactAlarm(Build.VERSION.SDK_INT, permissionAvailable)
    }

    private fun pendingIntent(context: Context): PendingIntent {
        val intent = Intent(context, GameTimerReminderReceiver::class.java).setAction(ACTION)
        return PendingIntent.getBroadcast(
            context, REQUEST_CODE, intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }

    internal fun isReminderIntent(intent: Intent?): Boolean = intent?.action == ACTION
}

internal object GameTimerReminderNotification {
    private const val CHANNEL_ID = "timer_game_rest_reminders"

    fun cancel(context: Context, slotId: Int) {
        NotificationManagerCompat.from(context).cancel(78_000 + slotId)
    }

    suspend fun show(context: Context, slot: TimerSlot, isCurrent: () -> Boolean) {
        val manager = context.getSystemService(NotificationManager::class.java) ?: return
        if (!manager.areNotificationsEnabled()) return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            context.checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) !=
                android.content.pm.PackageManager.PERMISSION_GRANTED
        ) return
        val channel = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            NotificationChannel(
                CHANNEL_ID,
                localizedUiText(context, "游戏休息提醒"),
                NotificationManager.IMPORTANCE_DEFAULT
            ).apply {
                description = localizedUiText(context, "游戏模式每累计 10 分钟提醒休息")
                setShowBadge(false)
            }
        } else null
        if (channel != null) manager.createNotificationChannel(channel)
        // Inspect the installed channel, including choices made before an upgrade.
        // Keep explicit custom tones and silence under Android's control.
        val installed = manager.getNotificationChannel(CHANNEL_ID) ?: return
        val useBreakBell = com.ofairyo.gridtimer.core.NativeOptimizerBridge.useGameBreakBell(installed)

        val openIntent = PendingIntent.getActivity(
            context, 78_000 + slot.id,
            MainActivity.createLaunchIntent(context, slot.id),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val restIntent = actionIntent(context, slot.id, GameTimerReminderActionReceiver.ACTION_REST)
        val continueIntent = actionIntent(context, slot.id, GameTimerReminderActionReceiver.ACTION_CONTINUE)
        val title = slot.title.ifBlank { localizedUiText(context, "格子") + " " + slot.id.toString().padStart(2, '0') }
        val notification: Notification = NotificationCompat.Builder(context, CHANNEL_ID)
            .setSilent(useBreakBell)
            .setSmallIcon(R.drawable.ic_notification_timer)
            .setContentTitle(title + " " + localizedUiText(context, "已游戏 10 分钟"))
            .setContentText(localizedUiText(context, "建议休息一下。休息由你决定，计时不会被强制打断。"))
            .setContentIntent(openIntent)
            .setAutoCancel(true)
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .addAction(R.drawable.ic_notification_pause, localizedUiText(context, "休息一下"), restIntent)
            .addAction(R.drawable.ic_notification_timer, localizedUiText(context, "继续游戏"), continueIntent)
            .build()
        if (!isCurrent()) return
        try {
            NotificationManagerCompat.from(context).notify(78_000 + slot.id, notification)
        } catch (denied: SecurityException) {
            // Permission may change after the check. Keep the next interval scheduled.
            Log.w("GameTimerReminder", "Notification permission changed during delivery.", denied)
            return
        } catch (failure: RuntimeException) {
            Log.w("GameTimerReminder", "Could not publish a game reminder notification.", failure)
        }
        if (useBreakBell) {
            // Keep the receiver alive through loading, playback and tone fallback.
            TimerBellPlayer.playAndAwait(context, TimerBellKind.BREAK, slot.id, isCurrent)
        }
    }

    private fun actionIntent(context: Context, slotId: Int, action: String): PendingIntent {
        val intent = Intent(context, GameTimerReminderActionReceiver::class.java)
            .setAction(action)
            .putExtra(GameTimerReminderActionReceiver.EXTRA_SLOT_ID, slotId)
        val requestCode = 79_000 + slotId + if (action == GameTimerReminderActionReceiver.ACTION_REST) 0 else 100
        return PendingIntent.getBroadcast(
            context, requestCode, intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
    }
}

// Leaving the stopped state can deliver BOOT_COMPLETED while the foreground
// process is still rebuilding a legacy database. A broadcast must never join
// that initialization job. Only an actual game slot needs background recovery.
class GameTimerRecoveryService : JobService() {
    private val running = mutableMapOf<Int, Job>()

    override fun onStartJob(params: JobParameters): Boolean {
        running[params.jobId] = CoroutineScope(Dispatchers.Main).launch {
            val retry = try {
                withContext(Dispatchers.IO) {
                    val context = applicationContext
                    val id = params.extras.getInt("slot", -1)
                    if (id <= 0 || !GameTimerModeStore.isGameSlot(id)) return@withContext
                    val repository = GridTimerApplication.timerRepository(context)
                    repository.awaitInitialized()
                    val action = params.extras.getString("action")
                    if (action == null) {
                        // A due reminder is re-armed by sync using the saved baseline.
                        GameTimerReminderScheduler.sync(context, repository.appData.value)
                    } else if (GameTimerModeStore.baselineElapsedMillis(context) == params.extras.getLong("baseline", -1L)) {
                        applyGameAction(context, repository, id, action)
                    }
                }
                false
            } catch (cancelled: CancellationException) {
                throw cancelled
            } catch (error: Exception) {
                Log.w("GameTimerReminder", "Game timer recovery deferred.", error)
                true
            }
            running.remove(params.jobId)
            jobFinished(params, retry)
        }
        return true
    }

    override fun onStopJob(params: JobParameters): Boolean {
        running.remove(params.jobId)?.cancel()
        return true
    }

    companion object {
        // A boot sync cannot replace a pending user action.
        private const val RESTORE = 0x47544D52
        private const val ACTION = 0x47544D41

        internal fun enqueue(context: Context, id: Int, action: String? = null) {
            val data = PersistableBundle().apply {
                putInt("slot", id)
                if (action != null) {
                    putString("action", action)
                    putLong("baseline", GameTimerModeStore.baselineElapsedMillis(context))
                }
            }
            val job = JobInfo.Builder(if (action == null) RESTORE else ACTION,
                ComponentName(context, GameTimerRecoveryService::class.java))
                .setExtras(data).setMinimumLatency(1L).setOverrideDeadline(5_000L).build()
            check(context.getSystemService(JobScheduler::class.java)?.schedule(job) == JobScheduler.RESULT_SUCCESS) {
                "Could not enqueue game timer recovery"
            }
        }
    }
}

internal class GameTimerReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        val bootCompleted = intent?.action == Intent.ACTION_BOOT_COMPLETED
        if (!bootCompleted && !GameTimerReminderScheduler.isReminderIntent(intent)) return
        val appContext = context.applicationContext
        val pending = goAsync()
        CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
            try {
                val slotId = GameTimerModeStore.selectedSlotId(appContext)
                if (slotId == null || !GameTimerModeStore.isGameSlot(slotId)) {
                    Log.i("GameTimerReminder", "No game timer to restore")
                    return@launch
                }
                val repository = GridTimerApplication.timerRepository(appContext)
                if (!repository.isInitialized.value) {
                    GameTimerRecoveryService.enqueue(appContext, slotId)
                    return@launch
                }
                if (bootCompleted) {
                    GameTimerReminderScheduler.sync(appContext, repository.appData.value)
                    return@launch
                }
                val workspace = repository.currentWorkspaceKey()
                val slot = repository.appData.value.slots.firstOrNull { it.id == slotId }
                if (!GameTimerModeStore.isGameSlot(slotId) ||
                    slot == null || slot.runningSinceEpochMillis == null
                ) {
                    GameTimerReminderScheduler.cancel(appContext)
                    return@launch
                }
                val elapsed = slot.activeElapsedAt(System.currentTimeMillis())
                try {
                    if (GameTimerModeStore.claimInterval(appContext, slotId, elapsed)) {
                        GameTimerReminderNotification.show(appContext, slot) {
                            val live = repository.appData.value.slots.firstOrNull { it.id == slotId }
                            live != null && live.runningSinceEpochMillis == slot.runningSinceEpochMillis &&
                                live.activeRunId == slot.activeRunId && repository.currentWorkspaceKey() == workspace &&
                                GameTimerModeStore.isGameSlot(slotId) &&
                                GameTimerModeStore.baselineElapsedMillis(appContext) == elapsed
                        }
                    }
                } finally {
                    GameTimerReminderScheduler.sync(appContext, repository.appData.value)
                }
            } catch (throwable: Throwable) {
                Log.w("GameTimerReminder", "Game timer reminder delivery failed.", throwable)
            } finally {
                pending.finish()
            }
        }
    }
}

private suspend fun applyGameAction(context: Context, repository: TimerRepository, slotId: Int, action: String) {
    if (!GameTimerModeStore.isGameSlot(slotId)) return
    val slot = repository.appData.value.slots.firstOrNull { it.id == slotId } ?: return
    if (action == GameTimerReminderActionReceiver.ACTION_REST) {
        repository.pauseSlot(slotId)
    } else if (action == GameTimerReminderActionReceiver.ACTION_CONTINUE && slot.runningSinceEpochMillis != null) {
        if (!GameTimerModeStore.setBaseline(context, slot.activeElapsedAt(System.currentTimeMillis()))) return
        GameTimerReminderScheduler.sync(context, repository.appData.value)
    }
    GameTimerReminderNotification.cancel(context, slotId)
}

internal class GameTimerReminderActionReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        val action = intent?.action ?: return
        val slotId = intent.getIntExtra(EXTRA_SLOT_ID, -1)
        if (slotId <= 0 || action !in setOf(ACTION_REST, ACTION_CONTINUE)) return
        val appContext = context.applicationContext
        val pending = goAsync()
        CoroutineScope(SupervisorJob() + Dispatchers.IO).launch {
            try {
                if (!GameTimerModeStore.isGameSlot(slotId)) return@launch
                val repository = GridTimerApplication.timerRepository(appContext)
                if (!repository.isInitialized.value) {
                    GameTimerRecoveryService.enqueue(appContext, slotId, action)
                } else {
                    applyGameAction(appContext, repository, slotId, action)
                }
            } catch (throwable: Throwable) {
                Log.w("GameTimerReminder", "Game reminder action failed.", throwable)
            } finally {
                pending.finish()
            }
        }
    }

    companion object {
        const val EXTRA_SLOT_ID = "game_timer_slot_id"
        const val ACTION_REST = "com.ofairyo.gridtimer.action.GAME_TIMER_REST"
        const val ACTION_CONTINUE = "com.ofairyo.gridtimer.action.GAME_TIMER_CONTINUE"
    }
}
"####;

pub const TEST_PATH: &str = "com/ofairyo/gridtimer/data/GameTimerModePolicyTest.kt";
pub const TEST_CONTENTS: &str = r####"package com.ofairyo.gridtimer.data

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class GameTimerModePolicyTest {
    @Test fun exactAlarmFallsBackWhenSpecialAccessIsUnavailable() {
        assertTrue(gameReminderCanUseExactAlarm(30, false))
        assertFalse(gameReminderCanUseExactAlarm(31, false))
        assertTrue(gameReminderCanUseExactAlarm(31, true))
        assertFalse(gameReminderCanUseExactAlarm(35, false))
    }

    @Test fun gameReminderUsesOnlyActiveElapsedTimeAndRepeatsEveryTenMinutes() {
        assertEquals(1L, gameReminderDelayMillis(
            currentElapsedMillis = 599_999L,
            baselineElapsedMillis = 0L
        ))
        assertEquals(0L, gameReminderDelayMillis(
            currentElapsedMillis = GAME_TIMER_INTERVAL_MILLIS,
            baselineElapsedMillis = 0L
        ))
        assertEquals(1L, gameReminderDelayMillis(
            currentElapsedMillis = 1_199_999L,
            baselineElapsedMillis = 600_000L
        ))
        assertEquals(GAME_TIMER_INTERVAL_MILLIS, gameReminderDelayMillis(
            currentElapsedMillis = 300_000L,
            baselineElapsedMillis = 300_000L
        ))
    }

    @Test fun gameModeDisablesOnlyItsBoundSlotMicroBreaks() {
        assertFalse(gameModeUsesWorkMicroBreak(GameTimerMode.GAME, 1, 1))
        assertTrue(gameModeUsesWorkMicroBreak(GameTimerMode.GAME, 2, 1))
        assertTrue(gameModeUsesWorkMicroBreak(GameTimerMode.WORK, 1, 1))
        assertTrue(gameModeUsesWorkMicroBreak(GameTimerMode.WORK, 2, null))
    }
}
"####;

const PAUSE_GAME_HELPER: &str = r####"

internal fun TimerSlot.pauseGameTimer(now: Long): TimerSlotPauseResolution {
    val normalized = sanitizedMicroBreakState(now)
    val runningSince = normalized.runningSinceEpochMillis ?: return TimerSlotPauseResolution(
        slot = normalized,
        session = null
    )
    val elapsed = (now - runningSince).coerceAtLeast(0L)
    val session = if (elapsed > 0L) TimerSession(
        id = timerFocusSessionId(normalized.activeRunId, normalized.microBreakCycleIndex),
        slotId = normalized.id,
        slotTitle = normalized.title.ifBlank { "任务 " + normalized.id.toString().padStart(2, '0') },
        categoryId = normalized.categoryId,
        startedAtEpochMillis = runningSince,
        endedAtEpochMillis = now,
        durationMillis = elapsed
    ) else null
    return TimerSlotPauseResolution(
        slot = normalized.copy(
            accumulatedMillis = saturatedDurationAdd(normalized.accumulatedMillis, elapsed),
            runningSinceEpochMillis = null,
            activeRunId = "",
            microBreakPhase = MicroBreakPhase.FOCUS,
            microBreakCycleIndex = 0,
            microBreakPhaseProgressMillis = 0L,
            updatedAt = now
        ),
        session = session
    )
}
"####;

const FAN_SELECTOR: &str = r####"

@OptIn(androidx.compose.ui.ExperimentalComposeUiApi::class)
private fun Modifier.timerControlTag(id: String, accessibleName: String? = null): Modifier =
    this.semantics {
        testTagsAsResourceId = true
        if (accessibleName != null) contentDescription = accessibleName
    }.testTag(id)

@Composable
private fun GameTimerModeFanSelector(
    mode: GameTimerMode,
    enabled: Boolean = true,
    onSelect: (GameTimerMode) -> Unit
) {
    val workSelected = mode == GameTimerMode.WORK
    val workColor by animateColorAsState(
        targetValue = if (workSelected) {
            MaterialTheme.colorScheme.primary.copy(alpha = 0.18f)
        } else {
            MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.76f)
        },
        animationSpec = tween(180),
        label = "work-mode-fan"
    )
    val gameColor by animateColorAsState(
        targetValue = if (!workSelected) {
            MaterialTheme.colorScheme.secondary.copy(alpha = 0.20f)
        } else {
            MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.76f)
        },
        animationSpec = tween(180),
        label = "game-mode-fan"
    )
    val workDescription = com.ofairyo.gridtimer.i18n.localizedUiText(
        if (workSelected) "工作模式，当前已选中" else "选择工作模式"
    )
    val gameDescription = com.ofairyo.gridtimer.i18n.localizedUiText(
        if (!workSelected) "游戏模式，当前已选中" else "选择游戏模式"
    )
    val outlineColor = MaterialTheme.colorScheme.outline.copy(alpha = 0.20f)
    val rtl = androidx.compose.ui.platform.LocalLayoutDirection.current == androidx.compose.ui.unit.LayoutDirection.Rtl
    val fontScale = LocalDensity.current.fontScale.coerceIn(1f, 1.25f)
    Box(modifier = Modifier.size(width = 112.dp * fontScale, height = 48.dp * fontScale)
        .selectableGroup()) {
        Canvas(modifier = Modifier.matchParentSize()) {
            // Keep both fans, including their outlines, inside their own hit regions.
            val mid = size.width / 2f
            val inset = 1.dp.toPx()
            val height = size.height
            val stroke = Stroke(width = 1.dp.toPx())
            fun fan(left: Boolean): androidx.compose.ui.graphics.Path {
                val outer = if (left) inset else size.width - inset
                val inner = if (left) mid - inset else mid + inset
                return androidx.compose.ui.graphics.Path().apply {
                    moveTo(inner, inset)
                    cubicTo(inner, inset, outer, inset, outer, height * 0.34f)
                    lineTo(outer, height * 0.70f)
                    cubicTo(outer, height * 0.83f, inner, height - inset, inner, height - inset)
                    close()
                }
            }
            val workPath = fan(!rtl)
            val gamePath = fan(rtl)
            drawPath(workPath, workColor)
            drawPath(gamePath, gameColor)
            drawPath(workPath, outlineColor, style = stroke)
            drawPath(gamePath, outlineColor, style = stroke)
        }
        Row(modifier = Modifier.fillMaxSize()) {
            Box(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxHeight()
                    .timerControlTag("game_timer_mode_work", workDescription)
                    .selectable(selected = workSelected, enabled = enabled, role = Role.RadioButton) { onSelect(GameTimerMode.WORK) },
                contentAlignment = Alignment.Center
            ) {
                Text(
                    text = "工作",
                    maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis,
                    style = MaterialTheme.typography.labelMedium.copy(
                        color = if (workSelected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f),
                        fontWeight = if (workSelected) FontWeight.Bold else FontWeight.Medium
                    )
                )
            }
            Box(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxHeight()
                    .timerControlTag("game_timer_mode_game", gameDescription)
                    .selectable(selected = !workSelected, enabled = enabled, role = Role.RadioButton) { onSelect(GameTimerMode.GAME) },
                contentAlignment = Alignment.Center
            ) {
                Text(
                    text = "游戏",
                    maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis,
                    style = MaterialTheme.typography.labelMedium.copy(
                        color = if (!workSelected) MaterialTheme.colorScheme.secondary else MaterialTheme.colorScheme.onSurface.copy(alpha = 0.72f),
                        fontWeight = if (!workSelected) FontWeight.Bold else FontWeight.Medium
                    )
                )
            }
        }
    }
}
"####;
