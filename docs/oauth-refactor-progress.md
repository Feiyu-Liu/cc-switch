# 内置 OAuth 账号池重构任务与进度

> 更新时间：2026-03-05
>
> 范围：将外部 CLIProxyAPI 的核心能力逐步内置到 cc-switch，支持 Claude/Codex/Gemini 统一供应商与 OAuth 绑定。

## 1. 重构目标

- 去掉对外部独立 CLIProxyAPI 进程的强依赖。
- 在 cc-switch 内实现 OAuth 账号池能力（登录、绑定、调度、刷新）。
- 通过 Universal Provider 将 OAuth 绑定配置同步到多应用。
- 保持现有 API Key 路径可用（兼容回退）。

## 2. 任务总览

- [x] **数据层改造（Schema + DAO）**
  - SQLite schema 升级到 `v6`。
  - 新增 OAuth 相关表与 DAO 接口。
- [x] **服务层接入（OAuthService + AppState）**
  - 新增 `services/oauth.rs`。
  - 在 `AppState` / `ProxyState` 注入 `oauth_service`。
- [x] **代理转发链路接缝（forwarder）**
  - 转发时优先走 `oauth_service.resolve_auth(...)`。
  - 未命中 OAuth 时回退既有 `adapter.extract_auth(...)`。
- [x] **命令与前端 API/Query 接入**
  - 已接入 `start/complete/list/select/disconnect/create` OAuth 命令链路。
  - 前端 API、mutations、queries 已对齐。
- [x] **Universal Provider OAuth 元数据扩展**
  - 增加 `authMode` / `authProfileId` / `supplierProvider`。
  - Universal → 子应用 Provider 映射已支持 OAuth 元数据透传。
- [ ] **账号池真实调度与自动刷新（MVP 后续）**
  - 当前 `resolve_auth` 仍为占位回退实现。
- [ ] **协议桥接补齐与 E2E 场景验证**
  - 需继续补充复杂协议桥接与端到端回归。

## 3. 本轮关键进展

1. 修复 `universalProvidersApi.setOAuthConfig/clearOAuthConfig` 的调用错误：
   - 从不存在的 `getById` 改为已存在的 `get`。
2. 修复 Universal OAuth supplier 作用域逻辑：
   - 仅当 `supplierProvider == 当前 app` 时注入 OAuth 元数据。
   - 避免错误地跨应用注入（尤其 Codex 默认路径）。
3. 补充/通过相关测试：
   - `provider_meta_serializes_oauth_binding_fields`
   - `universal_oauth_meta_defaults_supplier_to_codex`
   - `universal_oauth_meta_only_applies_to_supplier_app`
   - `universal_oauth_meta_with_codex_supplier_only_applies_to_codex`
4. 修复测试编译断点：
   - `proxy/response_processor.rs` 的测试 `ProxyState` 初始化补充 `oauth_service` 字段。

## 4. 当前验证结果

- ✅ `pnpm typecheck` 通过
- ✅ `pnpm format:check` 通过（已格式化相关文件）
- ✅ `pnpm test:unit` 通过（23 files / 164 tests）
- ✅ `cargo test` 通过（Rust 单测与集成测试通过）
- ⚠️ `pnpm build` 最终签名阶段失败：
  - 原因：缺少 `TAURI_SIGNING_PRIVATE_KEY`（环境配置问题，非代码逻辑错误）
  - 说明：构建与打包流程本身已完成到签名前步骤

## 5. 主要改动范围（关键文件）

### 后端（Rust / Tauri）

- `src-tauri/src/commands/oauth.rs`
- `src-tauri/src/commands/mod.rs`
- `src-tauri/src/lib.rs`
- `src-tauri/src/services/oauth.rs`
- `src-tauri/src/store.rs`
- `src-tauri/src/proxy/server.rs`
- `src-tauri/src/proxy/forwarder.rs`
- `src-tauri/src/proxy/response_processor.rs`
- `src-tauri/src/provider.rs`
- `src-tauri/src/database/schema.rs`
- `src-tauri/src/database/mod.rs`
- `src-tauri/src/database/dao/oauth.rs`

### 前端（React / TS）

- `src/lib/api/providers.ts`
- `src/lib/api/index.ts`
- `src/lib/query/queries.ts`
- `src/lib/query/mutations.ts`
- `src/types.ts`
- `src/config/universalProviderPresets.ts`
- `src/components/universal/UniversalProviderFormModal.tsx`
- `src/components/universal/UniversalProviderPanel.tsx`
- `src/components/universal/UniversalProviderCard.tsx`

## 6. 待办与下一步

1. 在 `OAuthService.resolve_auth` 落地真实账号选择逻辑（profile/account 模式、健康分、冷却跳过）。
2. 增加 token 刷新策略（过期前刷新、失败退避、并发防抖）。
3. 完成 Codex 主链路外的桥接回归（Claude/Gemini 重点场景）。
4. 补充 E2E 验证脚本：
   - OAuth 登录 → 绑定 → sync universal → 三应用请求验证 → 过期刷新验证。
5. 处理发布环境签名配置（`TAURI_SIGNING_PRIVATE_KEY`），恢复完整 release build 校验。
