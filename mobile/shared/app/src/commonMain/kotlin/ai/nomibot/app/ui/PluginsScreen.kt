package ai.nomibot.app.ui

import ai.nomibot.remote.MemoryExplorerDto
import ai.nomibot.remote.PluginsStudioDto
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.FilterChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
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

private enum class PluginSection(val label: String) {
    Providers("Providers"),
    Tools("Tools"),
    Mcp("MCP"),
    Grants("Grants"),
    Skills("Skills"),
    Memory("Memory"),
}

@Composable
fun PluginsScreen(
    plugins: PluginsStudioDto?,
    memory: MemoryExplorerDto?,
    memoryQuery: String,
    isLoading: Boolean,
    errorMessage: String?,
    onRefresh: () -> Unit,
    onToggleSkill: (slug: String, enabled: Boolean, agentId: String?) -> Unit,
    onRevokeGrant: (grantId: String) -> Unit,
    onSearchMemory: (String) -> Unit,
    onDeleteMemory: (memoryId: String) -> Unit,
) {
    var section by rememberSaveable { mutableStateOf(PluginSection.Providers) }
    var searchDraft by rememberSaveable { mutableStateOf(memoryQuery) }

    when {
        isLoading && plugins == null -> CenteredLoading("Loading plugins…")
        errorMessage != null && plugins == null -> CenteredMessage(
            title = "Couldn't load plugins",
            body = errorMessage,
            actionLabel = "Retry",
            onAction = onRefresh,
        )
        else -> Column(modifier = Modifier.fillMaxSize()) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                PluginSection.entries.forEach { entry ->
                    FilterChip(
                        selected = section == entry,
                        onClick = { section = entry },
                        label = { Text(entry.label) },
                    )
                }
            }

            LazyColumn(
                modifier = Modifier.weight(1f).fillMaxWidth(),
                contentPadding = PaddingValues(horizontal = 16.dp, vertical = 8.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                when (section) {
                    PluginSection.Providers -> {
                        val list = plugins?.providers.orEmpty()
                        if (list.isEmpty()) item { EmptyHint("No model providers configured.") }
                        items(list, key = { it.id }) { p ->
                            SimpleInfoCard(
                                title = p.label,
                                subtitle = "${p.kind} · ${p.defaultModel}",
                                badge = if (p.enabled) "Enabled" else "Off",
                            )
                        }
                    }
                    PluginSection.Tools -> {
                        val list = plugins?.customTools.orEmpty()
                        if (list.isEmpty()) item { EmptyHint("No custom tools installed.") }
                        items(list, key = { it.id }) { tool ->
                            SimpleInfoCard(
                                title = tool.name,
                                subtitle = tool.description.ifBlank { tool.kind },
                                badge = if (tool.enabled) tool.kind else "Off",
                            )
                        }
                    }
                    PluginSection.Mcp -> {
                        val list = plugins?.mcpServers.orEmpty()
                        if (list.isEmpty()) item { EmptyHint("No MCP servers connected.") }
                        items(list, key = { it.id }) { server ->
                            SimpleInfoCard(
                                title = server.name,
                                subtitle = "${server.transport} · ${server.discoveredTools} tools",
                                badge = if (server.enabled) "Active" else "Off",
                            )
                        }
                    }
                    PluginSection.Grants -> {
                        val list = plugins?.mcpGrants.orEmpty()
                        if (list.isEmpty()) item { EmptyHint("No incoming MCP grants.") }
                        items(list, key = { it.id }) { grant ->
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
                                    Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                                        Text(grant.clientName, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
                                        Text(
                                            text = "${grant.preset} · ${grant.callsUsedToday}/${grant.dailyCallLimit} calls today",
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        )
                                    }
                                    if (grant.revoked) {
                                        Text("Revoked", style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.error)
                                    } else {
                                        OutlinedButton(onClick = { onRevokeGrant(grant.id) }) {
                                            Text("Revoke")
                                        }
                                    }
                                }
                            }
                        }
                    }
                    PluginSection.Skills -> {
                        val list = plugins?.skills.orEmpty()
                        if (list.isEmpty()) item { EmptyHint("No skills installed.") }
                        items(list, key = { "${it.agentId.orEmpty()}:${it.slug}" }) { skill ->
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
                                    Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
                                        Text(skill.name, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
                                        if (skill.description.isNotBlank()) {
                                            Text(
                                                text = skill.description,
                                                style = MaterialTheme.typography.bodySmall,
                                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                            )
                                        }
                                    }
                                    Switch(
                                        checked = skill.enabled,
                                        onCheckedChange = { onToggleSkill(skill.slug, it, skill.agentId) },
                                    )
                                }
                            }
                        }
                    }
                    PluginSection.Memory -> {
                        item {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                OutlinedTextField(
                                    value = searchDraft,
                                    onValueChange = { searchDraft = it },
                                    placeholder = { Text("Search memory…") },
                                    singleLine = true,
                                    modifier = Modifier.weight(1f),
                                )
                                Button(onClick = { onSearchMemory(searchDraft) }) {
                                    Text("Search")
                                }
                            }
                        }
                        val items = memory?.items.orEmpty()
                        if (items.isEmpty()) item { EmptyHint("No matching memories.") }
                        items(items, key = { it.id }) { mem ->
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
                                    Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                                        Text(mem.content, style = MaterialTheme.typography.bodySmall)
                                        Text(
                                            text = "${mem.kind} · ${mem.scope}",
                                            style = MaterialTheme.typography.labelSmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                        )
                                    }
                                    TextButton(onClick = { onDeleteMemory(mem.id) }) {
                                        Text("Delete", color = MaterialTheme.colorScheme.error)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SimpleInfoCard(title: String, subtitle: String, badge: String) {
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
            Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
                Text(title, style = MaterialTheme.typography.titleSmall, fontWeight = FontWeight.SemiBold)
                Text(subtitle, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            Text(badge, style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.primary)
        }
    }
}

@Composable
private fun EmptyHint(text: String) {
    Text(
        text = text,
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(vertical = 12.dp),
    )
}
