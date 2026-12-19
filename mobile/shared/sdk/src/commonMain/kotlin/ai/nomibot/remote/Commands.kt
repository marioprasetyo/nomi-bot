package ai.nomibot.remote

import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.encodeToJsonElement
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.putJsonObject

object RemoteQueries {
    fun workspaceOverview(): String = buildJsonObject {
        put("kind", "workspace_overview")
    }.toString()

    fun agentList(): String = buildJsonObject {
        put("kind", "agent_list")
    }.toString()

    fun conversation(conversationId: String, threadId: String? = null, limit: Int? = 100): String =
        buildJsonObject {
            put("kind", "conversation")
            put("conversation_id", conversationId)
            threadId?.let { put("thread_id", it) }
            limit?.let { put("limit", it) }
        }.toString()

    fun channelList(): String = buildJsonObject {
        put("kind", "channel_list")
    }.toString()

    fun scoutDashboard(): String = buildJsonObject {
        put("kind", "scout_dashboard")
    }.toString()

    fun pluginsStudio(): String = buildJsonObject {
        put("kind", "plugins_studio")
    }.toString()

    fun memoryExplorer(query: String? = null, scopeId: String? = null): String = buildJsonObject {
        put("kind", "memory_explorer")
        query?.takeIf { it.isNotBlank() }?.let { put("query", it) }
        scopeId?.takeIf { it.isNotBlank() }?.let { put("scope_id", it) }
    }.toString()

    fun hostStatus(): String = buildJsonObject {
        put("kind", "host_status")
    }.toString()
}

object RemoteCommands {
    fun sendAgentMessage(agentId: String, text: String, threadId: String? = null): String =
        buildJsonObject {
            put("type", "send_message")
            putJsonObject("target") {
                put("kind", "agent")
                put("agent_id", agentId)
                threadId?.let { put("thread_id", it) }
            }
            put("text", text)
            putJsonArray("attachments") {}
            putJsonArray("skill_tags") {}
            putJsonArray("context_refs") {}
        }.toString()

    fun sendChannelMessage(channelId: String, text: String): String =
        buildJsonObject {
            put("type", "send_message")
            putJsonObject("target") {
                put("kind", "channel")
                put("channel_id", channelId)
            }
            put("text", text)
            putJsonArray("attachments") {}
            putJsonArray("skill_tags") {}
            putJsonArray("context_refs") {}
        }.toString()

    fun stopConversation(conversationId: String): String = buildJsonObject {
        put("type", "stop_agent")
        putJsonObject("scope") {
            put("scope", "this_chat")
            put("conversation_id", conversationId)
        }
    }.toString()

    fun stopAgent(agentId: String): String = buildJsonObject {
        put("type", "stop_agent")
        putJsonObject("scope") {
            put("scope", "agent")
            put("agent_id", agentId)
        }
    }.toString()

    fun queueControl(agentId: String, action: String, itemId: String? = null): String =
        buildJsonObject {
            put("type", "queue_control")
            put("agent_id", agentId)
            itemId?.let { put("item_id", it) }
            put("action", action)
        }.toString()

    fun resolveApproval(requestId: String, decision: String): String = buildJsonObject {
        put("type", "resolve_approval")
        put("request_id", requestId)
        put("decision", decision)
    }.toString()

    fun answerPrompt(requestId: String, answers: Map<String, List<String>>): String =
        buildJsonObject {
            put("type", "answer_prompt")
            put("request_id", requestId)
            put("answers", JsonObject(answers.mapValues { (_, vals) -> JsonArray(vals.map(::JsonPrimitive)) }))
        }.toString()

    fun updateScoutConfig(patch: ScoutConfigPatchDto): String = buildJsonObject {
        put("type", "update_scout_config")
        put("patch", NomiBotJson.encodeToJsonElement(patch))
    }.toString()

    fun actOnFollowUp(itemId: String, action: String): String = buildJsonObject {
        put("type", "act_on_follow_up")
        put("item_id", itemId)
        put("action", action)
    }.toString()

    fun runRoutineNow(routineId: String, payload: String? = null): String = buildJsonObject {
        put("type", "run_routine_now")
        put("routine_id", routineId)
        payload?.let { put("payload", it) }
    }.toString()

    fun toggleSkill(slug: String, enabled: Boolean, agentId: String? = null): String =
        buildJsonObject {
            put("type", "toggle_skill")
            put("slug", slug)
            agentId?.let { put("agent_id", it) }
            put("enabled", enabled)
        }.toString()

    fun revokeMcpServerGrant(grantId: String): String = buildJsonObject {
        put("type", "revoke_mcp_server_grant")
        put("grant_id", grantId)
    }.toString()

    fun deleteMemory(memoryId: String): String = buildJsonObject {
        put("type", "delete_memory")
        put("memory_id", memoryId)
    }.toString()

    fun acceptSkillSuggestion(messageId: String, slug: String, skillMd: String): String =
        buildJsonObject {
            put("type", "accept_skill_suggestion")
            put("message_id", messageId)
            put("slug", slug)
            put("skill_md", skillMd)
        }.toString()
}
