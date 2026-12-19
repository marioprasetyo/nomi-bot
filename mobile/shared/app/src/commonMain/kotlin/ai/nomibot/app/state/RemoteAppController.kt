package ai.nomibot.app.state

import ai.nomibot.remote.AgentListDto
import ai.nomibot.remote.AgentStatusDto
import ai.nomibot.remote.ChannelDto
import ai.nomibot.remote.ChannelListDto
import ai.nomibot.remote.ConversationDto
import ai.nomibot.remote.HostStatusDto
import ai.nomibot.remote.MemoryExplorerDto
import ai.nomibot.remote.NomiBotJson
import ai.nomibot.remote.NomiBotRemoteClient
import ai.nomibot.remote.PairedHostInfoDto
import ai.nomibot.remote.PluginsStudioDto
import ai.nomibot.remote.RemoteClientException
import ai.nomibot.remote.RemoteClientGateway
import ai.nomibot.remote.RemoteCommands
import ai.nomibot.remote.RemoteQueries
import ai.nomibot.remote.ScoutConfigPatchDto
import ai.nomibot.remote.ScoutDashboardDto
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.catch
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch

enum class RemoteTab(val label: String) {
    Chats("Chats"),
    Channels("Channels"),
    Scout("Scout"),
    Plugins("Plugins"),
    Host("Host"),
}

data class ActiveConversationTarget(
    val conversationId: String,
    val title: String,
    val isChannel: Boolean,
    val agentId: String? = null,
    val channelId: String? = null,
)

data class RemoteUiState(
    val connectionState: String = "disconnected",
    val pairedHost: PairedHostInfoDto? = null,
    val activeTab: RemoteTab = RemoteTab.Chats,
    val isPairing: Boolean = false,
    val pairingError: String? = null,
    val bannerMessage: String? = null,
    val agents: List<AgentStatusDto> = emptyList(),
    val agentsLoading: Boolean = false,
    val agentsError: String? = null,
    val activeConversation: ActiveConversationTarget? = null,
    val conversationSnapshot: ConversationDto? = null,
    val conversationLoading: Boolean = false,
    val conversationError: String? = null,
    val streamingDraft: String? = null,
    val streamingThinking: String? = null,
    val channels: List<ChannelDto> = emptyList(),
    val channelsLoading: Boolean = false,
    val channelsError: String? = null,
    val scout: ScoutDashboardDto? = null,
    val scoutLoading: Boolean = false,
    val scoutError: String? = null,
    val plugins: PluginsStudioDto? = null,
    val pluginsLoading: Boolean = false,
    val pluginsError: String? = null,
    val memory: MemoryExplorerDto? = null,
    val memoryQuery: String = "",
    val memoryLoading: Boolean = false,
    val hostStatus: HostStatusDto? = null,
    val hostLoading: Boolean = false,
    val hostError: String? = null,
)

class RemoteAppController(
    private val client: RemoteClientGateway,
    val platformName: String,
    val defaultDeviceName: String,
    dispatcher: CoroutineDispatcher = Dispatchers.Main.immediate,
) {
    private val scope = CoroutineScope(SupervisorJob() + dispatcher)
    private var eventJob: Job? = null
    private var globalLiveJob: Job? = null
    private var convLiveJob: Job? = null
    private var lastSeq: ULong = 0u

    private val _state = MutableStateFlow(
        RemoteUiState(
            connectionState = client.connectionState.value,
            pairedHost = client.pairedHost.value,
        ),
    )
    val state: StateFlow<RemoteUiState> = _state.asStateFlow()

    init {
        scope.launch {
            client.connectionState.collect { conn ->
                _state.update { it.copy(connectionState = conn) }
            }
        }
        scope.launch {
            client.pairedHost.collect { host ->
                _state.update { it.copy(pairedHost = host) }
            }
        }
        if (client.pairedHost.value != null) {
            scope.launch {
                connectAndSync()
            }
        }
    }

    fun selectTab(tab: RemoteTab) {
        _state.update { it.copy(activeTab = tab, activeConversation = null, conversationSnapshot = null) }
        stopConversationStream()
        when (tab) {
            RemoteTab.Chats -> refreshAgents()
            RemoteTab.Channels -> refreshChannels()
            RemoteTab.Scout -> refreshScout()
            RemoteTab.Plugins -> {
                refreshPlugins()
                refreshMemory(_state.value.memoryQuery)
            }
            RemoteTab.Host -> refreshHostStatus()
        }
    }

    fun clearBanner() {
        _state.update { it.copy(bannerMessage = null) }
    }

    fun pair(hostUrl: String, code: String, deviceName: String) {
        if (hostUrl.isBlank() || code.isBlank()) {
            _state.update { it.copy(pairingError = "Enter both the host address and the pairing code.") }
            return
        }
        scope.launch {
            _state.update { it.copy(isPairing = true, pairingError = null) }
            try {
                client.pair(hostUrl, code, deviceName.ifBlank { defaultDeviceName }, platformName)
                _state.update { it.copy(isPairing = false, pairingError = null) }
                startStreams()
                refreshAll()
            } catch (t: Throwable) {
                _state.update {
                    it.copy(
                        isPairing = false,
                        pairingError = t.toFriendlyMessage("Could not pair with this host. Check the address and code, then try again."),
                    )
                }
            }
        }
    }

    fun reconnect() {
        scope.launch { connectAndSync() }
    }

    fun disconnect() {
        scope.launch {
            stopStreams()
            client.disconnect()
        }
    }

    fun unpair() {
        scope.launch {
            stopStreams()
            try {
                client.unpair()
                _state.value = RemoteUiState(
                    connectionState = client.connectionState.value,
                    pairedHost = null,
                )
            } catch (t: Throwable) {
                _state.update {
                    it.copy(bannerMessage = t.toFriendlyMessage("Could not remove this host right now."))
                }
            }
        }
    }

    fun openAgentConversation(agent: AgentStatusDto) {
        val target = ActiveConversationTarget(
            conversationId = agent.agent.id,
            title = agent.agent.name,
            isChannel = false,
            agentId = agent.agent.id,
        )
        openConversation(target)
    }

    fun openChannelConversation(channel: ChannelDto) {
        val target = ActiveConversationTarget(
            conversationId = channel.id,
            title = "#${channel.name}",
            isChannel = true,
            channelId = channel.id,
        )
        openConversation(target)
    }

    private fun openConversation(target: ActiveConversationTarget) {
        _state.update {
            it.copy(
                activeConversation = target,
                conversationSnapshot = null,
                conversationError = null,
                streamingDraft = null,
                streamingThinking = null,
            )
        }
        refreshActiveConversation()
        startConversationStream(target.conversationId)
    }

    fun closeConversation() {
        stopConversationStream()
        _state.update {
            it.copy(
                activeConversation = null,
                conversationSnapshot = null,
                streamingDraft = null,
                streamingThinking = null,
            )
        }
        refreshAgents()
    }

    fun sendMessage(text: String) {
        val target = _state.value.activeConversation ?: return
        val trimmed = text.trim()
        if (trimmed.isEmpty()) return
        val cmd = if (target.isChannel && target.channelId != null) {
            RemoteCommands.sendChannelMessage(target.channelId, trimmed)
        } else {
            val agentId = target.agentId ?: target.conversationId
            RemoteCommands.sendAgentMessage(agentId, trimmed, _state.value.conversationSnapshot?.threadId)
        }
        dispatchAndRefresh(cmd) { refreshActiveConversation() }
    }

    fun stopActiveConversation() {
        val target = _state.value.activeConversation ?: return
        dispatchAndRefresh(RemoteCommands.stopConversation(target.conversationId)) {
            refreshActiveConversation()
        }
    }

    fun queueControl(action: String, itemId: String? = null) {
        val agentId = _state.value.activeConversation?.agentId ?: return
        dispatchAndRefresh(RemoteCommands.queueControl(agentId, action, itemId)) {
            refreshActiveConversation()
        }
    }

    fun resolveApproval(requestId: String, decision: String) {
        dispatchAndRefresh(RemoteCommands.resolveApproval(requestId, decision)) {
            refreshActiveConversation()
            refreshAgents()
        }
    }

    fun answerPrompt(requestId: String, answers: Map<String, List<String>>) {
        if (answers.isEmpty()) return
        dispatchAndRefresh(RemoteCommands.answerPrompt(requestId, answers)) {
            refreshActiveConversation()
        }
    }

    fun acceptSkillSuggestion(messageId: String, slug: String, skillMd: String) {
        dispatchAndRefresh(RemoteCommands.acceptSkillSuggestion(messageId, slug, skillMd)) {
            _state.update { it.copy(bannerMessage = "Skill installed on host.") }
            refreshActiveConversation()
        }
    }

    fun updateScoutConfig(patch: ScoutConfigPatchDto) {
        dispatchAndRefresh(RemoteCommands.updateScoutConfig(patch)) { refreshScout() }
    }

    fun actOnFollowUp(itemId: String, action: String) {
        dispatchAndRefresh(RemoteCommands.actOnFollowUp(itemId, action)) { refreshScout() }
    }

    fun runRoutineNow(routineId: String) {
        dispatchAndRefresh(RemoteCommands.runRoutineNow(routineId)) {
            _state.update { it.copy(bannerMessage = "Routine started on host.") }
            refreshScout()
        }
    }

    fun toggleSkill(slug: String, enabled: Boolean, agentId: String? = null) {
        dispatchAndRefresh(RemoteCommands.toggleSkill(slug, enabled, agentId)) { refreshPlugins() }
    }

    fun revokeMcpGrant(grantId: String) {
        dispatchAndRefresh(RemoteCommands.revokeMcpServerGrant(grantId)) { refreshPlugins() }
    }

    fun searchMemory(query: String) {
        _state.update { it.copy(memoryQuery = query) }
        refreshMemory(query)
    }

    fun deleteMemory(memoryId: String) {
        dispatchAndRefresh(RemoteCommands.deleteMemory(memoryId)) { refreshMemory(_state.value.memoryQuery) }
    }

    fun refreshAgents() {
        scope.launch {
            _state.update { it.copy(agentsLoading = true, agentsError = null) }
            try {
                val resp = client.query(RemoteQueries.agentList())
                lastSeq = maxOf(lastSeq, resp.asOfSeq)
                val dto = NomiBotJson.decodeFromString<AgentListDto>(resp.dataJson)
                _state.update { it.copy(agents = dto.agents, agentsLoading = false) }
            } catch (t: Throwable) {
                _state.update {
                    it.copy(agentsLoading = false, agentsError = t.toFriendlyMessage("Could not load agents from host."))
                }
            }
        }
    }

    fun refreshChannels() {
        scope.launch {
            _state.update { it.copy(channelsLoading = true, channelsError = null) }
            try {
                val resp = client.query(RemoteQueries.channelList())
                lastSeq = maxOf(lastSeq, resp.asOfSeq)
                val dto = NomiBotJson.decodeFromString<ChannelListDto>(resp.dataJson)
                _state.update { it.copy(channels = dto.channels, channelsLoading = false) }
            } catch (t: Throwable) {
                _state.update {
                    it.copy(channelsLoading = false, channelsError = t.toFriendlyMessage("Could not load channels from host."))
                }
            }
        }
    }

    fun refreshScout() {
        scope.launch {
            _state.update { it.copy(scoutLoading = true, scoutError = null) }
            try {
                val resp = client.query(RemoteQueries.scoutDashboard())
                lastSeq = maxOf(lastSeq, resp.asOfSeq)
                val dto = NomiBotJson.decodeFromString<ScoutDashboardDto>(resp.dataJson)
                _state.update { it.copy(scout = dto, scoutLoading = false) }
            } catch (t: Throwable) {
                _state.update {
                    it.copy(scoutLoading = false, scoutError = t.toFriendlyMessage("Could not load Scout updates."))
                }
            }
        }
    }

    fun refreshPlugins() {
        scope.launch {
            _state.update { it.copy(pluginsLoading = true, pluginsError = null) }
            try {
                val resp = client.query(RemoteQueries.pluginsStudio())
                lastSeq = maxOf(lastSeq, resp.asOfSeq)
                val dto = NomiBotJson.decodeFromString<PluginsStudioDto>(resp.dataJson)
                _state.update { it.copy(plugins = dto, pluginsLoading = false) }
            } catch (t: Throwable) {
                _state.update {
                    it.copy(pluginsLoading = false, pluginsError = t.toFriendlyMessage("Could not load plugins from host."))
                }
            }
        }
    }

    fun refreshMemory(query: String) {
        scope.launch {
            _state.update { it.copy(memoryLoading = true) }
            try {
                val resp = client.query(RemoteQueries.memoryExplorer(query.takeIf { it.isNotBlank() }))
                val dto = NomiBotJson.decodeFromString<MemoryExplorerDto>(resp.dataJson)
                _state.update { it.copy(memory = dto, memoryLoading = false) }
            } catch (_: Throwable) {
                _state.update { it.copy(memoryLoading = false) }
            }
        }
    }

    fun refreshHostStatus() {
        scope.launch {
            _state.update { it.copy(hostLoading = true, hostError = null) }
            try {
                val resp = client.query(RemoteQueries.hostStatus())
                val dto = NomiBotJson.decodeFromString<HostStatusDto>(resp.dataJson)
                _state.update { it.copy(hostStatus = dto, hostLoading = false) }
            } catch (t: Throwable) {
                _state.update {
                    it.copy(hostLoading = false, hostError = t.toFriendlyMessage("Could not reach host status."))
                }
            }
        }
    }

    fun refreshActiveConversation() {
        val target = _state.value.activeConversation ?: return
        scope.launch {
            _state.update { it.copy(conversationLoading = it.conversationSnapshot == null, conversationError = null) }
            try {
                val resp = client.query(RemoteQueries.conversation(target.conversationId))
                lastSeq = maxOf(lastSeq, resp.asOfSeq)
                val dto = NomiBotJson.decodeFromString<ConversationDto>(resp.dataJson)
                _state.update {
                    if (it.activeConversation?.conversationId == target.conversationId) {
                        it.copy(
                            conversationSnapshot = dto,
                            conversationLoading = false,
                            streamingDraft = dto.streamingDraft,
                            streamingThinking = dto.streamingThinking,
                        )
                    } else {
                        it
                    }
                }
            } catch (t: Throwable) {
                _state.update {
                    it.copy(
                        conversationLoading = false,
                        conversationError = t.toFriendlyMessage("Could not load this conversation."),
                    )
                }
            }
        }
    }

    private suspend fun connectAndSync() {
        try {
            client.connect()
            startStreams()
            refreshAll()
        } catch (t: Throwable) {
            _state.update {
                it.copy(bannerMessage = t.toFriendlyMessage("Host is currently unreachable. Pull or tap Reconnect to try again."))
            }
        }
    }

    private fun refreshAll() {
        refreshAgents()
        refreshChannels()
        refreshScout()
        refreshPlugins()
        refreshMemory(_state.value.memoryQuery)
        refreshHostStatus()
    }

    private fun dispatchAndRefresh(commandJson: String, onSuccess: () -> Unit) {
        scope.launch {
            try {
                client.dispatch(commandJson)
                onSuccess()
            } catch (t: Throwable) {
                _state.update {
                    it.copy(bannerMessage = t.toFriendlyMessage("That action could not be completed on the host."))
                }
            }
        }
    }

    private fun startStreams() {
        stopStreams()
        eventJob = scope.launch {
            client.events(lastSeq)
                .catch { }
                .collect { env ->
                    lastSeq = maxOf(lastSeq, env.seq.toULong())
                    when (env.event.type) {
                        "agent_created", "agent_updated", "agent_deleted", "queue_updated",
                        "approval_requested", "approval_resolved", "prompt_requested",
                        -> {
                            refreshAgents()
                            if (env.event.conversationId == _state.value.activeConversation?.conversationId ||
                                env.event.agentId == _state.value.activeConversation?.agentId
                            ) {
                                refreshActiveConversation()
                            }
                        }
                        "message_posted", "context_compacted" -> {
                            if (env.event.conversationId == _state.value.activeConversation?.conversationId) {
                                refreshActiveConversation()
                            }
                        }
                        "channel_updated" -> refreshChannels()
                        "scout_config_updated", "follow_up_changed", "routine_updated", "routine_run_finished" -> refreshScout()
                        "plugins_changed" -> refreshPlugins()
                        "memory_changed" -> refreshMemory(_state.value.memoryQuery)
                        "pairing_changed" -> refreshHostStatus()
                        "resync_required" -> refreshAll()
                    }
                }
        }
        globalLiveJob = scope.launch {
            client.live(conversationId = null)
                .catch { }
                .collect { note ->
                    if (note.type == "agent_phase_changed" && note.agentId != null && note.phase != null) {
                        _state.update { current ->
                            current.copy(
                                agents = current.agents.map { item ->
                                    if (item.agent.id == note.agentId) item.copy(phase = note.phase!!) else item
                                },
                            )
                        }
                    }
                }
        }
    }

    private fun startConversationStream(conversationId: String) {
        stopConversationStream()
        convLiveJob = scope.launch {
            client.live(conversationId)
                .catch { }
                .collect { note ->
                    when (note.type) {
                        "text_delta" -> if (note.delta != null) {
                            _state.update { it.copy(streamingDraft = (it.streamingDraft ?: "") + note.delta) }
                        }
                        "thinking_delta" -> if (note.delta != null) {
                            _state.update { it.copy(streamingThinking = (it.streamingThinking ?: "") + note.delta) }
                        }
                        "agent_phase_changed" -> if (note.phase != null) {
                            _state.update { current ->
                                current.copy(
                                    conversationSnapshot = current.conversationSnapshot?.copy(phase = note.phase!!),
                                )
                            }
                            if (note.phase == "idle" || note.phase == "stopped" || note.phase == "failed") {
                                refreshActiveConversation()
                            }
                        }
                    }
                }
        }
    }

    private fun stopConversationStream() {
        convLiveJob?.cancel()
        convLiveJob = null
    }

    private fun stopStreams() {
        eventJob?.cancel()
        eventJob = null
        globalLiveJob?.cancel()
        globalLiveJob = null
        stopConversationStream()
    }

    fun dispose() {
        stopStreams()
        scope.cancel()
    }

    private fun Throwable.toFriendlyMessage(fallback: String): String = when (this) {
        is RemoteClientException -> message.takeIf { it.isNotBlank() && !it.contains("http", ignoreCase = true) } ?: fallback
        else -> fallback
    }
}
