package ai.nomibot.remote

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertNull
import kotlin.test.assertTrue

class RemoteCommandsAndQueriesTest {
    private val json = Json

    @Test
    fun queries_encode_expected_kind_and_optional_fields() {
        assertEquals(
            "workspace_overview",
            json.parseToJsonElement(RemoteQueries.workspaceOverview()).jsonObject["kind"]?.jsonPrimitive?.content,
        )
        assertEquals(
            "agent_list",
            json.parseToJsonElement(RemoteQueries.agentList()).jsonObject["kind"]?.jsonPrimitive?.content,
        )
        assertEquals(
            "channel_list",
            json.parseToJsonElement(RemoteQueries.channelList()).jsonObject["kind"]?.jsonPrimitive?.content,
        )
        assertEquals(
            "scout_dashboard",
            json.parseToJsonElement(RemoteQueries.scoutDashboard()).jsonObject["kind"]?.jsonPrimitive?.content,
        )
        assertEquals(
            "plugins_studio",
            json.parseToJsonElement(RemoteQueries.pluginsStudio()).jsonObject["kind"]?.jsonPrimitive?.content,
        )
        assertEquals(
            "host_status",
            json.parseToJsonElement(RemoteQueries.hostStatus()).jsonObject["kind"]?.jsonPrimitive?.content,
        )

        val convDefault = json.parseToJsonElement(RemoteQueries.conversation("atlas")).jsonObject
        assertEquals("conversation", convDefault["kind"]?.jsonPrimitive?.content)
        assertEquals("atlas", convDefault["conversation_id"]?.jsonPrimitive?.content)
        assertNull(convDefault["thread_id"])
        assertEquals(100, convDefault["limit"]?.jsonPrimitive?.int)

        val convFull = json.parseToJsonElement(RemoteQueries.conversation("atlas", "t-1", 50)).jsonObject
        assertEquals("t-1", convFull["thread_id"]?.jsonPrimitive?.content)
        assertEquals(50, convFull["limit"]?.jsonPrimitive?.int)

        val memBlank = json.parseToJsonElement(RemoteQueries.memoryExplorer("   ", "")).jsonObject
        assertEquals("memory_explorer", memBlank["kind"]?.jsonPrimitive?.content)
        assertNull(memBlank["query"])
        assertNull(memBlank["scope_id"])

        val memFiltered = json.parseToJsonElement(RemoteQueries.memoryExplorer("gpui", "atlas")).jsonObject
        assertEquals("gpui", memFiltered["query"]?.jsonPrimitive?.content)
        assertEquals("atlas", memFiltered["scope_id"]?.jsonPrimitive?.content)
    }

    @Test
    fun commands_encode_messages_controls_and_approvals() {
        val agentMsg = json.parseToJsonElement(RemoteCommands.sendAgentMessage("atlas", "hi", "t-2")).jsonObject
        assertEquals("send_message", agentMsg["type"]?.jsonPrimitive?.content)
        assertEquals("agent", agentMsg["target"]?.jsonObject?.get("kind")?.jsonPrimitive?.content)
        assertEquals("atlas", agentMsg["target"]?.jsonObject?.get("agent_id")?.jsonPrimitive?.content)
        assertEquals("t-2", agentMsg["target"]?.jsonObject?.get("thread_id")?.jsonPrimitive?.content)
        assertEquals("hi", agentMsg["text"]?.jsonPrimitive?.content)
        assertTrue(agentMsg["attachments"] is JsonArray)

        val chanMsg = json.parseToJsonElement(RemoteCommands.sendChannelMessage("launch-room", "update")).jsonObject
        assertEquals("channel", chanMsg["target"]?.jsonObject?.get("kind")?.jsonPrimitive?.content)
        assertEquals("launch-room", chanMsg["target"]?.jsonObject?.get("channel_id")?.jsonPrimitive?.content)

        val stopConv = json.parseToJsonElement(RemoteCommands.stopConversation("c-1")).jsonObject
        assertEquals("stop_agent", stopConv["type"]?.jsonPrimitive?.content)
        assertEquals("this_chat", stopConv["scope"]?.jsonObject?.get("scope")?.jsonPrimitive?.content)
        assertEquals("c-1", stopConv["scope"]?.jsonObject?.get("conversation_id")?.jsonPrimitive?.content)

        val stopAgent = json.parseToJsonElement(RemoteCommands.stopAgent("atlas")).jsonObject
        assertEquals("agent", stopAgent["scope"]?.jsonObject?.get("scope")?.jsonPrimitive?.content)
        assertEquals("atlas", stopAgent["scope"]?.jsonObject?.get("agent_id")?.jsonPrimitive?.content)

        val queue = json.parseToJsonElement(RemoteCommands.queueControl("atlas", "pause", "q-1")).jsonObject
        assertEquals("queue_control", queue["type"]?.jsonPrimitive?.content)
        assertEquals("q-1", queue["item_id"]?.jsonPrimitive?.content)
        assertEquals("pause", queue["action"]?.jsonPrimitive?.content)

        val approval = json.parseToJsonElement(RemoteCommands.resolveApproval("req-1", "allow_once")).jsonObject
        assertEquals("resolve_approval", approval["type"]?.jsonPrimitive?.content)
        assertEquals("req-1", approval["request_id"]?.jsonPrimitive?.content)
        assertEquals("allow_once", approval["decision"]?.jsonPrimitive?.content)

        val prompt = json.parseToJsonElement(
            RemoteCommands.answerPrompt("p-1", mapOf("q1" to listOf("A", "B"))),
        ).jsonObject
        assertEquals("answer_prompt", prompt["type"]?.jsonPrimitive?.content)
        assertEquals(
            listOf("A", "B"),
            prompt["answers"]?.jsonObject?.get("q1")?.jsonArray?.map { it.jsonPrimitive.content },
        )
    }

    @Test
    fun commands_encode_scout_plugins_and_memory_actions() {
        val scout = json.parseToJsonElement(
            RemoteCommands.updateScoutConfig(ScoutConfigPatchDto(enabled = false, topicIdeas = true)),
        ).jsonObject
        assertEquals("update_scout_config", scout["type"]?.jsonPrimitive?.content)
        assertFalse(scout["patch"]?.jsonObject?.get("enabled")?.jsonPrimitive?.boolean ?: true)
        assertTrue(scout["patch"]?.jsonObject?.get("topic_ideas")?.jsonPrimitive?.boolean ?: false)

        val followUp = json.parseToJsonElement(RemoteCommands.actOnFollowUp("fu-1", "done")).jsonObject
        assertEquals("act_on_follow_up", followUp["type"]?.jsonPrimitive?.content)
        assertEquals("fu-1", followUp["item_id"]?.jsonPrimitive?.content)

        val routine = json.parseToJsonElement(RemoteCommands.runRoutineNow("rt-1", "now")).jsonObject
        assertEquals("run_routine_now", routine["type"]?.jsonPrimitive?.content)
        assertEquals("now", routine["payload"]?.jsonPrimitive?.content)

        val skill = json.parseToJsonElement(RemoteCommands.toggleSkill("concise-brief", true, "atlas")).jsonObject
        assertEquals("toggle_skill", skill["type"]?.jsonPrimitive?.content)
        assertEquals("atlas", skill["agent_id"]?.jsonPrimitive?.content)
        assertTrue(skill["enabled"]?.jsonPrimitive?.boolean ?: false)

        val revoke = json.parseToJsonElement(RemoteCommands.revokeMcpServerGrant("g-1")).jsonObject
        assertEquals("revoke_mcp_server_grant", revoke["type"]?.jsonPrimitive?.content)
        assertEquals("g-1", revoke["grant_id"]?.jsonPrimitive?.content)

        val delMem = json.parseToJsonElement(RemoteCommands.deleteMemory("m-1")).jsonObject
        assertEquals("delete_memory", delMem["type"]?.jsonPrimitive?.content)
        assertEquals("m-1", delMem["memory_id"]?.jsonPrimitive?.content)

        val accept = json.parseToJsonElement(
            RemoteCommands.acceptSkillSuggestion("msg-1", "my-skill", "---\nname: My Skill\n---"),
        ).jsonObject
        assertEquals("accept_skill_suggestion", accept["type"]?.jsonPrimitive?.content)
        assertEquals("my-skill", accept["slug"]?.jsonPrimitive?.content)
    }
}
