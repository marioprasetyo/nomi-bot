package ai.nomibot.remote

import ai.nomibot.sdk.CommandEnvelopeFfi
import ai.nomibot.sdk.NomiBotRemoteEngineFfi
import ai.nomibot.sdk.PlatformSecretStore
import ai.nomibot.sdk.RemoteConfigFfi
import ai.nomibot.sdk.RemoteErrorFfi
import kotlinx.coroutines.currentCoroutineContext
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.isActive

class RemoteClientException(
    val errorType: String,
    override val message: String,
    val retryable: Boolean,
    cause: Throwable? = null,
) : Exception(message, cause)

interface RemoteClientGateway {
    val connectionState: StateFlow<String>
    val pairedHost: StateFlow<PairedHostInfoDto?>
    fun refreshState()
    suspend fun pair(hostUrl: String, code: String, deviceName: String, platform: String): PairedHostInfoDto
    suspend fun connect()
    suspend fun disconnect()
    suspend fun unpair()
    suspend fun dispatch(commandJson: String): CommandOutcome
    suspend fun query(queryJson: String): SnapshotResponse
    fun events(afterSeq: ULong = 0u): Flow<DomainEventEnvelopeDto>
    fun live(conversationId: String? = null): Flow<LiveNotificationDto>
}

class NomiBotRemoteClient(
    dataDir: String,
    secretStore: PlatformSecretStore,
) : RemoteClientGateway {
    private val engine: NomiBotRemoteEngineFfi = runCatching {
        NomiBotRemoteEngineFfi(
            config = RemoteConfigFfi(dataDir = dataDir),
            secretStore = secretStore,
        )
    }.getOrElse { throw it.toRemoteException() }

    private val _connectionState = MutableStateFlow(engine.connectionState())
    override val connectionState: StateFlow<String> = _connectionState.asStateFlow()

    private val _pairedHost = MutableStateFlow(engine.cachedHostInfo()?.toDto())
    override val pairedHost: StateFlow<PairedHostInfoDto?> = _pairedHost.asStateFlow()

    override fun refreshState() {
        _connectionState.value = engine.connectionState()
        _pairedHost.value = engine.cachedHostInfo()?.toDto()
    }

    override suspend fun pair(
        hostUrl: String,
        code: String,
        deviceName: String,
        platform: String,
    ): PairedHostInfoDto {
        val info = runCatching {
            engine.pair(hostUrl.trim(), code.trim(), deviceName.trim(), platform)
        }.getOrElse { throw it.toRemoteException() }
        val dto = info.toDto()
        _pairedHost.value = dto
        _connectionState.value = engine.connectionState()
        return dto
    }

    override suspend fun connect() {
        _connectionState.value = "connecting"
        try {
            engine.connect()
        } catch (t: Throwable) {
            _connectionState.value = engine.connectionState()
            throw t.toRemoteException()
        }
        _connectionState.value = engine.connectionState()
    }

    override suspend fun disconnect() {
        engine.disconnect()
        _connectionState.value = engine.connectionState()
    }

    override suspend fun unpair() {
        try {
            engine.unpair()
        } catch (t: Throwable) {
            throw t.toRemoteException()
        } finally {
            _pairedHost.value = engine.cachedHostInfo()?.toDto()
            _connectionState.value = engine.connectionState()
        }
    }

    override suspend fun dispatch(commandJson: String): CommandOutcome {
        val envelope = CommandEnvelopeFfi(
            commandId = randomUuid(),
            issuedAtMs = currentTimeMillis().toULong(),
            hostId = _pairedHost.value?.hostId,
            commandJson = commandJson,
        )
        val outcome = runCatching {
            engine.dispatch(envelope)
        }.getOrElse { throw it.toRemoteException() }
        return CommandOutcome(
            commandId = outcome.commandId,
            committedSeq = outcome.committedSeq,
            resultJson = outcome.resultJson,
        )
    }

    override suspend fun query(queryJson: String): SnapshotResponse {
        val resp = runCatching {
            engine.query(queryJson)
        }.getOrElse { throw it.toRemoteException() }
        return SnapshotResponse(
            asOfSeq = resp.asOfSeq,
            capturedAtMs = resp.capturedAtMs,
            dataJson = resp.dataJson,
        )
    }

    override fun events(afterSeq: ULong): Flow<DomainEventEnvelopeDto> = flow {
        val sub = engine.subscribeEvents(afterSeq)
        while (currentCoroutineContext().isActive) {
            val batch = sub.nextBatch()
            for (payload in batch.payloadsJson) {
                runCatching {
                    NomiBotJson.decodeFromString<DomainEventEnvelopeDto>(payload)
                }.getOrNull()?.let { emit(it) }
            }
            if (batch.closed) break
            if (batch.payloadsJson.isEmpty()) delay(25)
        }
    }

    override fun live(conversationId: String?): Flow<LiveNotificationDto> = flow {
        val sub = engine.subscribeLive(conversationId)
        while (currentCoroutineContext().isActive) {
            val batch = sub.nextBatch()
            for (payload in batch.payloadsJson) {
                val note = runCatching {
                    NomiBotJson.decodeFromString<LiveNotificationDto>(payload)
                }.getOrNull() ?: continue
                if (note.type == "connection_changed" && note.state != null) {
                    _connectionState.value = note.state
                }
                emit(note)
            }
            if (batch.closed) break
            if (batch.payloadsJson.isEmpty()) delay(25)
        }
    }

    private fun ai.nomibot.sdk.PairedHostInfoFfi.toDto() = PairedHostInfoDto(
        hostUrl = hostUrl,
        hostId = hostId,
        hostName = hostName,
        deviceId = deviceId,
    )

    private fun Throwable.toRemoteException(): RemoteClientException = when (this) {
        is RemoteClientException -> this
        is RemoteErrorFfi.Engine -> RemoteClientException(
            errorType = errorType,
            message = reason,
            retryable = retryable,
            cause = this,
        )
        else -> RemoteClientException(
            errorType = "runtime",
            message = message ?: "Unable to reach the host right now.",
            retryable = true,
            cause = this,
        )
    }
}
