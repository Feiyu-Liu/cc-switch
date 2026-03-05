use crate::database::Database;
use crate::services::{OAuthService, ProxyService};
use std::sync::Arc;

/// 全局应用状态
pub struct AppState {
    pub db: Arc<Database>,
    pub proxy_service: ProxyService,
    pub oauth_service: OAuthService,
}

impl AppState {
    /// 创建新的应用状态
    pub fn new(db: Arc<Database>) -> Self {
        let oauth_service = OAuthService::new(db.clone());
        let proxy_service = ProxyService::new(db.clone(), oauth_service.clone());

        Self {
            db,
            proxy_service,
            oauth_service,
        }
    }
}
