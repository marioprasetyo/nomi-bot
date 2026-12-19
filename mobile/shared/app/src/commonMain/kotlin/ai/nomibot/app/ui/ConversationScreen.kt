package ai.nomibot.app.ui

import ai.nomibot.app.state.ActiveConversationTarget
import ai.nomibot.remote.ContentBlockDto
import ai.nomibot.remote.ConversationDto
import ai.nomibot.remote.MessageDto
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

@Composable
fun ConversationScreen(
    target: ActiveConversationTarget,
    snapshot: ConversationDto?,
    isLoading: Boolean,
    errorMessage: String?,
    streamingDraft: String?,
    streamingThinking: String?,
    onBack: () -> Unit,
    onRetry: () -> Unit,
    onSend: (String) -> Unit,
    onStop: () -> Unit,
    onQueueControl: (action: String, itemId: String?) -> Unit,
    onResolveApproval: (requestId: String, decision: String) -> Unit,
    onAnswerPrompt: (requestId: String, answers: Map<String, List<String>>) -> Unit,
    onAcceptSkill: (messageId: String, slug: String, skillMd: String) -> Unit,
) {
    var draftText by rememberSaveable { mutableStateOf("") }
    val listState = rememberLazyListState()
    val phase = snapshot?.phase ?: "idle"
    val isActive = phase in setOf("thinking", "calling_tool", "writing_reply", "retrying", "compacting")

    LaunchedEffect(snapshot?.messages?.size, streamingDraft?.length) {
        val count = (snapshot?.messages?.size ?: 0) + if (!streamingDraft.isNullOrBlank() || !streamingThinking.isNullOrBlank()) 1 else 0
        if (count > 0) listState.animateScrollToItem(count - 1)
    }

    Column(modifier = Modifier.fillMaxSize()) {
        Surface(color = MaterialTheme.colorScheme.surface) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 8.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                TextButton(onClick = onBack) {
                    Text("Back")
                }
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = target.title,
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.SemiBold,
                    )
                    if (!target.isChannel) {
                        PhaseBadge(phase)
                    }
                }
                if (isActive) {
                    Button(
                        onClick = onStop,
                        colors = ButtonDefaults.buttonColors(
                            containerColor = MaterialTheme.colorScheme.error,
                            contentColor = MaterialTheme.colorScheme.onError,
                        ),
                        shape = RoundedCornerShape(10.dp),
                    ) {
                        Text("Stop")
                    }
                }
            }
        }
        HorizontalDivider()

        val activeQueue = snapshot?.queue?.filter { it.status == "queued" || it.status == "paused" }.orEmpty()
        if (activeQueue.isNotEmpty() && !target.isChannel) {
            val isPaused = activeQueue.any { it.status == "paused" }
            Surface(color = MaterialTheme.colorScheme.surfaceVariant, modifier = Modifier.fillMaxWidth()) {
                Row(
                    modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "${activeQueue.size} queued" + if (isPaused) " (paused)" else "",
                        style = MaterialTheme.typography.labelMedium,
                    )
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        TextButton(onClick = { onQueueControl(if (isPaused) "resume" else "pause", null) }) {
                            Text(if (isPaused) "Resume" else "Pause")
                        }
                        TextButton(onClick = { onQueueControl("clear_all", null) }) {
                            Text("Clear")
                        }
                    }
                }
            }
        }

        when {
            isLoading && snapshot == null -> Column(modifier = Modifier.weight(1f)) {
                CenteredLoading("Loading conversation…")
            }
            errorMessage != null && snapshot == null -> Column(modifier = Modifier.weight(1f)) {
                CenteredMessage(
                    title = "Couldn't open chat",
                    body = errorMessage,
                    actionLabel = "Retry",
                    onAction = onRetry,
                )
            }
            else -> LazyColumn(
                state = listState,
                modifier = Modifier.weight(1f).fillMaxWidth(),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                items(snapshot?.messages.orEmpty(), key = { it.id }) { msg ->
                    MessageBubble(
                        message = msg,
                        onResolveApproval = onResolveApproval,
                        onAnswerPrompt = onAnswerPrompt,
                        onAcceptSkill = { slug, skillMd -> onAcceptSkill(msg.id, slug, skillMd) },
                    )
                }
                if (!streamingThinking.isNullOrBlank() || !streamingDraft.isNullOrBlank()) {
                    item(key = "streaming_draft") {
                        StreamingDraftCard(
                            thinking = streamingThinking,
                            draft = streamingDraft,
                        )
                    }
                }
            }
        }

        HorizontalDivider()
        Surface(color = MaterialTheme.colorScheme.surface) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 12.dp, vertical = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                OutlinedTextField(
                    value = draftText,
                    onValueChange = { draftText = it },
                    placeholder = { Text("Message ${target.title}…") },
                    maxLines = 4,
                    modifier = Modifier.weight(1f),
                    shape = RoundedCornerShape(14.dp),
                )
                Button(
                    onClick = {
                        val toSend = draftText
                        draftText = ""
                        onSend(toSend)
                    },
                    enabled = draftText.isNotBlank(),
                    shape = RoundedCornerShape(12.dp),
                ) {
                    Text("Send")
                }
            }
        }
    }
}

@Composable
private fun StreamingDraftCard(thinking: String?, draft: String?) {
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        if (!thinking.isNullOrBlank()) {
            CollapsibleCard(title = "Thinking…", body = thinking)
        }
        if (!draft.isNullOrBlank()) {
            Card(
                shape = RoundedCornerShape(16.dp),
                colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                modifier = Modifier.fillMaxWidth(),
            ) {
                Text(
                    text = draft,
                    style = MaterialTheme.typography.bodyMedium,
                    modifier = Modifier.padding(14.dp),
                )
            }
        }
    }
}

@Composable
private fun MessageBubble(
    message: MessageDto,
    onResolveApproval: (String, String) -> Unit,
    onAnswerPrompt: (String, Map<String, List<String>>) -> Unit,
    onAcceptSkill: (slug: String, skillMd: String) -> Unit,
) {
    val isUser = message.role == "user"
    val colors = MaterialTheme.colorScheme
    Column(
        modifier = Modifier.fillMaxWidth(),
        horizontalAlignment = if (isUser) Alignment.End else Alignment.Start,
        verticalArrangement = Arrangement.spacedBy(6.dp),
    ) {
        Text(
            text = if (isUser) "You" else message.senderName.ifBlank { "Agent" },
            style = MaterialTheme.typography.labelSmall,
            color = colors.onSurfaceVariant,
        )
        if (message.text.isNotBlank() && message.blocks.none { it is ContentBlockDto.Text }) {
            Card(
                shape = RoundedCornerShape(16.dp),
                colors = CardDefaults.cardColors(
                    containerColor = if (isUser) colors.primaryContainer else colors.surface,
                ),
            ) {
                Text(
                    text = message.text,
                    style = MaterialTheme.typography.bodyMedium,
                    color = if (isUser) colors.onPrimaryContainer else colors.onSurface,
                    modifier = Modifier.padding(14.dp),
                )
            }
        }
        message.blocks.forEach { block ->
            when (block) {
                is ContentBlockDto.Text -> Card(
                    shape = RoundedCornerShape(16.dp),
                    colors = CardDefaults.cardColors(
                        containerColor = if (isUser) colors.primaryContainer else colors.surface,
                    ),
                ) {
                    Text(
                        text = block.text,
                        style = MaterialTheme.typography.bodyMedium,
                        color = if (isUser) colors.onPrimaryContainer else colors.onSurface,
                        modifier = Modifier.padding(14.dp),
                    )
                }
                is ContentBlockDto.Reasoning -> CollapsibleCard(
                    title = "Reasoning",
                    body = block.text,
                )
                is ContentBlockDto.ToolCall -> CollapsibleCard(
                    title = "Tool: ${block.name}" + if (block.isError) " (failed)" else "",
                    body = buildString {
                        block.input?.let { append("Input: $it\n") }
                        block.output?.let { append("Output: $it") }
                    }.ifBlank { "No details recorded." },
                )
                is ContentBlockDto.SubagentCard -> SubagentBlockCard(block)
                is ContentBlockDto.Approval -> ApprovalBlockCard(block, onResolveApproval)
                is ContentBlockDto.AskUser -> AskUserBlockCard(block, onAnswerPrompt)
                is ContentBlockDto.Plan -> CollapsibleCard(
                    title = "Plan v${block.version}: ${block.title}",
                    body = block.markdown,
                )
                is ContentBlockDto.Todos -> Card(
                    shape = RoundedCornerShape(14.dp),
                    colors = CardDefaults.cardColors(containerColor = colors.surfaceVariant),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        Text("Tasks", style = MaterialTheme.typography.labelLarge, fontWeight = FontWeight.SemiBold)
                        block.items.forEach { item ->
                            val marker = when (item.status) {
                                "done" -> "✓"
                                "in_progress" -> "→"
                                "skipped" -> "–"
                                else -> "○"
                            }
                            Text("$marker ${item.title}", style = MaterialTheme.typography.bodySmall)
                        }
                    }
                }
                is ContentBlockDto.Stopped -> Surface(
                    color = colors.errorContainer,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        text = "Stopped: ${block.reason}",
                        style = MaterialTheme.typography.bodySmall,
                        color = colors.onErrorContainer,
                        modifier = Modifier.padding(12.dp),
                    )
                }
                is ContentBlockDto.FileArtifact -> Surface(
                    color = colors.surfaceVariant,
                    shape = RoundedCornerShape(12.dp),
                ) {
                    Text(
                        text = "File: ${block.label}",
                        style = MaterialTheme.typography.bodySmall,
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp),
                    )
                }
                is ContentBlockDto.SkillSuggestion -> Card(
                    shape = RoundedCornerShape(14.dp),
                    colors = CardDefaults.cardColors(containerColor = colors.secondaryContainer),
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(
                            text = "Suggested skill: ${block.name}",
                            style = MaterialTheme.typography.titleSmall,
                            fontWeight = FontWeight.SemiBold,
                            color = colors.onSecondaryContainer,
                        )
                        Text(
                            text = block.description,
                            style = MaterialTheme.typography.bodySmall,
                            color = colors.onSecondaryContainer,
                        )
                        if (block.accepted != true) {
                            Button(onClick = { onAcceptSkill(block.slug, block.skillMd) }) {
                                Text("Install skill")
                            }
                        } else {
                            Text(
                                text = "Installed",
                                style = MaterialTheme.typography.labelSmall,
                                color = colors.onSecondaryContainer,
                            )
                        }
                    }
                }
                is ContentBlockDto.Table -> CollapsibleCard(
                    title = block.title ?: "Table (${block.rows.size} rows)",
                    body = block.columns.joinToString(" | ") + "\n" + block.rows.take(10).joinToString("\n"),
                )
            }
        }
    }
}

@Composable
private fun CollapsibleCard(title: String, body: String) {
    var expanded by rememberSaveable { mutableStateOf(false) }
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { expanded = !expanded },
        shape = RoundedCornerShape(12.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
    ) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = title,
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.Medium,
                )
                Text(
                    text = if (expanded) "Hide" else "Show",
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
            if (expanded) {
                Text(
                    text = body,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
private fun SubagentBlockCard(block: ContentBlockDto.SubagentCard) {
    var expanded by rememberSaveable { mutableStateOf(false) }
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { expanded = !expanded },
        shape = RoundedCornerShape(12.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
    ) {
        Column(modifier = Modifier.padding(12.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = block.title,
                    style = MaterialTheme.typography.labelLarge,
                    fontWeight = FontWeight.SemiBold,
                )
                Text(
                    text = block.status.replaceFirstChar(Char::uppercase),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
            block.role?.let {
                Text(it, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (expanded) {
                block.steps.forEach { step ->
                    Text("• ${step.text}", style = MaterialTheme.typography.bodySmall)
                }
                block.summary?.let {
                    Text(it, style = MaterialTheme.typography.bodySmall, fontWeight = FontWeight.Medium)
                }
            }
        }
    }
}

@Composable
private fun ApprovalBlockCard(
    block: ContentBlockDto.Approval,
    onResolve: (requestId: String, decision: String) -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Card(
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(
            containerColor = if (block.status == "pending") colors.tertiaryContainer else colors.surfaceVariant,
        ),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Text(
                text = "Approval required: ${block.toolName}",
                style = MaterialTheme.typography.titleSmall,
                fontWeight = FontWeight.SemiBold,
            )
            Text(text = block.summary, style = MaterialTheme.typography.bodySmall)
            block.targetPath?.let {
                Text(text = it, style = MaterialTheme.typography.labelSmall, color = colors.onSurfaceVariant)
            }
            if (block.status == "pending") {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Button(
                        onClick = { onResolve(block.requestId, "accept") },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Approve")
                    }
                    OutlinedButton(
                        onClick = { onResolve(block.requestId, "decline") },
                        modifier = Modifier.weight(1f),
                    ) {
                        Text("Decline")
                    }
                }
                TextButton(onClick = { onResolve(block.requestId, "always_allow_for_agent") }) {
                    Text("Always allow for this agent")
                }
            } else {
                Text(
                    text = "Status: ${block.status.replaceFirstChar(Char::uppercase)}",
                    style = MaterialTheme.typography.labelMedium,
                    fontWeight = FontWeight.Medium,
                )
            }
        }
    }
}

@Composable
private fun AskUserBlockCard(
    block: ContentBlockDto.AskUser,
    onAnswer: (requestId: String, answers: Map<String, List<String>>) -> Unit,
) {
    val selections = remember(block.requestId) { mutableStateMapOf<String, Set<String>>() }
    Card(
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
            block.questions.forEach { q ->
                Text(
                    text = q.question,
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.SemiBold,
                    color = MaterialTheme.colorScheme.onPrimaryContainer,
                )
                q.detail?.let {
                    Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onPrimaryContainer)
                }
                if (!block.answered) {
                    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                        q.options.forEach { option ->
                            val current = selections[q.id].orEmpty()
                            val selected = option in current
                            FilterChip(
                                selected = selected,
                                onClick = {
                                    selections[q.id] = if (q.multiSelect) {
                                        if (selected) current - option else current + option
                                    } else {
                                        setOf(option)
                                    }
                                },
                                label = { Text(option) },
                            )
                        }
                    }
                }
            }
            if (!block.answered) {
                Button(
                    onClick = {
                        val payload = selections.mapValues { (_, set) -> set.toList() }.filterValues { it.isNotEmpty() }
                        onAnswer(block.requestId, payload)
                    },
                    enabled = selections.values.any { it.isNotEmpty() },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("Submit answer")
                }
            } else {
                Text(
                    text = "Answered",
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onPrimaryContainer,
                )
            }
        }
    }
}
