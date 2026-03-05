use crate::app_config::AppType;
use crate::database::{
    OAuthAccount, OAuthAccountStatus, OAuthPkceState, OAuthProfile, OAuthProviderKind,
    OAuthSelectionMode, ProviderAuthBinding,
};
use crate::provider::ProviderAuthMode;
use crate::store::AppState;
use tauri::State;

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartOAuthLoginRequest {
    pub profile_id: String,
    pub state: String,
    pub code_verifier: String,
    pub redirect_uri: String,
    pub expires_at: i64,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthLoginState {
    pub profile_id: String,
    pub state: String,
    pub redirect_uri: String,
    pub expires_at: i64,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompleteOAuthLoginRequest {
    pub state: String,
    pub account_id: String,
    pub email: Option<String>,
    pub access_token_ref: Option<String>,
    pub refresh_token_ref: Option<String>,
    pub expires_at: Option<i64>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthLoginResult {
    pub profile_id: String,
    pub account_id: String,
    pub consumed_at: i64,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectOAuthAccountRequest {
    pub app: String,
    pub provider_id: String,
    pub profile_id: String,
    pub account_id: Option<String>,
    pub mode: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthAccountView {
    pub id: String,
    pub account_id: String,
    pub email: Option<String>,
    pub status: String,
    pub expires_at: Option<i64>,
    pub cooldown_until: Option<i64>,
    pub health_score: f64,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthProfileView {
    pub id: String,
    pub provider_kind: String,
    pub name: String,
    pub strategy: String,
    pub enabled: bool,
    pub refresh_lead_seconds: u32,
    pub accounts: Vec<OAuthAccountView>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DisconnectOAuthAccountRequest {
    pub profile_id: String,
    pub account_id: String,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OAuthBindingView {
    pub provider_id: String,
    pub app: String,
    pub profile_id: String,
    pub account_id: Option<String>,
    pub mode: String,
}

fn now_ts() -> i64 {
    chrono::Utc::now().timestamp()
}

fn mode_from_request(mode: Option<String>) -> Result<OAuthSelectionMode, String> {
    match mode.as_deref() {
        None => Ok(OAuthSelectionMode::Profile),
        Some(raw) => raw.parse::<OAuthSelectionMode>().map_err(|e| e.to_string()),
    }
}

fn profile_to_view(profile: OAuthProfile, accounts: Vec<OAuthAccount>) -> OAuthProfileView {
    OAuthProfileView {
        id: profile.id,
        provider_kind: profile.provider_kind.as_str().to_string(),
        name: profile.name,
        strategy: profile.strategy,
        enabled: profile.enabled,
        refresh_lead_seconds: profile.refresh_lead_seconds,
        accounts: accounts
            .into_iter()
            .map(|a| OAuthAccountView {
                id: a.id,
                account_id: a.account_id,
                email: a.email,
                status: a.status.as_str().to_string(),
                expires_at: a.expires_at,
                cooldown_until: a.cooldown_until,
                health_score: a.health_score,
                last_error: a.last_error,
            })
            .collect(),
    }
}

#[tauri::command]
pub fn start_oauth_login(
    state: State<'_, AppState>,
    request: StartOAuthLoginRequest,
) -> Result<OAuthLoginState, String> {
    let profile = state
        .oauth_service
        .get_profile(&request.profile_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("OAuth profile not found: {}", request.profile_id))?;

    if !profile.enabled {
        return Err(format!("OAuth profile is disabled: {}", profile.id));
    }

    let now = now_ts();
    let pkce = OAuthPkceState {
        state: request.state.clone(),
        profile_id: Some(request.profile_id.clone()),
        code_verifier: request.code_verifier,
        redirect_uri: request.redirect_uri.clone(),
        created_at: now,
        expires_at: request.expires_at,
        consumed_at: None,
    };

    state
        .db
        .upsert_oauth_pkce_state(&pkce)
        .map_err(|e| e.to_string())?;

    Ok(OAuthLoginState {
        profile_id: request.profile_id,
        state: request.state,
        redirect_uri: request.redirect_uri,
        expires_at: request.expires_at,
    })
}

#[tauri::command]
pub fn complete_oauth_login(
    state: State<'_, AppState>,
    request: CompleteOAuthLoginRequest,
) -> Result<OAuthLoginResult, String> {
    let consumed_at = now_ts();
    let Some(pkce) = state
        .db
        .consume_oauth_pkce_state(&request.state, consumed_at)
        .map_err(|e| e.to_string())?
    else {
        return Err("OAuth state is invalid, expired, or already consumed".to_string());
    };

    let profile_id = pkce
        .profile_id
        .ok_or_else(|| "OAuth state missing profile binding".to_string())?;

    let profile = state
        .oauth_service
        .get_profile(&profile_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("OAuth profile not found: {profile_id}"))?;

    let provider_kind = profile.provider_kind;
    let existing = state
        .oauth_service
        .list_accounts(&profile_id)
        .map_err(|e| e.to_string())?
        .into_iter()
        .find(|a| a.account_id == request.account_id);

    let account = OAuthAccount {
        id: existing
            .as_ref()
            .map(|a| a.id.clone())
            .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
        profile_id: profile_id.clone(),
        account_id: request.account_id.clone(),
        email: request.email,
        access_token_ref: request.access_token_ref.clone(),
        refresh_token_ref: request.refresh_token_ref.clone(),
        expires_at: request.expires_at,
        status: OAuthAccountStatus::Active,
        health_score: existing.as_ref().map(|a| a.health_score).unwrap_or(1.0),
        cooldown_until: None,
        last_error: None,
        last_used_at: Some(consumed_at),
        created_at: existing
            .as_ref()
            .map(|a| a.created_at)
            .unwrap_or(consumed_at),
        updated_at: consumed_at,
    };

    state
        .oauth_service
        .save_account(&account)
        .map_err(|e| e.to_string())?;

    if let Some(access_ref) = &request.access_token_ref {
        let secret = crate::database::OAuthSecretRef {
            id: access_ref.clone(),
            account_id: Some(account.id.clone()),
            secret_kind: "access_token".to_string(),
            provider_kind: provider_kind.clone(),
            cipher_text: String::new(),
            created_at: consumed_at,
            updated_at: consumed_at,
        };
        state
            .db
            .upsert_oauth_secret_ref(&secret)
            .map_err(|e| e.to_string())?;
    }

    if let Some(refresh_ref) = &request.refresh_token_ref {
        let secret = crate::database::OAuthSecretRef {
            id: refresh_ref.clone(),
            account_id: Some(account.id.clone()),
            secret_kind: "refresh_token".to_string(),
            provider_kind,
            cipher_text: String::new(),
            created_at: consumed_at,
            updated_at: consumed_at,
        };
        state
            .db
            .upsert_oauth_secret_ref(&secret)
            .map_err(|e| e.to_string())?;
    }

    Ok(OAuthLoginResult {
        profile_id,
        account_id: request.account_id,
        consumed_at,
    })
}

#[tauri::command]
pub fn list_oauth_accounts(state: State<'_, AppState>) -> Result<Vec<OAuthProfileView>, String> {
    let profiles = state
        .oauth_service
        .list_profiles()
        .map_err(|e| e.to_string())?;

    let mut result = Vec::with_capacity(profiles.len());
    for profile in profiles {
        let accounts = state
            .oauth_service
            .list_accounts(&profile.id)
            .map_err(|e| e.to_string())?;
        result.push(profile_to_view(profile, accounts));
    }

    Ok(result)
}

#[tauri::command]
pub fn select_oauth_account(
    state: State<'_, AppState>,
    request: SelectOAuthAccountRequest,
) -> Result<OAuthBindingView, String> {
    let app_type = request.app.parse::<AppType>().map_err(|e| e.to_string())?;
    if matches!(app_type, AppType::OpenCode | AppType::OpenClaw) {
        return Err("OAuth binding is only supported for claude/codex/gemini".to_string());
    }

    let mode = mode_from_request(request.mode)?;

    let profile = state
        .oauth_service
        .get_profile(&request.profile_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("OAuth profile not found: {}", request.profile_id))?;

    if !profile.enabled {
        return Err(format!("OAuth profile is disabled: {}", profile.id));
    }

    let account_id = match mode {
        OAuthSelectionMode::Profile => None,
        OAuthSelectionMode::Account => {
            let Some(req_account_id) = request.account_id.clone() else {
                return Err("accountId is required when mode=account".to_string());
            };

            let accounts = state
                .oauth_service
                .list_accounts(&request.profile_id)
                .map_err(|e| e.to_string())?;
            let exists = accounts.iter().any(|a| a.id == req_account_id);
            if !exists {
                return Err(format!("OAuth account not found: {req_account_id}"));
            }
            Some(req_account_id)
        }
    };

    let now = now_ts();
    let binding = ProviderAuthBinding {
        provider_id: request.provider_id.clone(),
        app_type: app_type.as_str().to_string(),
        profile_id: request.profile_id.clone(),
        account_id: account_id.clone(),
        mode: mode.clone(),
        created_at: now,
        updated_at: now,
    };

    state
        .oauth_service
        .save_binding(&binding)
        .map_err(|e| e.to_string())?;

    if let Some(mut provider) = state
        .db
        .get_provider_by_id(&request.provider_id, app_type.as_str())
        .map_err(|e| e.to_string())?
    {
        let mut meta = provider.meta.take().unwrap_or_default();
        meta.auth_mode = Some(ProviderAuthMode::OAuth);
        meta.auth_profile_id = Some(request.profile_id.clone());
        meta.supplier_provider = Some(profile.provider_kind.as_str().to_string());
        provider.meta = Some(meta);
        state
            .db
            .save_provider(app_type.as_str(), &provider)
            .map_err(|e| e.to_string())?;
    }

    Ok(OAuthBindingView {
        provider_id: request.provider_id,
        app: app_type.as_str().to_string(),
        profile_id: request.profile_id,
        account_id,
        mode: mode.as_str().to_string(),
    })
}

#[tauri::command]
pub fn disconnect_oauth_account(
    state: State<'_, AppState>,
    request: DisconnectOAuthAccountRequest,
) -> Result<bool, String> {
    let account = state
        .oauth_service
        .get_account(&request.account_id)
        .map_err(|e| e.to_string())?
        .ok_or_else(|| format!("OAuth account not found: {}", request.account_id))?;

    if account.profile_id != request.profile_id {
        return Err("OAuth account/profile mismatch".to_string());
    }

    let profiles = state
        .oauth_service
        .list_profiles()
        .map_err(|e| e.to_string())?;
    let profile = profiles
        .into_iter()
        .find(|p| p.id == request.profile_id)
        .ok_or_else(|| format!("OAuth profile not found: {}", request.profile_id))?;

    let now = now_ts();
    let updated = OAuthAccount {
        status: OAuthAccountStatus::Disabled,
        updated_at: now,
        ..account
    };

    state
        .oauth_service
        .save_account(&updated)
        .map_err(|e| e.to_string())?;

    if let Some(access_ref) = &updated.access_token_ref {
        state
            .db
            .delete_oauth_secret_ref(access_ref)
            .map_err(|e| e.to_string())?;
    }
    if let Some(refresh_ref) = &updated.refresh_token_ref {
        state
            .db
            .delete_oauth_secret_ref(refresh_ref)
            .map_err(|e| e.to_string())?;
    }

    let _ = profile;
    Ok(true)
}

#[tauri::command]
pub fn create_oauth_profile(
    state: State<'_, AppState>,
    provider_kind: String,
    name: String,
) -> Result<OAuthProfileView, String> {
    let kind = provider_kind
        .parse::<OAuthProviderKind>()
        .map_err(|e| e.to_string())?;
    let now = now_ts();
    let profile = OAuthProfile {
        id: uuid::Uuid::new_v4().to_string(),
        provider_kind: kind,
        name,
        auth_url: None,
        token_url: None,
        client_id: None,
        client_secret_ref: None,
        scopes: vec![],
        strategy: "round_robin".to_string(),
        refresh_lead_seconds: 300,
        enabled: true,
        created_at: now,
        updated_at: now,
    };

    state
        .oauth_service
        .save_profile(&profile)
        .map_err(|e| e.to_string())?;

    Ok(profile_to_view(profile, vec![]))
}
