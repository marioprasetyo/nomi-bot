package ai.nomibot.app.ui

import ai.nomibot.remote.AgentStatusDto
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp

@Composable
fun ChatsScreen(
    agents: List<AgentStatusDto>,
    isLoading: Boolean,
    errorMessage: String?,
    onRefresh: () -> Unit,
    onSelectAgent: (AgentStatusDto) -> Unit,
) {
    when {
        isLoading && agents.isEmpty() -> CenteredLoading("Loading agents…")
        errorMessage != null && agents.isEmpty() -> CenteredMessage(
            title = "Couldn't load agents",
            body = errorMessage,
            actionLabel = "Retry",
            onAction = onRefresh,
        )
        agents.isEmpty() -> CenteredMessage(
            title = "No agents yet",
            body = "Create an agent on your desktop host and it will appear here automatically.",
            actionLabel = "Refresh",
            onAction = onRefresh,
        )
        else -> LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(16.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            item {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = "${agents.size} agents",
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    TextButton(onClick = onRefresh) {
                        Text("Refresh")
                    }
                }
            }
            items(agents.filterNot { it.agent.hidden }, key = { it.agent.id }) { status ->
                AgentStatusCard(
                    status = status,
                    onClick = { onSelectAgent(status) },
                )
            }
        }
    }
}

@Composable
private fun AgentStatusCard(
    status: AgentStatusDto,
    onClick: () -> Unit,
) {
    val colors = MaterialTheme.colorScheme
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick),
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = colors.surface),
    ) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = status.agent.name,
                    style = MaterialTheme.typography.titleMedium,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                    modifier = Modifier.weight(1f).padding(end = 8.dp),
                )
                PhaseBadge(status.phase)
            }
            if (status.agent.title.isNotBlank()) {
                Text(
                    text = status.agent.title,
                    style = MaterialTheme.typography.bodySmall,
                    color = colors.onSurfaceVariant,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            Row(
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                if (status.pendingApprovals > 0) {
                    CountBadge(
                        count = status.pendingApprovals,
                        containerColor = colors.tertiaryContainer,
                        contentColor = colors.onTertiaryContainer,
                    )
                    Text(
                        text = if (status.pendingApprovals == 1) "approval pending" else "approvals pending",
                        style = MaterialTheme.typography.labelSmall,
                        color = colors.tertiary,
                    )
                }
                if (status.queuedCount > 0) {
                    CountBadge(
                        count = status.queuedCount,
                        containerColor = colors.primaryContainer,
                        contentColor = colors.onPrimaryContainer,
                    )
                    Text(
                        text = "queued",
                        style = MaterialTheme.typography.labelSmall,
                        color = colors.onSurfaceVariant,
                    )
                }
            }
        }
    }
}
