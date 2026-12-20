package app.thacti.android.storage

import android.content.Context
import androidx.room.Dao
import androidx.room.Database
import androidx.room.Entity
import androidx.room.Index
import androidx.room.Insert
import androidx.room.OnConflictStrategy
import androidx.room.PrimaryKey
import androidx.room.Query
import androidx.room.Room
import androidx.room.RoomDatabase
import kotlinx.serialization.encodeToString
import kotlinx.serialization.json.Json

@Entity(tableName = "settings")
data class SettingsEntity(
    @PrimaryKey val key: String,
    val valueJson: String,
    val updatedAt: Long,
)

@Entity(tableName = "encrypted_secrets")
data class EncryptedSecretEntity(
    @PrimaryKey val providerId: String,
    val encryptedBlob: String,
    val keyHint: String,
    val updatedAt: Long,
)

@Entity(tableName = "glossary_terms", indices = [Index(value = ["term"], unique = true)])
data class GlossaryTermEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val term: String,
    val spokenHint: String?,
    val category: String,
    val enabled: Boolean = true,
    val createdAt: Long,
)

@Entity(tableName = "privacy_blocklist", indices = [Index(value = ["packageName"], unique = true)])
data class PrivacyBlocklistEntity(
    @PrimaryKey(autoGenerate = true) val id: Long = 0,
    val packageName: String,
    val displayLabel: String,
    val enabled: Boolean = true,
    val isBuiltin: Boolean = false,
)

@Entity(tableName = "voice_history")
data class VoiceHistoryEntity(
    @PrimaryKey val id: String,
    val createdAt: Long,
    val sourcePackage: String,
    val sttProvider: String,
    val llmProvider: String?,
    val mode: String,
    val rawTranscript: String,
    val finalText: String,
    val injected: Boolean,
    val latencyMs: Long,
)

@Dao
interface ThactiDao {
    @Query("SELECT valueJson FROM settings WHERE key = :key LIMIT 1")
    suspend fun getSettingJson(key: String): String?

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putSetting(entity: SettingsEntity)

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun putSecret(entity: EncryptedSecretEntity)

    @Query("SELECT * FROM encrypted_secrets WHERE providerId = :providerId LIMIT 1")
    suspend fun getSecret(providerId: String): EncryptedSecretEntity?

    @Query("DELETE FROM encrypted_secrets WHERE providerId = :providerId")
    suspend fun deleteSecret(providerId: String)

    @Query("SELECT * FROM encrypted_secrets ORDER BY providerId ASC")
    suspend fun listSecrets(): List<EncryptedSecretEntity>

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun upsertGlossary(entity: GlossaryTermEntity)

    @Query("SELECT * FROM glossary_terms ORDER BY term ASC")
    suspend fun listGlossary(): List<GlossaryTermEntity>

    @Query("DELETE FROM glossary_terms WHERE id = :id")
    suspend fun deleteGlossary(id: Long)

    @Insert(onConflict = OnConflictStrategy.IGNORE)
    suspend fun insertBlocklistIgnore(entity: PrivacyBlocklistEntity)

    @Query("SELECT * FROM privacy_blocklist ORDER BY isBuiltin DESC, displayLabel ASC")
    suspend fun listBlocklist(): List<PrivacyBlocklistEntity>

    @Query("UPDATE privacy_blocklist SET enabled = :enabled WHERE id = :id")
    suspend fun toggleBlocklist(id: Long, enabled: Boolean)

    @Query("DELETE FROM privacy_blocklist WHERE id = :id AND isBuiltin = 0")
    suspend fun deleteCustomBlocklist(id: Long)

    @Insert(onConflict = OnConflictStrategy.REPLACE)
    suspend fun insertHistory(entity: VoiceHistoryEntity)

    @Query(
        "SELECT * FROM voice_history WHERE (:query = '' OR rawTranscript LIKE '%' || :query || '%' OR finalText LIKE '%' || :query || '%') ORDER BY createdAt DESC LIMIT :limit",
    )
    suspend fun searchHistory(query: String, limit: Int = 50): List<VoiceHistoryEntity>
}

@Database(
    entities = [
        SettingsEntity::class,
        EncryptedSecretEntity::class,
        GlossaryTermEntity::class,
        PrivacyBlocklistEntity::class,
        VoiceHistoryEntity::class,
    ],
    version = 1,
    exportSchema = false,
)
abstract class ThactiDatabase : RoomDatabase() {
    abstract fun dao(): ThactiDao

    companion object {
        fun build(context: Context): ThactiDatabase =
            Room.databaseBuilder(
                context.applicationContext,
                ThactiDatabase::class.java,
                "thacti_android.db",
            ).build()
    }
}

class ThactiRepository(
    private val dao: ThactiDao,
    private val vault: KeystoreVault = KeystoreVault(),
    val recovery: RecoveryBuffer = RecoveryBuffer(),
) {
    private val json = Json { ignoreUnknownKeys = true; encodeDefaults = true }

    suspend fun ensureSeeded() {
        for ((pkg, label) in ThaiBanksSeed.BUILTIN_BLOCKED_PACKAGES) {
            dao.insertBlocklistIgnore(
                PrivacyBlocklistEntity(
                    packageName = pkg,
                    displayLabel = label,
                    enabled = true,
                    isBuiltin = true,
                ),
            )
        }
    }

    suspend fun getSettings(): AppSettings {
        val raw = dao.getSettingJson(SETTINGS_KEY) ?: return AppSettings()
        return runCatching { json.decodeFromString<AppSettings>(raw) }.getOrDefault(AppSettings())
    }

    suspend fun saveSettings(settings: AppSettings) {
        dao.putSetting(
            SettingsEntity(
                key = SETTINGS_KEY,
                valueJson = json.encodeToString(settings),
                updatedAt = System.currentTimeMillis(),
            ),
        )
    }

    suspend fun saveApiKey(providerId: String, rawKey: String): ConfiguredProvider {
        val id = providerId.trim().lowercase()
        val blob = vault.encrypt(rawKey)
        val hint = KeyMasker.maskApiKey(rawKey)
        val now = System.currentTimeMillis()
        dao.putSecret(EncryptedSecretEntity(id, blob, hint, now))
        return ConfiguredProvider(id, hint, now)
    }

    suspend fun getApiKey(providerId: String): String? {
        val entity = dao.getSecret(providerId.trim().lowercase()) ?: return null
        return runCatching { vault.decrypt(entity.encryptedBlob) }.getOrNull()
    }

    suspend fun deleteApiKey(providerId: String) {
        dao.deleteSecret(providerId.trim().lowercase())
    }

    suspend fun listConfiguredProviders(): List<ConfiguredProvider> =
        dao.listSecrets().map { ConfiguredProvider(it.providerId, it.keyHint, it.updatedAt) }

    suspend fun listGlossary(): List<GlossaryTermEntity> = dao.listGlossary()

    suspend fun upsertGlossary(term: String, spokenHint: String?, category: String) {
        val clean = term.trim()
        if (clean.isEmpty()) return
        dao.upsertGlossary(
            GlossaryTermEntity(
                term = clean,
                spokenHint = spokenHint?.trim()?.ifEmpty { null },
                category = category,
                enabled = true,
                createdAt = System.currentTimeMillis(),
            ),
        )
    }

    suspend fun deleteGlossary(id: Long) = dao.deleteGlossary(id)

    suspend fun listBlocklist(): List<PrivacyBlocklistEntity> = dao.listBlocklist()

    suspend fun enabledBlockedPackages(): Set<String> =
        dao.listBlocklist().filter { it.enabled }.map { it.packageName.lowercase() }.toSet()

    suspend fun addBlocklistPackage(packageName: String, displayLabel: String) {
        val pkg = packageName.trim().lowercase()
        if (pkg.isEmpty()) return
        dao.insertBlocklistIgnore(
            PrivacyBlocklistEntity(
                packageName = pkg,
                displayLabel = displayLabel.trim().ifEmpty { pkg },
                enabled = true,
                isBuiltin = false,
            ),
        )
    }

    suspend fun toggleBlocklist(id: Long, enabled: Boolean) = dao.toggleBlocklist(id, enabled)

    suspend fun deleteBlocklist(id: Long) = dao.deleteCustomBlocklist(id)

    suspend fun insertHistory(entry: VoiceHistoryEntity) = dao.insertHistory(entry)

    suspend fun searchHistory(query: String): List<VoiceHistoryEntity> =
        dao.searchHistory(query.trim())

    companion object {
        private const val SETTINGS_KEY = "app_settings"
    }
}
