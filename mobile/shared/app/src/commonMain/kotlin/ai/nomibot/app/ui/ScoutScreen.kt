package ai.nomibot.app.ui

import ai.nomibot.remote.FollowUpItemDto
import ai.nomibot.remote.RoutineDto
import ai.nomibot.remote.ScoutConfigPatchDto
import ai.nomibot.remote.ScoutDashboardDto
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
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

private enum class FollowUpFilter(val label: String) {
    Today("Today"),
    AllOpen("All Open"),
    History("History"),
}

@Composable
fun ScoutScreen(
    scout: ScoutDashboardDto?,
    isLoading: Boolean,
    errorMessage: String?,
    onRefresh: () -> Unit,
    onUpdateConfig: (ScoutConfigPatchDto) -> Unit,
    onActOnFollowUp: (itemId: String, action: String) -> Unit,
    onRunRoutineNow: (routineId: String) -> Unit,
) {
    var filter by rememberSaveable { mutableStateOf(FollowUpFilter.Today) }

    when {
        isLoading && scout == null -> CenteredLoading("Loading Scout…")
        errorMessage != null && scout == null -> CenteredMessage(
            title = "Couldn't load Scout",
            body = errorMessage,
            actionLabel = "Retry",
            onAction = onRefresh,
        )
        scout == null -> CenteredMessage(
            title = "Scout unavailable",
            body = "Connect to your host to review follow-ups and routines.",
            actionLabel = "Retry",
            onAction = onRefresh,
        )
        else -> {
            val followUps = when (filter) {
                FollowUpFilter.Today -> scout.today
                FollowUpFilter.AllOpen -> scout.allOpen
                FollowUpFilter.History -> scout.history
            }
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = PaddingValues(16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                item {
                    Card(
                        shape = RoundedCornerShape(16.dp),
                        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
                    ) {
                        Column(
                            modifier = Modifier.padding(16.dp),
                            verticalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            ToggleRow(
                                label = "Proactivity",
                                checked = scout.config.enabled,
                                onCheckedChange = { onUpdateConfig(ScoutConfigPatchDto(enabled = it)) },
                            )
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                FilterChip(
                                    selected = scout.config.topicDeadlines,
                                    onClick = { onUpdateConfig(ScoutConfigPatchDto(topicDeadlines = !scout.config.topicDeadlines)) },
                                    label = { Text("Deadlines") },
                                )
                                FilterChip(
                                    selected = scout.config.topicReplies,
                                    onClick = { onUpdateConfig(ScoutConfigPatchDto(topicReplies = !scout.config.topicReplies)) },
                                    label = { Text("Replies") },
                                )
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                FilterChip(
                                    selected = scout.config.topicNextSteps,
                                    onClick = { onUpdateConfig(ScoutConfigPatchDto(topicNextSteps = !scout.config.topicNextSteps)) },
                                    label = { Text("Next steps") },
                                )
                                FilterChip(
                                    selected = scout.config.topicIdeas,
                                    onClick = { onUpdateConfig(ScoutConfigPatchDto(topicIdeas = !scout.config.topicIdeas)) },
                                    label = { Text("Ideas") },
                                )
                            }
                        }
                    }
                }

                item {
                    SectionHeader("Follow-ups")
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        FollowUpFilter.entries.forEach { entry ->
                            FilterChip(
                                selected = filter == entry,
                                onClick = { filter = entry },
                                label = { Text(entry.label) },
                            )
                        }
                    }
                }

                if (followUps.isEmpty()) {
                    item {
                        Card(
                            shape = RoundedCornerShape(14.dp),
                            colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceVariant),
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text(
                                text = "Nothing in ${filter.label} right now.",
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                modifier = Modifier.padding(16.dp),
                            )
                        }
                    }
                } else {
                    items(followUps, key = { it.id }) { item ->
                        FollowUpCard(
                            item = item,
                            onAction = { action -> onActOnFollowUp(item.id, action) },
                        )
                    }
                }

                item {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        SectionHeader("Routines", modifier = Modifier.weight(1f))
                        TextButton(onClick = onRefresh) { Text("Refresh") }
                    }
                }

                if (scout.routines.isEmpty()) {
                    item {
                        Text(
                            text = "No routines configured on this host.",
                            style = MaterialTheme.typography.bodySmall,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                } else {
                    items(scout.routines, key = { it.id }) { routine ->
                        RoutineCard(routine = routine, onRunNow = { onRunRoutineNow(routine.id) })
                    }
                }
            }
        }
    }
}

@Composable
private fun ToggleRow(label: String, checked: Boolean, onCheckedChange: (Boolean) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(text = label, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
        Switch(checked = checked, onCheckedChange = onCheckedChange)
    }
}

@Composable
private fun FollowUpCard(item: FollowUpItemDto, onAction: (String) -> Unit) {
    Card(
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = item.title,
                    style = MaterialTheme.typography.titleSmall,
                    fontWeight = FontWeight.SemiBold,
                    modifier = Modifier.weight(1f),
                )
                Text(
                    text = item.topic.replace('_', ' '),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.primary,
                )
            }
            if (item.detail.isNotBlank()) {
                Text(
                    text = item.detail,
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
            if (item.status == "open" || item.status == "snoozed") {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    Button(
                        onClick = { onAction("complete") },
                        modifier = Modifier.weight(1f),
                    ) { Text("Complete") }
                    OutlinedButton(
                        onClick = { onAction(if (item.pinned) "unpin" else "pin") },
                        modifier = Modifier.weight(1f),
                    ) { Text(if (item.pinned) "Unpin" else "Pin") }
                    TextButton(onClick = { onAction("dismiss") }) { Text("Dismiss") }
                }
            } else {
                Text(
                    text = item.status.replaceFirstChar(Char::uppercase),
                    style = MaterialTheme.typography.labelSmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

@Composable
private fun RoutineCard(routine: RoutineDto, onRunNow: () -> Unit) {
    Card(
        shape = RoundedCornerShape(16.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth().padding(14.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Column(modifier = Modifier.weight(1f).padding(end = 10.dp)) {
                Text(routine.name, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
                Text(
                    text = "${routine.triggerKind} · ${routine.schedule.ifBlank { "manual" }}",
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                routine.lastStatus?.let {
                    Text(
                        text = "Last: $it",
                        style = MaterialTheme.typography.labelSmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            OutlinedButton(onClick = onRunNow) {
                Text("Run now")
            }
        }
    }
}
