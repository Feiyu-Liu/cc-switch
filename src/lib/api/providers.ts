import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  Provider,
  ProviderAuthMode,
  UniversalProvider,
  UniversalProvidersMap,
} from "@/types";
import type { AppId } from "./types";

export interface ProviderSortUpdate {
  id: string;
  sortIndex: number;
}

export interface ProviderSwitchEvent {
  appType: AppId;
  providerId: string;
}

export interface SwitchResult {
  warnings: string[];
}

export type OAuthBindableAppId = Extract<AppId, "claude" | "codex" | "gemini">;

export interface StartOAuthLoginRequest {
  profileId: string;
  state: string;
  codeVerifier: string;
  redirectUri: string;
  expiresAt: number;
}

export interface OAuthLoginState {
  profileId: string;
  state: string;
  redirectUri: string;
  expiresAt: number;
}

export interface CompleteOAuthLoginRequest {
  state: string;
  accountId: string;
  email?: string;
  accessTokenRef?: string;
  refreshTokenRef?: string;
  expiresAt?: number;
}

export interface OAuthLoginResult {
  profileId: string;
  accountId: string;
  consumedAt: number;
}

export type OAuthSelectionMode = "profile" | "account";

export interface SelectOAuthAccountRequest {
  app: OAuthBindableAppId;
  providerId: string;
  profileId: string;
  accountId?: string;
  mode?: OAuthSelectionMode;
}

export interface DisconnectOAuthAccountRequest {
  profileId: string;
  accountId: string;
}

export interface OAuthAccountView {
  id: string;
  accountId: string;
  email?: string;
  status: string;
  expiresAt?: number;
  cooldownUntil?: number;
  healthScore: number;
  lastError?: string;
}

export interface OAuthProfileView {
  id: string;
  providerKind: string;
  name: string;
  strategy: string;
  enabled: boolean;
  refreshLeadSeconds: number;
  accounts: OAuthAccountView[];
}

export interface OAuthBindingView {
  providerId: string;
  app: string;
  profileId: string;
  accountId?: string;
  mode: OAuthSelectionMode;
}

export interface UniversalProviderOAuthConfig {
  authMode: ProviderAuthMode;
  authProfileId?: string;
  supplierProvider?: string;
}

export const providersApi = {
  async getAll(appId: AppId): Promise<Record<string, Provider>> {
    return await invoke("get_providers", { app: appId });
  },

  async getCurrent(appId: AppId): Promise<string> {
    return await invoke("get_current_provider", { app: appId });
  },

  async add(provider: Provider, appId: AppId): Promise<boolean> {
    return await invoke("add_provider", { provider, app: appId });
  },

  async update(provider: Provider, appId: AppId): Promise<boolean> {
    return await invoke("update_provider", { provider, app: appId });
  },

  async delete(id: string, appId: AppId): Promise<boolean> {
    return await invoke("delete_provider", { id, app: appId });
  },

  /**
   * Remove provider from live config only (for additive mode apps like OpenCode)
   * Does NOT delete from database - provider remains in the list
   */
  async removeFromLiveConfig(id: string, appId: AppId): Promise<boolean> {
    return await invoke("remove_provider_from_live_config", { id, app: appId });
  },

  async switch(id: string, appId: AppId): Promise<SwitchResult> {
    return await invoke("switch_provider", { id, app: appId });
  },

  async importDefault(appId: AppId): Promise<boolean> {
    return await invoke("import_default_config", { app: appId });
  },

  async updateTrayMenu(): Promise<boolean> {
    return await invoke("update_tray_menu");
  },

  async updateSortOrder(
    updates: ProviderSortUpdate[],
    appId: AppId,
  ): Promise<boolean> {
    return await invoke("update_providers_sort_order", { updates, app: appId });
  },

  async onSwitched(
    handler: (event: ProviderSwitchEvent) => void,
  ): Promise<UnlistenFn> {
    return await listen("provider-switched", (event) => {
      const payload = event.payload as ProviderSwitchEvent;
      handler(payload);
    });
  },

  /**
   * 打开指定提供商的终端
   * 任何提供商都可以打开终端，不受是否为当前激活提供商的限制
   * 终端会使用该提供商特定的 API 配置，不影响全局设置
   */
  async openTerminal(providerId: string, appId: AppId): Promise<boolean> {
    return await invoke("open_provider_terminal", { providerId, app: appId });
  },

  /**
   * 从 OpenCode live 配置导入供应商到数据库
   * OpenCode 特有功能：由于累加模式，用户可能已在 opencode.json 中配置供应商
   */
  async importOpenCodeFromLive(): Promise<number> {
    return await invoke("import_opencode_providers_from_live");
  },

  /**
   * 获取 OpenCode live 配置中的供应商 ID 列表
   * 用于前端判断供应商是否已添加到 opencode.json
   */
  async getOpenCodeLiveProviderIds(): Promise<string[]> {
    return await invoke("get_opencode_live_provider_ids");
  },

  /**
   * 获取 OpenClaw live 配置中的供应商 ID 列表
   * 用于前端判断供应商是否已添加到 openclaw.json
   */
  async getOpenClawLiveProviderIds(): Promise<string[]> {
    return await invoke("get_openclaw_live_provider_ids");
  },

  /**
   * 从 OpenClaw live 配置导入供应商到数据库
   * OpenClaw 特有功能：由于累加模式，用户可能已在 openclaw.json 中配置供应商
   */
  async importOpenClawFromLive(): Promise<number> {
    return await invoke("import_openclaw_providers_from_live");
  },
};

// ============================================================================
// 统一供应商（Universal Provider）API
// ============================================================================

export const oauthApi = {
  async startLogin(request: StartOAuthLoginRequest): Promise<OAuthLoginState> {
    return await invoke("start_oauth_login", { request });
  },

  async completeLogin(
    request: CompleteOAuthLoginRequest,
  ): Promise<OAuthLoginResult> {
    return await invoke("complete_oauth_login", { request });
  },

  async listAccounts(): Promise<OAuthProfileView[]> {
    return await invoke("list_oauth_accounts");
  },

  async selectAccount(
    request: SelectOAuthAccountRequest,
  ): Promise<OAuthBindingView> {
    return await invoke("select_oauth_account", { request });
  },

  async disconnectAccount(
    request: DisconnectOAuthAccountRequest,
  ): Promise<boolean> {
    return await invoke("disconnect_oauth_account", { request });
  },

  async createProfile(
    providerKind: string,
    name: string,
  ): Promise<OAuthProfileView> {
    return await invoke("create_oauth_profile", { providerKind, name });
  },
};

export const universalProvidersApi = {
  async setOAuthConfig(
    id: string,
    config: UniversalProviderOAuthConfig,
  ): Promise<boolean> {
    const provider = await universalProvidersApi.get(id);
    if (!provider) {
      throw new Error(`Universal provider not found: ${id}`);
    }

    await universalProvidersApi.upsert({
      ...provider,
      authMode: config.authMode,
      authProfileId: config.authProfileId,
      supplierProvider: config.supplierProvider,
    });

    return true;
  },

  async clearOAuthConfig(id: string): Promise<boolean> {
    const provider = await universalProvidersApi.get(id);
    if (!provider) {
      throw new Error(`Universal provider not found: ${id}`);
    }

    await universalProvidersApi.upsert({
      ...provider,
      authMode: "api_key",
      authProfileId: undefined,
      supplierProvider: undefined,
    });

    return true;
  },
  /**
   * 获取所有统一供应商
   */
  async getAll(): Promise<UniversalProvidersMap> {
    return await invoke("get_universal_providers");
  },

  /**
   * 获取单个统一供应商
   */
  async get(id: string): Promise<UniversalProvider | null> {
    return await invoke("get_universal_provider", { id });
  },

  /**
   * 添加或更新统一供应商
   */
  async upsert(provider: UniversalProvider): Promise<boolean> {
    return await invoke("upsert_universal_provider", { provider });
  },

  /**
   * 删除统一供应商
   */
  async delete(id: string): Promise<boolean> {
    return await invoke("delete_universal_provider", { id });
  },

  /**
   * 手动同步统一供应商到各应用
   */
  async sync(id: string): Promise<boolean> {
    return await invoke("sync_universal_provider", { id });
  },
};
