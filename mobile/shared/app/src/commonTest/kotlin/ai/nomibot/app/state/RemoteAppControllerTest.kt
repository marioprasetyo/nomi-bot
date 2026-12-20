package ai.nomibot.app.state

import ai.nomibot.remote.AgentListDto
import ai.nomibot.remote.AgentProfileDto
import ai.nomibot.remote.AgentStatusDto
import ai.nomibot.remote.ChannelDto
import ai.nomibot.remote.ChannelListDto
import ai.nomibot.remote.CommandOutcome
import ai.nomibot.remote.ConversationDto
import ai.nomibot.remote.DomainEventDto
import ai.nomibot.remote.DomainEventEnvelopeDto
import ai.nomibot.remote.HostStatusDto
import ai.nomibot.remote.LiveNotificationDto
import ai.nomibot.remote.MemoryExplorerDto
import ai.nomibot.remote.NomiBotJson
import ai.nomibot.remote.PairedHostInfoDto
import ai.nomibot.remote.PluginsStudioDto
import ai.nomibot.remote.RemoteClientException
import ai.nomibot.remote.RemoteClientGateway
import ai.nomibot.remote.ScoutConfigPatchDto
import ai.nomibot.remote.ScoutDashboardDto
import ai.nomibot.remote.SnapshotResponse
import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.test.StandardTestDispatcher
import kotlinx.coroutines.test.advanceUntilIdle
import kotlinx.coroutines.test.runTest
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNotNull
import kotlin.test.assertNull
import kotlin.test.assertTrue

private class FakeRemoteClientGateway(
    initialHost: PairedHostInfoDto? = null,
) : RemoteClientGateway {
    private val _connectionState = MutableStateFlow(if (initialHost != null) "connected" else "disconnected")
    override val connectionState: StateFlow<String> = _connectionState.asStateFlow()

    private val _pairedHost = MutableStateFlow(initialHost)
    override val pairedHost: StateFlow<PairedHostInfoDto?> = _pairedHost.asStateFlow()

    val dispatchedCommands = mutableListOf<String>()
    val queriedJsons = mutableListOf<String>()
    var pairFailure: Throwable? = null
    var dispatchFailure: Throwable? = null
    var connectCalls = 0
    var disconnectCalls = 0

    val eventsFlow = MutableSharedFlow<DomainEventEnvelopeDto>(extraBufferCapacity = 16)
    val liveFlow = MutableSharedFlow<LiveNotificationDto>(extraBufferCapacity = 16)

    private val sampleAgent = AgentStatusDto(
        agent = AgentProfileDto(id = "atlas", name = "Atlas", title = "Lead"),
        phase = "idle",
    )
    private val sampleChannel = ChannelDto(id = "launch-room", name = "Launch Room")

    override fun refreshState() = Unit

    override suspend fun pair(hostUrl: String, code: String, deviceName: String, platform: String): PairedHostInfoDto {
        pairFailure?.let { throw it }
        val info = PairedHostInfoDto(hostUrl = hostUrl, hostId = "h-1", hostName = "Host", deviceId = "d-1")
        _pairedHost.value = info
        _connectionState.value = "connected"
        return info
    }

    override suspend fun connect() {
        connectCalls += 1
        _connectionState.value = "connected"
    }

    override suspend fun disconnect() {
        disconnectCalls += 1
        _connectionState.value = "disconnected"
    }

    override suspend fun unpair() {
        _pairedHost.value = null
        _connectionState.value = "disconnected"
    }

    override suspend fun dispatch(commandJson: String): CommandOutcome {
        dispatchFailure?.let { throw it }
        dispatchedCommands += commandJson
        return CommandOutcome("cmd-${dispatchedCommands.size}", dispatchedCommands.size.toULong(), "{}")
    }

    override suspend fun query(queryJson: String): SnapshotResponse {
        queriedJsons += queryJson
        val payload = when {
            queryJson.contains("agent_list") ->
                NomiBotJson.encodeToString(AgentListDto.serializer(), AgentListDto(listOf(sampleAgent)))
            queryJson.contains("channel_list") ->
                NomiBotJson.encodeToString(ChannelListDto.serializer(), ChannelListDto(listOf(sampleChannel)))
            queryJson.contains("scout_dashboard") ->
                NomiBotJson.encodeToString(ScoutDashboardDto.serializer(), ScoutDashboardDto())
            queryJson.contains("plugins_studio") ->
                NomiBotJson.encodeToString(PluginsStudioDto.serializer(), PluginsStudioDto())
            queryJson.contains("memory_explorer") ->
                NomiBotJson.encodeToString(MemoryExplorerDto.serializer(), MemoryExplorerDto(totalCount = 1))
            queryJson.contains("host_status") ->
                NomiBotJson.encodeToString(HostStatusDto.serializer(), HostStatusDto(hostId = "h-1", hostName = "Host"))
            queryJson.contains("conversation") ->
                NomiBotJson.encodeToString(
                    ConversationDto.serializer(),
                    ConversationDto(conversationId = "atlas", threadId = "main", phase = "idle"),
                )
            else -> "{}"
        }
        return SnapshotResponse(asOfSeq = 10u, capturedAtMs = 1000u, dataJson = payload)
    }

    override fun events(afterSeq: ULong): Flow<DomainEventEnvelopeDto> = eventsFlow
    override fun live(conversationId: String?): Flow<LiveNotificationDto> = liveFlow
}

@OptIn(ExperimentalCoroutinesApi::class)
class RemoteAppControllerTest {
    @Test
    fun pair_validates_blank_inputs_and_handles_success_and_error() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val fake = FakeRemoteClientGateway()
        val controller = RemoteAppController(fake, "android", "Pixel", dispatcher)

        controller.pair("", "", "Pixel")
        assertNotNull(controller.state.value.pairingError)
        assertNull(controller.state.value.pairedHost)

        // Sanitizes error messages that leak raw http URLs.
        fake.pairFailure = RemoteClientException("transport", "http://10.0.0.1 failed", true)
        controller.pair("http://10.0.0.1", "123456", "Pixel")
        advanceUntilIdle()
        assertFalse(controller.state.value.isPairing)
        assertEquals(
            "Could not pair with this host. Check the address and code, then try again.",
            controller.state.value.pairingError,
        )

        fake.pairFailure = null
        controller.pair("http://10.0.0.1:7420", "123456", "")
        advanceUntilIdle()
        assertNotNull(controller.state.value.pairedHost)
        assertNull(controller.state.value.pairingError)
        assertEquals(1, controller.state.value.agents.size)
        assertEquals(1, controller.state.value.channels.size)
        controller.dispose()
    }

    @Test
    fun tabs_conversations_commands_and_banner_work() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val host = PairedHostInfoDto("http://host:7420", "h-1", "Host", "d-1")
        val fake = FakeRemoteClientGateway(initialHost = host)
        val controller = RemoteAppController(fake, "ios", "iPhone", dispatcher)
        advanceUntilIdle()

        assertEquals(1, fake.connectCalls)
        controller.selectTab(RemoteTab.Channels)
        advanceUntilIdle()
        assertEquals(RemoteTab.Channels, controller.state.value.activeTab)

        controller.selectTab(RemoteTab.Scout)
        advanceUntilIdle()
        assertNotNull(controller.state.value.scout)

        controller.selectTab(RemoteTab.Plugins)
        advanceUntilIdle()
        assertNotNull(controller.state.value.plugins)
        assertEquals(1, controller.state.value.memory?.totalCount)

        controller.selectTab(RemoteTab.Host)
        advanceUntilIdle()
        assertEquals("h-1", controller.state.value.hostStatus?.hostId)

        val agent = controller.state.value.agents.first()
        controller.openAgentConversation(agent)
        advanceUntilIdle()
        assertEquals("atlas", controller.state.value.activeConversation?.conversationId)

        // Blank message is ignored.
        controller.sendMessage("   ")
        advanceUntilIdle()
        assertTrue(fake.dispatchedCommands.isEmpty())

        controller.sendMessage("  hello crew  ")
        controller.stopActiveConversation()
        controller.queueControl("pause", "q-1")
        controller.resolveApproval("req-1", "allow_once")
        controller.answerPrompt("p-1", mapOf("q1" to listOf("Yes")))
        controller.acceptSkillSuggestion("m-1", "brief", "---")
        controller.updateScoutConfig(ScoutConfigPatchDto(enabled = false))
        controller.actOnFollowUp("f-1", "done")
        controller.runRoutineNow("rt-1")
        controller.toggleSkill("brief", false, "atlas")
        controller.revokeMcpGrant("g-1")
        controller.searchMemory("tdd")
        controller.deleteMemory("mem-1")
        advanceUntilIdle()

        assertEquals(12, fake.dispatchedCommands.size)
        assertEquals("tdd", controller.state.value.memoryQuery)
        assertNotNull(controller.state.value.bannerMessage)
        controller.clearBanner()
        assertNull(controller.state.value.bannerMessage)

        controller.closeConversation()
        advanceUntilIdle()
        assertNull(controller.state.value.activeConversation)

        controller.openChannelConversation(ChannelDto(id = "launch-room", name = "Launch Room"))
        advanceUntilIdle()
        assertEquals("#Launch Room", controller.state.value.activeConversation?.title)
        controller.sendMessage("status update")
        advanceUntilIdle()
        assertTrue(fake.dispatchedCommands.last().contains("launch-room"))

        controller.dispose()
    }

    @Test
    fun streams_update_phase_and_draft_and_unpair_resets_state() = runTest {
        val dispatcher = StandardTestDispatcher(testScheduler)
        val host = PairedHostInfoDto("http://host:7420", "h-1", "Host", "d-1")
        val fake = FakeRemoteClientGateway(initialHost = host)
        val controller = RemoteAppController(fake, "android", "Pixel", dispatcher)
        advanceUntilIdle()

        val agent = controller.state.value.agents.first()
        controller.openAgentConversation(agent)
        advanceUntilIdle()

        fake.liveFlow.emit(LiveNotificationDto(type = "agent_phase_changed", agentId = "atlas", phase = "thinking"))
        fake.liveFlow.emit(LiveNotificationDto(type = "text_delta", conversationId = "atlas", delta = "Hel"))
        fake.liveFlow.emit(LiveNotificationDto(type = "text_delta", conversationId = "atlas", delta = "lo"))
        fake.liveFlow.emit(LiveNotificationDto(type = "thinking_delta", conversationId = "atlas", delta = "Plan"))
        advanceUntilIdle()

        assertEquals("thinking", controller.state.value.agents.first().phase)
        assertEquals("Hello", controller.state.value.streamingDraft)
        assertEquals("Plan", controller.state.value.streamingThinking)

        val beforeQueries = fake.queriedJsons.size
        fake.eventsFlow.emit(
            DomainEventEnvelopeDto(seq = 20L, event = DomainEventDto(type = "channel_updated")),
        )
        advanceUntilIdle()
        assertTrue(fake.queriedJsons.size > beforeQueries)

        controller.disconnect()
        advanceUntilIdle()
        assertEquals(1, fake.disconnectCalls)

        controller.reconnect()
        advanceUntilIdle()
        assertEquals(2, fake.connectCalls)

        controller.unpair()
        advanceUntilIdle()
        assertNull(controller.state.value.pairedHost)
        assertTrue(controller.state.value.agents.isEmpty())
        controller.dispose()
    }
}
