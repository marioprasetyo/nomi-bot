package ai.nomibot.remote

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonElement

val NomiBotJson: Json = Json {
    ignoreUnknownKeys = true
    encodeDefaults = true
    explicitNulls = false
    classDiscriminator = "type"
}

@Serializable
data class AgentProfileDto(
    val id: String,
    val name: String,
    val title: String = "",
    @SerialName("avatar_seed") val avatarSeed: String = "",
    @SerialName("accent_color") val accentColor: String = "#4F46E5",
    @SerialName("system_soul") val systemSoul: String = "",
    @SerialName("provider_id") val providerId: String = "",
    @SerialName("model_id") val modelId: String = "",
    @SerialName("permission_level") val permissionLevel: String = "confined",
    val pinned: Boolean = false,
    val hidden: Boolean = false,
    @SerialName("uses_memory") val usesMemory: Boolean = true,
)

@Serializable
data class AgentStatusDto(
    val agent: AgentProfileDto,
    val phase: String = "idle",
    @SerialName("queued_count") val queuedCount: Int = 0,
    @SerialName("pending_approvals") val pendingApprovals: Int = 0,
)

@Serializable
data class ChannelDto(
    val id: String,
    val name: String,
    val topic: String = "",
    @SerialName("owner_agent_id") val ownerAgentId: String? = null,
    @SerialName("member_agent_ids") val memberAgentIds: List<String> = emptyList(),
    val archived: Boolean = false,
    @SerialName("created_at_ms") val createdAtMs: Long = 0L,
    @SerialName("updated_at_ms") val updatedAtMs: Long = 0L,
)

@Serializable
data class WorkspaceOverviewDto(
    @SerialName("host_name") val hostName: String = "",
    val agents: List<AgentStatusDto> = emptyList(),
    val channels: List<ChannelDto> = emptyList(),
    @SerialName("scout_today_count") val scoutTodayCount: Int = 0,
    @SerialName("pending_approvals_total") val pendingApprovalsTotal: Int = 0,
    @SerialName("paired_devices_count") val pairedDevicesCount: Int = 0,
    @SerialName("providers_configured") val providersConfigured: Int = 0,
    @SerialName("mcp_servers_count") val mcpServersCount: Int = 0,
    @SerialName("skills_count") val skillsCount: Int = 0,
    @SerialName("custom_tools_count") val customToolsCount: Int = 0,
)

@Serializable
data class AgentListDto(
    val agents: List<AgentStatusDto> = emptyList(),
)

@Serializable
data class ChannelListDto(
    val channels: List<ChannelDto> = emptyList(),
)

@Serializable
data class ThreadSummaryDto(
    val id: String,
    @SerialName("agent_id") val agentId: String,
    val title: String,
    @SerialName("is_main") val isMain: Boolean = false,
    @SerialName("parent_thread_id") val parentThreadId: String? = null,
    @SerialName("branched_from_message_id") val branchedFromMessageId: String? = null,
    @SerialName("message_count") val messageCount: Int = 0,
    @SerialName("updated_at_ms") val updatedAtMs: Long = 0L,
)

@Serializable
data class QueueItemDto(
    val id: String,
    @SerialName("agent_id") val agentId: String,
    @SerialName("thread_id") val threadId: String,
    val preview: String,
    val sender: String = "user",
    val status: String = "queued",
    @SerialName("created_at_ms") val createdAtMs: Long = 0L,
)

@Serializable
data class ContextCategoryBreakdownDto(
    @SerialName("system_tokens") val systemTokens: Int = 0,
    @SerialName("skills_tokens") val skillsTokens: Int = 0,
    @SerialName("memory_tokens") val memoryTokens: Int = 0,
    @SerialName("tools_tokens") val toolsTokens: Int = 0,
    @SerialName("history_tokens") val historyTokens: Int = 0,
)

@Serializable
data class ContextBudgetDto(
    @SerialName("used_tokens") val usedTokens: Int = 0,
    @SerialName("context_window") val contextWindow: Int = 1,
    val breakdown: ContextCategoryBreakdownDto = ContextCategoryBreakdownDto(),
)

@Serializable
data class TodoItemDto(
    val id: String,
    val title: String,
    val status: String = "pending",
)

@Serializable
data class SubagentStepDto(
    val id: String,
    val kind: String = "tool",
    val text: String,
)

@Serializable
data class AskQuestionItemDto(
    val id: String,
    val question: String,
    val detail: String? = null,
    val options: List<String> = emptyList(),
    @SerialName("multi_select") val multiSelect: Boolean = false,
)

@Serializable
sealed interface ContentBlockDto {
    @Serializable
    @SerialName("text")
    data class Text(val text: String) : ContentBlockDto

    @Serializable
    @SerialName("reasoning")
    data class Reasoning(val text: String) : ContentBlockDto

    @Serializable
    @SerialName("tool_call")
    data class ToolCall(
        @SerialName("call_id") val callId: String,
        val name: String,
        val input: JsonElement? = null,
        val output: String? = null,
        @SerialName("is_error") val isError: Boolean = false,
    ) : ContentBlockDto

    @Serializable
    @SerialName("subagent_card")
    data class SubagentCard(
        @SerialName("subagent_id") val subagentId: String,
        val title: String,
        val role: String? = null,
        val status: String = "running",
        val steps: List<SubagentStepDto> = emptyList(),
        val summary: String? = null,
    ) : ContentBlockDto

    @Serializable
    @SerialName("ask_user")
    data class AskUser(
        @SerialName("request_id") val requestId: String,
        val questions: List<AskQuestionItemDto> = emptyList(),
        val answered: Boolean = false,
    ) : ContentBlockDto

    @Serializable
    @SerialName("approval")
    data class Approval(
        @SerialName("request_id") val requestId: String,
        @SerialName("tool_name") val toolName: String,
        val summary: String,
        @SerialName("target_path") val targetPath: String? = null,
        val status: String = "pending",
    ) : ContentBlockDto

    @Serializable
    @SerialName("plan")
    data class Plan(
        val version: Int = 1,
        val title: String,
        val markdown: String,
    ) : ContentBlockDto

    @Serializable
    @SerialName("todos")
    data class Todos(val items: List<TodoItemDto> = emptyList()) : ContentBlockDto

    @Serializable
    @SerialName("table")
    data class Table(
        val title: String? = null,
        val columns: List<String> = emptyList(),
        val rows: List<JsonElement> = emptyList(),
        val truncated: Boolean = false,
    ) : ContentBlockDto

    @Serializable
    @SerialName("stopped")
    data class Stopped(
        val reason: String,
        val tasks: List<String> = emptyList(),
    ) : ContentBlockDto

    @Serializable
    @SerialName("file_artifact")
    data class FileArtifact(
        val path: String,
        val label: String,
        @SerialName("mime_type") val mimeType: String? = null,
    ) : ContentBlockDto

    @Serializable
    @SerialName("skill_suggestion")
    data class SkillSuggestion(
        val slug: String,
        val name: String,
        val description: String,
        @SerialName("skill_md") val skillMd: String,
        val accepted: Boolean? = null,
    ) : ContentBlockDto
}

@Serializable
data class MessageDto(
    val id: String,
    @SerialName("conversation_id") val conversationId: String,
    @SerialName("thread_id") val threadId: String,
    val role: String = "assistant",
    @SerialName("sender_name") val senderName: String = "",
    @SerialName("sender_agent_id") val senderAgentId: String? = null,
    val text: String = "",
    val blocks: List<ContentBlockDto> = emptyList(),
    @SerialName("created_at_ms") val createdAtMs: Long = 0L,
)

@Serializable
data class ConversationDto(
    @SerialName("conversation_id") val conversationId: String,
    @SerialName("thread_id") val threadId: String,
    val threads: List<ThreadSummaryDto> = emptyList(),
    val messages: List<MessageDto> = emptyList(),
    val queue: List<QueueItemDto> = emptyList(),
    @SerialName("streaming_draft") val streamingDraft: String? = null,
    @SerialName("streaming_thinking") val streamingThinking: String? = null,
    @SerialName("context_budget") val contextBudget: ContextBudgetDto? = null,
    val phase: String = "idle",
)

@Serializable
data class ScoutConfigDto(
    val enabled: Boolean = true,
    @SerialName("topic_deadlines") val topicDeadlines: Boolean = true,
    @SerialName("topic_replies") val topicReplies: Boolean = true,
    @SerialName("topic_next_steps") val topicNextSteps: Boolean = true,
    @SerialName("topic_ideas") val topicIdeas: Boolean = false,
    @SerialName("alert_window_start_hour") val alertWindowStartHour: Int = 9,
    @SerialName("alert_window_end_hour") val alertWindowEndHour: Int = 19,
    @SerialName("daily_review_cap") val dailyReviewCap: Int = 12,
    @SerialName("skill_learning_enabled") val skillLearningEnabled: Boolean = true,
    @SerialName("notify_enabled") val notifyEnabled: Boolean = true,
    @SerialName("reviews_today") val reviewsToday: Int = 0,
)

@Serializable
data class ScoutConfigPatchDto(
    val enabled: Boolean? = null,
    @SerialName("topic_deadlines") val topicDeadlines: Boolean? = null,
    @SerialName("topic_replies") val topicReplies: Boolean? = null,
    @SerialName("topic_next_steps") val topicNextSteps: Boolean? = null,
    @SerialName("topic_ideas") val topicIdeas: Boolean? = null,
    @SerialName("skill_learning_enabled") val skillLearningEnabled: Boolean? = null,
    @SerialName("notify_enabled") val notifyEnabled: Boolean? = null,
)

@Serializable
data class FollowUpItemDto(
    val id: String,
    @SerialName("agent_id") val agentId: String,
    @SerialName("thread_id") val threadId: String? = null,
    val topic: String = "deadlines",
    val title: String,
    val detail: String = "",
    @SerialName("draft_reply") val draftReply: String? = null,
    val status: String = "open",
    val pinned: Boolean = false,
    @SerialName("due_at_ms") val dueAtMs: Long? = null,
    @SerialName("created_at_ms") val createdAtMs: Long = 0L,
)

@Serializable
data class RoutineDto(
    val id: String,
    @SerialName("agent_id") val agentId: String,
    val name: String,
    val prompt: String = "",
    @SerialName("trigger_kind") val triggerKind: String = "interval",
    val schedule: String = "",
    val enabled: Boolean = true,
    @SerialName("last_run_at_ms") val lastRunAtMs: Long? = null,
    @SerialName("last_status") val lastStatus: String? = null,
)

@Serializable
data class RoutineRunDto(
    val id: String,
    @SerialName("routine_id") val routineId: String,
    val status: String,
    val summary: String = "",
    @SerialName("started_at_ms") val startedAtMs: Long = 0L,
    @SerialName("finished_at_ms") val finishedAtMs: Long? = null,
)

@Serializable
data class ScoutDashboardDto(
    val config: ScoutConfigDto = ScoutConfigDto(),
    val today: List<FollowUpItemDto> = emptyList(),
    @SerialName("all_open") val allOpen: List<FollowUpItemDto> = emptyList(),
    val history: List<FollowUpItemDto> = emptyList(),
    val routines: List<RoutineDto> = emptyList(),
    @SerialName("recent_runs") val recentRuns: List<RoutineRunDto> = emptyList(),
)

@Serializable
data class ProviderConfigDto(
    val id: String,
    val label: String,
    val kind: String = "open_ai_compatible",
    @SerialName("base_url") val baseUrl: String = "",
    @SerialName("default_model") val defaultModel: String = "",
    val enabled: Boolean = true,
)

@Serializable
data class CustomToolDto(
    val id: String,
    val name: String,
    val description: String = "",
    val kind: String = "http",
    @SerialName("read_only") val readOnly: Boolean = true,
    val destructive: Boolean = false,
    val enabled: Boolean = true,
)

@Serializable
data class McpServerDto(
    val id: String,
    val name: String,
    val transport: String = "http",
    val url: String? = null,
    val command: String? = null,
    val enabled: Boolean = true,
    @SerialName("discovered_tools") val discoveredTools: Int = 0,
)

@Serializable
data class IncomingMcpGrantDto(
    val id: String,
    @SerialName("client_name") val clientName: String,
    val preset: String = "read_only",
    @SerialName("daily_call_limit") val dailyCallLimit: Int = 100,
    @SerialName("calls_used_today") val callsUsedToday: Int = 0,
    val revoked: Boolean = false,
    @SerialName("created_at_ms") val createdAtMs: Long = 0L,
)

@Serializable
data class SkillViewDto(
    val slug: String,
    val name: String,
    val description: String = "",
    @SerialName("source_root") val sourceRoot: String = "",
    val enabled: Boolean = true,
    val version: String? = null,
    @SerialName("agent_id") val agentId: String? = null,
    @SerialName("references_count") val referencesCount: Int = 0,
    val problem: String? = null,
)

@Serializable
data class PluginsStudioDto(
    val providers: List<ProviderConfigDto> = emptyList(),
    @SerialName("custom_tools") val customTools: List<CustomToolDto> = emptyList(),
    @SerialName("mcp_servers") val mcpServers: List<McpServerDto> = emptyList(),
    @SerialName("mcp_grants") val mcpGrants: List<IncomingMcpGrantDto> = emptyList(),
    val skills: List<SkillViewDto> = emptyList(),
)

@Serializable
data class MemoryItemDto(
    val id: String,
    val content: String,
    val kind: String = "fact",
    val scope: String = "global_user",
    @SerialName("scope_id") val scopeId: String? = null,
    val pinned: Boolean = false,
    val archived: Boolean = false,
    @SerialName("created_at_ms") val createdAtMs: Long = 0L,
)

@Serializable
data class MemoryBackendDto(
    val kind: String = "local_sqlite",
    @SerialName("token_budget") val tokenBudget: Int = 800,
    @SerialName("min_similarity") val minSimilarity: Double = 0.2,
)

@Serializable
data class MemoryExplorerDto(
    val backend: MemoryBackendDto = MemoryBackendDto(),
    val items: List<MemoryItemDto> = emptyList(),
    @SerialName("total_count") val totalCount: Int = 0,
)

@Serializable
data class PairedDeviceDto(
    val id: String,
    val name: String,
    val platform: String = "",
    @SerialName("paired_at_ms") val pairedAtMs: Long = 0L,
    @SerialName("last_seen_at_ms") val lastSeenAtMs: Long = 0L,
    val revoked: Boolean = false,
)

@Serializable
data class HostStatusDto(
    @SerialName("host_id") val hostId: String = "",
    @SerialName("host_name") val hostName: String = "",
    @SerialName("listen_addr") val listenAddr: String = "",
    @SerialName("paired_devices") val pairedDevices: List<PairedDeviceDto> = emptyList(),
    @SerialName("uptime_secs") val uptimeSecs: Long = 0L,
    val version: String = "",
)

@Serializable
data class DomainEventDto(
    val type: String,
    @SerialName("agent_id") val agentId: String? = null,
    @SerialName("conversation_id") val conversationId: String? = null,
    @SerialName("thread_id") val threadId: String? = null,
    @SerialName("channel_id") val channelId: String? = null,
    @SerialName("item_id") val itemId: String? = null,
    @SerialName("routine_id") val routineId: String? = null,
    @SerialName("request_id") val requestId: String? = null,
    val area: String? = null,
    val reason: String? = null,
)

@Serializable
data class DomainEventEnvelopeDto(
    val seq: Long,
    @SerialName("timestamp_ms") val timestampMs: Long = 0L,
    val event: DomainEventDto,
)

@Serializable
data class LiveNotificationDto(
    val type: String,
    @SerialName("agent_id") val agentId: String? = null,
    @SerialName("conversation_id") val conversationId: String? = null,
    @SerialName("thread_id") val threadId: String? = null,
    val phase: String? = null,
    val detail: String? = null,
    val delta: String? = null,
    @SerialName("subagent_id") val subagentId: String? = null,
    val title: String? = null,
    val status: String? = null,
    val summary: String? = null,
    @SerialName("used_tokens") val usedTokens: Int? = null,
    @SerialName("context_window") val contextWindow: Int? = null,
    val state: String? = null,
    val error: String? = null,
)

@Serializable
data class PairedHostInfoDto(
    val hostUrl: String,
    val hostId: String,
    val hostName: String,
    val deviceId: String,
)

@Serializable
data class CommandOutcome(
    val commandId: String,
    val committedSeq: ULong,
    val resultJson: String,
)

@Serializable
data class SnapshotResponse(
    val asOfSeq: ULong,
    val capturedAtMs: ULong,
    val dataJson: String,
)
