package ai.nomibot.app

import ai.nomibot.app.state.RemoteAppController
import ai.nomibot.app.state.RemoteTab
import ai.nomibot.app.ui.ChannelsScreen
import ai.nomibot.app.ui.ChatsScreen
import ai.nomibot.app.ui.ConnectionPill
import ai.nomibot.app.ui.ConversationScreen
import ai.nomibot.app.ui.HostScreen
import ai.nomibot.app.ui.NomiBotTheme
import ai.nomibot.app.ui.PairingScreen
import ai.nomibot.app.ui.PluginsScreen
import ai.nomibot.app.ui.ScoutScreen
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.NavigationBar
import androidx.compose.material3.NavigationBarItem
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun NomiBotApp(controller: RemoteAppController) {
    val state by controller.state.collectAsState()

    NomiBotTheme {
        if (state.pairedHost == null) {
            PairingScreen(
                defaultDeviceName = controller.defaultDeviceName,
                isPairing = state.isPairing,
                errorMessage = state.pairingError,
                onPair = controller::pair,
            )
            return@NomiBotTheme
        }

        val activeConversation = state.activeConversation
        if (activeConversation != null) {
            Scaffold { padding ->
                Box(modifier = Modifier.fillMaxSize().padding(padding)) {
                    ConversationScreen(
                        target = activeConversation,
                        snapshot = state.conversationSnapshot,
                        isLoading = state.conversationLoading,
                        errorMessage = state.conversationError,
                        streamingDraft = state.streamingDraft,
                        streamingThinking = state.streamingThinking,
                        onBack = controller::closeConversation,
                        onRetry = controller::refreshActiveConversation,
                        onSend = controller::sendMessage,
                        onStop = controller::stopActiveConversation,
                        onQueueControl = controller::queueControl,
                        onResolveApproval = controller::resolveApproval,
                        onAnswerPrompt = controller::answerPrompt,
                        onAcceptSkill = controller::acceptSkillSuggestion,
                    )
                }
            }
            return@NomiBotTheme
        }

        Scaffold(
            topBar = {
                TopAppBar(
                    title = {
                        Text(
                            text = state.activeTab.label,
                            fontWeight = FontWeight.Bold,
                        )
                    },
                    actions = {
                        ConnectionPill(
                            connectionState = state.connectionState,
                            modifier = Modifier.padding(end = 12.dp),
                        )
                    },
                )
            },
            bottomBar = {
                NavigationBar {
                    RemoteTab.entries.forEach { tab ->
                        NavigationBarItem(
                            selected = state.activeTab == tab,
                            onClick = { controller.selectTab(tab) },
                            icon = {
                                val badge = when (tab) {
                                    RemoteTab.Chats -> "●"
                                    RemoteTab.Channels -> "#"
                                    RemoteTab.Scout -> "✦"
                                    RemoteTab.Plugins -> "◇"
                                    RemoteTab.Host -> "⌂"
                                }
                                Text(badge)
                            },
                            label = { Text(tab.label) },
                        )
                    }
                }
            },
        ) { padding ->
            Column(modifier = Modifier.fillMaxSize().padding(padding)) {
                state.bannerMessage?.let { msg ->
                    Surface(
                        color = MaterialTheme.colorScheme.secondaryContainer,
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 6.dp),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text(
                                text = msg,
                                style = MaterialTheme.typography.bodySmall,
                                color = MaterialTheme.colorScheme.onSecondaryContainer,
                                modifier = Modifier.weight(1f),
                            )
                            TextButton(onClick = controller::clearBanner) {
                                Text("Dismiss")
                            }
                        }
                    }
                }

                Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                    when (state.activeTab) {
                        RemoteTab.Chats -> ChatsScreen(
                            agents = state.agents,
                            isLoading = state.agentsLoading,
                            errorMessage = state.agentsError,
                            onRefresh = controller::refreshAgents,
                            onSelectAgent = controller::openAgentConversation,
                        )
                        RemoteTab.Channels -> ChannelsScreen(
                            channels = state.channels,
                            agents = state.agents,
                            isLoading = state.channelsLoading,
                            errorMessage = state.channelsError,
                            onRefresh = controller::refreshChannels,
                            onSelectChannel = controller::openChannelConversation,
                        )
                        RemoteTab.Scout -> ScoutScreen(
                            scout = state.scout,
                            isLoading = state.scoutLoading,
                            errorMessage = state.scoutError,
                            onRefresh = controller::refreshScout,
                            onUpdateConfig = controller::updateScoutConfig,
                            onActOnFollowUp = controller::actOnFollowUp,
                            onRunRoutineNow = controller::runRoutineNow,
                        )
                        RemoteTab.Plugins -> PluginsScreen(
                            plugins = state.plugins,
                            memory = state.memory,
                            memoryQuery = state.memoryQuery,
                            isLoading = state.pluginsLoading,
                            errorMessage = state.pluginsError,
                            onRefresh = {
                                controller.refreshPlugins()
                                controller.refreshMemory(state.memoryQuery)
                            },
                            onToggleSkill = controller::toggleSkill,
                            onRevokeGrant = controller::revokeMcpGrant,
                            onSearchMemory = controller::searchMemory,
                            onDeleteMemory = controller::deleteMemory,
                        )
                        RemoteTab.Host -> HostScreen(
                            connectionState = state.connectionState,
                            pairedHost = state.pairedHost,
                            hostStatus = state.hostStatus,
                            onReconnect = controller::reconnect,
                            onDisconnect = controller::disconnect,
                            onUnpair = controller::unpair,
                        )
                    }
                }
            }
        }
    }
}
