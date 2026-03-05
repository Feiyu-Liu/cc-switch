use super::super::{lock_conn, Database};
use crate::app_config::AppType;
use crate::error::AppError;
use serde::{Deserialize, Serialize};

fn invalid_data_err(column_idx: usize, err: &AppError) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        column_idx,
        rusqlite::types::Type::Text,
        Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            err.to_string(),
        )),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OAuthProviderKind {
    Codex,
    Claude,
    Gemini,
}

impl OAuthProviderKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Codex => "codex",
            Self::Claude => "claude",
            Self::Gemini => "gemini",
        }
    }
}

impl std::str::FromStr for OAuthProviderKind {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "codex" => Ok(Self::Codex),
            "claude" => Ok(Self::Claude),
            "gemini" => Ok(Self::Gemini),
            other => Err(AppError::InvalidInput(format!(
                "Unsupported oauth provider kind: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OAuthSelectionMode {
    Profile,
    Account,
}

impl OAuthSelectionMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Profile => "profile",
            Self::Account => "account",
        }
    }
}

impl std::str::FromStr for OAuthSelectionMode {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "profile" => Ok(Self::Profile),
            "account" => Ok(Self::Account),
            other => Err(AppError::InvalidInput(format!(
                "Unsupported oauth selection mode: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum OAuthAccountStatus {
    Active,
    Cooling,
    Disabled,
    Revoked,
}

impl OAuthAccountStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Cooling => "cooling",
            Self::Disabled => "disabled",
            Self::Revoked => "revoked",
        }
    }
}

impl std::str::FromStr for OAuthAccountStatus {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "cooling" => Ok(Self::Cooling),
            "disabled" => Ok(Self::Disabled),
            "revoked" => Ok(Self::Revoked),
            other => Err(AppError::InvalidInput(format!(
                "Unsupported oauth account status: {other}"
            ))),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OAuthProfile {
    pub id: String,
    pub provider_kind: OAuthProviderKind,
    pub name: String,
    pub auth_url: Option<String>,
    pub token_url: Option<String>,
    pub client_id: Option<String>,
    pub client_secret_ref: Option<String>,
    pub scopes: Vec<String>,
    pub strategy: String,
    pub refresh_lead_seconds: u32,
    pub enabled: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct OAuthAccount {
    pub id: String,
    pub profile_id: String,
    pub account_id: String,
    pub email: Option<String>,
    pub access_token_ref: Option<String>,
    pub refresh_token_ref: Option<String>,
    pub expires_at: Option<i64>,
    pub status: OAuthAccountStatus,
    pub health_score: f64,
    pub cooldown_until: Option<i64>,
    pub last_error: Option<String>,
    pub last_used_at: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OAuthPkceState {
    pub state: String,
    pub profile_id: Option<String>,
    pub code_verifier: String,
    pub redirect_uri: String,
    pub created_at: i64,
    pub expires_at: i64,
    pub consumed_at: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ProviderAuthBinding {
    pub provider_id: String,
    pub app_type: String,
    pub profile_id: String,
    pub account_id: Option<String>,
    pub mode: OAuthSelectionMode,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct OAuthSecretRef {
    pub id: String,
    pub account_id: Option<String>,
    pub secret_kind: String,
    pub provider_kind: OAuthProviderKind,
    pub cipher_text: String,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Database {
    pub fn upsert_oauth_profile(&self, profile: &OAuthProfile) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        let scopes_json = serde_json::to_string(&profile.scopes)
            .map_err(|e| AppError::Database(format!("Failed to serialize oauth scopes: {e}")))?;

        conn.execute(
            "INSERT INTO oauth_profiles (
                id, provider_kind, name, auth_url, token_url, client_id, client_secret_ref,
                scopes, strategy, refresh_lead_seconds, enabled, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
            ON CONFLICT(id) DO UPDATE SET
                provider_kind = excluded.provider_kind,
                name = excluded.name,
                auth_url = excluded.auth_url,
                token_url = excluded.token_url,
                client_id = excluded.client_id,
                client_secret_ref = excluded.client_secret_ref,
                scopes = excluded.scopes,
                strategy = excluded.strategy,
                refresh_lead_seconds = excluded.refresh_lead_seconds,
                enabled = excluded.enabled,
                updated_at = excluded.updated_at",
            rusqlite::params![
                profile.id,
                profile.provider_kind.as_str(),
                profile.name,
                profile.auth_url,
                profile.token_url,
                profile.client_id,
                profile.client_secret_ref,
                scopes_json,
                profile.strategy,
                profile.refresh_lead_seconds as i64,
                if profile.enabled { 1 } else { 0 },
                profile.created_at,
                profile.updated_at,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(())
    }

    pub fn list_oauth_profiles(&self) -> Result<Vec<OAuthProfile>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn
            .prepare(
                "SELECT id, provider_kind, name, auth_url, token_url, client_id, client_secret_ref,
                        scopes, strategy, refresh_lead_seconds, enabled, created_at, updated_at
                 FROM oauth_profiles
                 ORDER BY updated_at DESC, created_at DESC, id ASC",
            )
            .map_err(|e| AppError::Database(e.to_string()))?;

        let rows = stmt
            .query_map([], |row| {
                let scopes_str: String = row.get(7)?;
                let scopes: Vec<String> = serde_json::from_str(&scopes_str).unwrap_or_default();
                let kind_str: String = row.get(1)?;
                let provider_kind = kind_str
                    .parse::<OAuthProviderKind>()
                    .map_err(|err| invalid_data_err(1, &err))?;

                Ok(OAuthProfile {
                    id: row.get(0)?,
                    provider_kind,
                    name: row.get(2)?,
                    auth_url: row.get(3)?,
                    token_url: row.get(4)?,
                    client_id: row.get(5)?,
                    client_secret_ref: row.get(6)?,
                    scopes,
                    strategy: row.get(8)?,
                    refresh_lead_seconds: row.get::<_, i64>(9)? as u32,
                    enabled: row.get::<_, i64>(10)? != 0,
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows)
    }

    pub fn get_oauth_profile_by_id(
        &self,
        profile_id: &str,
    ) -> Result<Option<OAuthProfile>, AppError> {
        let conn = lock_conn!(self.conn);
        let result = conn.query_row(
            "SELECT id, provider_kind, name, auth_url, token_url, client_id, client_secret_ref,
                    scopes, strategy, refresh_lead_seconds, enabled, created_at, updated_at
             FROM oauth_profiles WHERE id = ?1",
            rusqlite::params![profile_id],
            |row| {
                let scopes_str: String = row.get(7)?;
                let scopes: Vec<String> = serde_json::from_str(&scopes_str).unwrap_or_default();
                let kind_str: String = row.get(1)?;
                let provider_kind = kind_str
                    .parse::<OAuthProviderKind>()
                    .map_err(|err| invalid_data_err(1, &err))?;

                Ok(OAuthProfile {
                    id: row.get(0)?,
                    provider_kind,
                    name: row.get(2)?,
                    auth_url: row.get(3)?,
                    token_url: row.get(4)?,
                    client_id: row.get(5)?,
                    client_secret_ref: row.get(6)?,
                    scopes,
                    strategy: row.get(8)?,
                    refresh_lead_seconds: row.get::<_, i64>(9)? as u32,
                    enabled: row.get::<_, i64>(10)? != 0,
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                })
            },
        );

        match result {
            Ok(profile) => Ok(Some(profile)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(AppError::Database(e.to_string())),
        }
    }

    pub fn delete_oauth_profile(&self, profile_id: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "DELETE FROM oauth_profiles WHERE id = ?1",
            rusqlite::params![profile_id],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn upsert_oauth_account(&self, account: &OAuthAccount) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO oauth_accounts (
                id, profile_id, account_id, email, access_token_ref, refresh_token_ref, expires_at,
                status, health_score, cooldown_until, last_error, last_used_at, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
            ON CONFLICT(id) DO UPDATE SET
                profile_id = excluded.profile_id,
                account_id = excluded.account_id,
                email = excluded.email,
                access_token_ref = excluded.access_token_ref,
                refresh_token_ref = excluded.refresh_token_ref,
                expires_at = excluded.expires_at,
                status = excluded.status,
                health_score = excluded.health_score,
                cooldown_until = excluded.cooldown_until,
                last_error = excluded.last_error,
                last_used_at = excluded.last_used_at,
                updated_at = excluded.updated_at",
            rusqlite::params![
                account.id,
                account.profile_id,
                account.account_id,
                account.email,
                account.access_token_ref,
                account.refresh_token_ref,
                account.expires_at,
                account.status.as_str(),
                account.health_score,
                account.cooldown_until,
                account.last_error,
                account.last_used_at,
                account.created_at,
                account.updated_at,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(())
    }

    pub fn list_oauth_accounts_by_profile(
        &self,
        profile_id: &str,
    ) -> Result<Vec<OAuthAccount>, AppError> {
        let conn = lock_conn!(self.conn);
        let mut stmt = conn
            .prepare(
                "SELECT id, profile_id, account_id, email, access_token_ref, refresh_token_ref,
                        expires_at, status, health_score, cooldown_until, last_error, last_used_at,
                        created_at, updated_at
                 FROM oauth_accounts
                 WHERE profile_id = ?1
                 ORDER BY updated_at DESC, created_at DESC, id ASC",
            )
            .map_err(|e| AppError::Database(e.to_string()))?;

        let rows = stmt
            .query_map(rusqlite::params![profile_id], |row| {
                let status_str: String = row.get(7)?;
                let status = status_str
                    .parse::<OAuthAccountStatus>()
                    .map_err(|err| invalid_data_err(7, &err))?;

                Ok(OAuthAccount {
                    id: row.get(0)?,
                    profile_id: row.get(1)?,
                    account_id: row.get(2)?,
                    email: row.get(3)?,
                    access_token_ref: row.get(4)?,
                    refresh_token_ref: row.get(5)?,
                    expires_at: row.get(6)?,
                    status,
                    health_score: row.get(8)?,
                    cooldown_until: row.get(9)?,
                    last_error: row.get(10)?,
                    last_used_at: row.get(11)?,
                    created_at: row.get(12)?,
                    updated_at: row.get(13)?,
                })
            })
            .map_err(|e| AppError::Database(e.to_string()))?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(rows)
    }

    pub fn get_oauth_account_by_id(
        &self,
        account_id: &str,
    ) -> Result<Option<OAuthAccount>, AppError> {
        let conn = lock_conn!(self.conn);
        let result = conn.query_row(
            "SELECT id, profile_id, account_id, email, access_token_ref, refresh_token_ref,
                    expires_at, status, health_score, cooldown_until, last_error, last_used_at,
                    created_at, updated_at
             FROM oauth_accounts WHERE id = ?1",
            rusqlite::params![account_id],
            |row| {
                let status_str: String = row.get(7)?;
                let status = status_str
                    .parse::<OAuthAccountStatus>()
                    .map_err(|err| invalid_data_err(7, &err))?;

                Ok(OAuthAccount {
                    id: row.get(0)?,
                    profile_id: row.get(1)?,
                    account_id: row.get(2)?,
                    email: row.get(3)?,
                    access_token_ref: row.get(4)?,
                    refresh_token_ref: row.get(5)?,
                    expires_at: row.get(6)?,
                    status,
                    health_score: row.get(8)?,
                    cooldown_until: row.get(9)?,
                    last_error: row.get(10)?,
                    last_used_at: row.get(11)?,
                    created_at: row.get(12)?,
                    updated_at: row.get(13)?,
                })
            },
        );

        match result {
            Ok(account) => Ok(Some(account)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(AppError::Database(e.to_string())),
        }
    }

    pub fn delete_oauth_account(&self, account_id: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "DELETE FROM oauth_accounts WHERE id = ?1",
            rusqlite::params![account_id],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn upsert_oauth_pkce_state(&self, state: &OAuthPkceState) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO oauth_pkce_states (
                state, profile_id, code_verifier, redirect_uri, created_at, expires_at, consumed_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(state) DO UPDATE SET
                profile_id = excluded.profile_id,
                code_verifier = excluded.code_verifier,
                redirect_uri = excluded.redirect_uri,
                created_at = excluded.created_at,
                expires_at = excluded.expires_at,
                consumed_at = excluded.consumed_at",
            rusqlite::params![
                state.state,
                state.profile_id,
                state.code_verifier,
                state.redirect_uri,
                state.created_at,
                state.expires_at,
                state.consumed_at,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(())
    }

    pub fn consume_oauth_pkce_state(
        &self,
        state: &str,
        consumed_at: i64,
    ) -> Result<Option<OAuthPkceState>, AppError> {
        let conn = lock_conn!(self.conn);
        let tx = conn
            .unchecked_transaction()
            .map_err(|e| AppError::Database(e.to_string()))?;

        let row = tx.query_row(
            "SELECT state, profile_id, code_verifier, redirect_uri, created_at, expires_at, consumed_at
             FROM oauth_pkce_states WHERE state = ?1",
            rusqlite::params![state],
            |r| {
                Ok(OAuthPkceState {
                    state: r.get(0)?,
                    profile_id: r.get(1)?,
                    code_verifier: r.get(2)?,
                    redirect_uri: r.get(3)?,
                    created_at: r.get(4)?,
                    expires_at: r.get(5)?,
                    consumed_at: r.get(6)?,
                })
            },
        );

        let pkce = match row {
            Ok(value) => value,
            Err(rusqlite::Error::QueryReturnedNoRows) => {
                tx.commit().map_err(|e| AppError::Database(e.to_string()))?;
                return Ok(None);
            }
            Err(e) => return Err(AppError::Database(e.to_string())),
        };

        if pkce.consumed_at.is_some() || pkce.expires_at < consumed_at {
            tx.commit().map_err(|e| AppError::Database(e.to_string()))?;
            return Ok(None);
        }

        tx.execute(
            "UPDATE oauth_pkce_states SET consumed_at = ?2 WHERE state = ?1",
            rusqlite::params![state, consumed_at],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;

        tx.commit().map_err(|e| AppError::Database(e.to_string()))?;

        Ok(Some(OAuthPkceState {
            consumed_at: Some(consumed_at),
            ..pkce
        }))
    }

    pub fn purge_expired_oauth_pkce_states(&self, now_ts: i64) -> Result<usize, AppError> {
        let conn = lock_conn!(self.conn);
        let rows = conn
            .execute(
                "DELETE FROM oauth_pkce_states WHERE expires_at < ?1 OR consumed_at IS NOT NULL",
                rusqlite::params![now_ts],
            )
            .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(rows)
    }

    pub fn upsert_provider_auth_binding(
        &self,
        binding: &ProviderAuthBinding,
    ) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO provider_auth_bindings (
                provider_id, app_type, profile_id, account_id, mode, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(provider_id, app_type) DO UPDATE SET
                profile_id = excluded.profile_id,
                account_id = excluded.account_id,
                mode = excluded.mode,
                updated_at = excluded.updated_at",
            rusqlite::params![
                binding.provider_id,
                binding.app_type,
                binding.profile_id,
                binding.account_id,
                binding.mode.as_str(),
                binding.created_at,
                binding.updated_at,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(())
    }

    pub fn get_provider_auth_binding(
        &self,
        provider_id: &str,
        app_type: &AppType,
    ) -> Result<Option<ProviderAuthBinding>, AppError> {
        let conn = lock_conn!(self.conn);
        let result = conn.query_row(
            "SELECT provider_id, app_type, profile_id, account_id, mode, created_at, updated_at
             FROM provider_auth_bindings WHERE provider_id = ?1 AND app_type = ?2",
            rusqlite::params![provider_id, app_type.as_str()],
            |row| {
                let mode_str: String = row.get(4)?;
                let mode = mode_str
                    .parse::<OAuthSelectionMode>()
                    .map_err(|err| invalid_data_err(4, &err))?;

                Ok(ProviderAuthBinding {
                    provider_id: row.get(0)?,
                    app_type: row.get(1)?,
                    profile_id: row.get(2)?,
                    account_id: row.get(3)?,
                    mode,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            },
        );

        match result {
            Ok(binding) => Ok(Some(binding)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(AppError::Database(e.to_string())),
        }
    }

    pub fn delete_provider_auth_binding(
        &self,
        provider_id: &str,
        app_type: &AppType,
    ) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "DELETE FROM provider_auth_bindings WHERE provider_id = ?1 AND app_type = ?2",
            rusqlite::params![provider_id, app_type.as_str()],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }

    pub fn upsert_oauth_secret_ref(&self, secret: &OAuthSecretRef) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "INSERT INTO oauth_token_secrets (
                id, account_id, secret_kind, provider_kind, cipher_text, created_at, updated_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(id) DO UPDATE SET
                account_id = excluded.account_id,
                secret_kind = excluded.secret_kind,
                provider_kind = excluded.provider_kind,
                cipher_text = excluded.cipher_text,
                updated_at = excluded.updated_at",
            rusqlite::params![
                secret.id,
                secret.account_id,
                secret.secret_kind,
                secret.provider_kind.as_str(),
                secret.cipher_text,
                secret.created_at,
                secret.updated_at,
            ],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;

        Ok(())
    }

    pub fn get_oauth_secret_ref(
        &self,
        secret_id: &str,
    ) -> Result<Option<OAuthSecretRef>, AppError> {
        let conn = lock_conn!(self.conn);
        let result = conn.query_row(
            "SELECT id, account_id, secret_kind, provider_kind, cipher_text, created_at, updated_at
             FROM oauth_token_secrets WHERE id = ?1",
            rusqlite::params![secret_id],
            |row| {
                let kind_str: String = row.get(3)?;
                let provider_kind = kind_str
                    .parse::<OAuthProviderKind>()
                    .map_err(|err| invalid_data_err(3, &err))?;

                Ok(OAuthSecretRef {
                    id: row.get(0)?,
                    account_id: row.get(1)?,
                    secret_kind: row.get(2)?,
                    provider_kind,
                    cipher_text: row.get(4)?,
                    created_at: row.get(5)?,
                    updated_at: row.get(6)?,
                })
            },
        );

        match result {
            Ok(secret) => Ok(Some(secret)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(AppError::Database(e.to_string())),
        }
    }

    pub fn delete_oauth_secret_ref(&self, secret_id: &str) -> Result<(), AppError> {
        let conn = lock_conn!(self.conn);
        conn.execute(
            "DELETE FROM oauth_token_secrets WHERE id = ?1",
            rusqlite::params![secret_id],
        )
        .map_err(|e| AppError::Database(e.to_string()))?;
        Ok(())
    }
}
