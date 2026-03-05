use crate::app_config::AppType;
use crate::database::{Database, OAuthAccount, OAuthProfile, ProviderAuthBinding};
use crate::error::AppError;
use crate::provider::Provider;
use crate::proxy::providers::AuthInfo;
use std::sync::Arc;

#[derive(Clone)]
pub struct OAuthService {
    db: Arc<Database>,
}

impl OAuthService {
    pub fn new(db: Arc<Database>) -> Self {
        Self { db }
    }

    pub fn db(&self) -> &Arc<Database> {
        &self.db
    }

    pub fn list_profiles(&self) -> Result<Vec<OAuthProfile>, AppError> {
        self.db.list_oauth_profiles()
    }

    pub fn get_profile(&self, profile_id: &str) -> Result<Option<OAuthProfile>, AppError> {
        self.db.get_oauth_profile_by_id(profile_id)
    }

    pub fn save_profile(&self, profile: &OAuthProfile) -> Result<(), AppError> {
        self.db.upsert_oauth_profile(profile)
    }

    pub fn delete_profile(&self, profile_id: &str) -> Result<(), AppError> {
        self.db.delete_oauth_profile(profile_id)
    }

    pub fn list_accounts(&self, profile_id: &str) -> Result<Vec<OAuthAccount>, AppError> {
        self.db.list_oauth_accounts_by_profile(profile_id)
    }

    pub fn get_account(&self, account_id: &str) -> Result<Option<OAuthAccount>, AppError> {
        self.db.get_oauth_account_by_id(account_id)
    }

    pub fn save_account(&self, account: &OAuthAccount) -> Result<(), AppError> {
        self.db.upsert_oauth_account(account)
    }

    pub fn delete_account(&self, account_id: &str) -> Result<(), AppError> {
        self.db.delete_oauth_account(account_id)
    }

    pub fn get_binding(
        &self,
        provider_id: &str,
        app_type: &AppType,
    ) -> Result<Option<ProviderAuthBinding>, AppError> {
        self.db.get_provider_auth_binding(provider_id, app_type)
    }

    pub fn save_binding(&self, binding: &ProviderAuthBinding) -> Result<(), AppError> {
        self.db.upsert_provider_auth_binding(binding)
    }

    pub fn remove_binding(&self, provider_id: &str, app_type: &AppType) -> Result<(), AppError> {
        self.db.delete_provider_auth_binding(provider_id, app_type)
    }

    /// OAuth 动态鉴权接缝（MVP 阶段）。
    ///
    /// 当前仅返回 None，让转发链路继续走现有 adapter.extract_auth fallback。
    pub fn resolve_auth(
        &self,
        app_type: &AppType,
        provider: &Provider,
        _request_model: &str,
    ) -> Result<Option<AuthInfo>, AppError> {
        let _ = self.db.get_provider_auth_binding(&provider.id, app_type)?;
        Ok(None)
    }
}
