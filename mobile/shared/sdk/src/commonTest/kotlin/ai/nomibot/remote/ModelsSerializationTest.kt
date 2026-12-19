package ai.nomibot.remote

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertIs
import kotlin.test.assertTrue

class ModelsSerializationTest {
    @Test
    fun decodes_workspace_overview_and_ignores_unknown_keys() {
        val raw = """
            {
              "host_name": "Studio",
              "unknown_future_field": true,
              "agents": [
                {
                  "agent": {
                    "id": "atlas",
                    "name": "Atlas",
                    "title": "Lead",
                    "model_id": "llama3.2",
                    "pinned": true
                  },
                  "phase": "thinking",
                  "queued_count": 2,
                  "pending_approvals": 1
                }
              ],
              "channels": [{"id": "launch-room", "name": "Launch Room"}],
              "scout_today_count": 3
            }
        """.trimIndent()

        val dto = NomiBotJson.decodeFromString<WorkspaceOverviewDto>(raw)
        assertEquals("Studio", dto.hostName)
        assertEquals(1, dto.agents.size)
        assertEquals("thinking", dto.agents[0].phase)
        assertEquals(2, dto.agents[0].queuedCount)
        assertEquals(1, dto.agents[0].pendingApprovals)
        assertEquals("launch-room", dto.channels[0].id)
        assertEquals(3, dto.scoutTodayCount)
    }

    @Test
    fun round_trips_all_content_block_variants() {
        val blocks: List<ContentBlockDto> = listOf(
            ContentBlockDto.Text("Hello"),
            ContentBlockDto.Reasoning("Thinking..."),
            ContentBlockDto.ToolCall(callId = "c1", name = "read", output = "ok", isError = false),
            ContentBlockDto.SubagentCard(
                subagentId = "sa1",
                title = "Research",
                role = "Helper",
                status = "completed",
                steps = listOf(SubagentStepDto("s1", "tool", "Searched")),
                summary = "Done",
            ),
            ContentBlockDto.AskUser(
                requestId = "q1",
                questions = listOf(AskQuestionItemDto("i1", "Pick?", options = listOf("A", "B"))),
                answered = true,
            ),
            ContentBlockDto.Approval("ap1", "write", "Write file", "/tmp/a.txt", "pending"),
            ContentBlockDto.Plan(2, "Launch plan", "- Step 1"),
            ContentBlockDto.Todos(listOf(TodoItemDto("t1", "Ship", "done"))),
            ContentBlockDto.Table("Metrics", listOf("k", "v"), emptyList(), truncated = false),
            ContentBlockDto.Stopped("User stopped", listOf("build")),
            ContentBlockDto.FileArtifact("/tmp/out.md", "Report", "text/markdown"),
            ContentBlockDto.SkillSuggestion("brief", "Brief", "Concise", "---\n---", accepted = true),
        )

        val encoded = NomiBotJson.encodeToString(ConversationDto.serializer(), ConversationDto(
            conversationId = "atlas",
            threadId = "main",
            messages = listOf(
                MessageDto(
                    id = "m1",
                    conversationId = "atlas",
                    threadId = "main",
                    text = "Hi",
                    blocks = blocks,
                ),
            ),
            contextBudget = ContextBudgetDto(usedTokens = 512, contextWindow = 8192),
        ))

        val decoded = NomiBotJson.decodeFromString<ConversationDto>(encoded)
        assertEquals(12, decoded.messages[0].blocks.size)
        assertIs<ContentBlockDto.Text>(decoded.messages[0].blocks[0])
        assertIs<ContentBlockDto.Reasoning>(decoded.messages[0].blocks[1])
        assertIs<ContentBlockDto.ToolCall>(decoded.messages[0].blocks[2])
        assertIs<ContentBlockDto.SubagentCard>(decoded.messages[0].blocks[3])
        assertIs<ContentBlockDto.AskUser>(decoded.messages[0].blocks[4])
        assertIs<ContentBlockDto.Approval>(decoded.messages[0].blocks[5])
        assertIs<ContentBlockDto.Plan>(decoded.messages[0].blocks[6])
        assertIs<ContentBlockDto.Todos>(decoded.messages[0].blocks[7])
        assertIs<ContentBlockDto.Table>(decoded.messages[0].blocks[8])
        assertIs<ContentBlockDto.Stopped>(decoded.messages[0].blocks[9])
        assertIs<ContentBlockDto.FileArtifact>(decoded.messages[0].blocks[10])
        assertIs<ContentBlockDto.SkillSuggestion>(decoded.messages[0].blocks[11])
        assertEquals(512, decoded.contextBudget?.usedTokens)
    }

    @Test
    fun decodes_scout_plugins_memory_host_events_and_live_notifications() {
        val scout = NomiBotJson.decodeFromString<ScoutDashboardDto>(
            """{"config":{"enabled":true,"daily_review_cap":8},"today":[{"id":"f1","agent_id":"scout","title":"Check PR"}]}""",
        )
        assertTrue(scout.config.enabled)
        assertEquals(8, scout.config.dailyReviewCap)
        assertEquals("f1", scout.today[0].id)

        val plugins = NomiBotJson.decodeFromString<PluginsStudioDto>(
            """{"providers":[{"id":"ollama","label":"Ollama"}],"skills":[{"slug":"brief","name":"Brief","enabled":false}]}""",
        )
        assertEquals("ollama", plugins.providers[0].id)
        assertEquals("brief", plugins.skills[0].slug)

        val memory = NomiBotJson.decodeFromString<MemoryExplorerDto>(
            """{"backend":{"kind":"local_sqlite"},"items":[{"id":"m1","content":"Use TDD"}],"total_count":1}""",
        )
        assertEquals(1, memory.totalCount)
        assertEquals("Use TDD", memory.items[0].content)

        val host = NomiBotJson.decodeFromString<HostStatusDto>(
            """{"host_id":"h1","host_name":"Mac","paired_devices":[{"id":"d1","name":"Pixel"}],"uptime_secs":12}""",
        )
        assertEquals("h1", host.hostId)
        assertEquals("Pixel", host.pairedDevices[0].name)

        val env = NomiBotJson.decodeFromString<DomainEventEnvelopeDto>(
            """{"seq":42,"timestamp_ms":99,"event":{"type":"message_posted","conversation_id":"atlas"}}""",
        )
        assertEquals(42L, env.seq)
        assertEquals("message_posted", env.event.type)
        assertEquals("atlas", env.event.conversationId)

        val live = NomiBotJson.decodeFromString<LiveNotificationDto>(
            """{"type":"text_delta","conversation_id":"atlas","delta":"hello"}""",
        )
        assertEquals("text_delta", live.type)
        assertEquals("hello", live.delta)
    }
}
