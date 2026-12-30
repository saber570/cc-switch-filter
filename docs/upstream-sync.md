# 合并上游更新

本分支现在以 **SwitchPlus** 个人版构建，身份与目录隔离说明见 [SwitchPlus](switchplus.md)。

此 fork 是 `saber570/cc-switch-filter`，直接上游是
[`farion1231/cc-switch`](https://github.com/farion1231/cc-switch)，两者默认分支均为 `main`。
过滤功能可以与上游更新一起保留；同一位置的修改可能需要人工解决冲突。

## 当前维护方向（2026-11-16 用户确认）

**默认完整合并上游，再保留 SwitchPlus 定制层。** 不再把“只挑几项安全修复”当作常规同步策略。
上次遗漏的是数据库 schema 版本及完整应用支持，不是 SQLite 引擎版本；后续必须一起核对：

1. 上游迁移链、`SCHEMA_VERSION`、实际 `PRAGMA user_version`、旧库迁移与未来版本拒绝逻辑。
2. AppType / 前后端数据结构、MCP/Skills 开关、DAO、备份导入导出和新增应用页面。
3. Cargo / pnpm 依赖及锁文件、相关测试；已有移植补丁与测试去重。
4. 请求转换、流响应、重试与 V9 的组合行为，不因本地有过滤逻辑就整块跳过上游修复。

明确保留的定制：SwitchPlus 名称/图标/标识/数据目录、安装路径及覆盖安装兼容、配置所有权保护、
V9 始终启用及压缩兼容、禁用应用自身更新。隐私脱敏是上游独立功能，沿用上游默认设置，不等同于 V9。
许可证、原作者版权、真实来源链接和必要的历史协议标记保留。
作者和显示发布者统一为 `chow`；2026-11-20 改用应用标识 `com.chow.switchplus`、
安装注册表 `Software\chow\SwitchPlus`，MSI UpgradeCode 固定为 `e2d7a916-1ba3-4b5c-99c7-4a0606ba07b0`。
用户选择旧身份安装先备份、卸载，再重装；NSIS 检测缺少新身份标记的旧安装时停止并提示卸载。
保留 `.switchplus` 数据目录和 SQL 恢复能力，新身份的后续版本支持覆盖安装，不能随上游重置。
具体执行约束见根目录 [AGENTS.md](../AGENTS.md)。

**普通合并不升级版本、不打包。只有用户明确要求升级版本号并打包时才执行。**
2026-12-08 按要求升为 1.0.3，后续普通同步保持该版本；上游 4.x 版本仅用于说明来源。

本轮完整合入上游 `26d6ac196b409287f0d5f15e9845e997b99ffd8c`（4.0.65 及后续提交），
相对 `deb12b5c` 新增 451 个提交。SwitchPlus 保持 **1.0.3**，数据库 schema 31 → 32。

- MCP 和 Skills 同步新增 Step Code 开关。用两种数据库文件名分别验证 schema 27、29、30、31 升级，检查已有端口、网站检测和供应商数据。
- 保留第三方 Codex 的 V9 过滤、重试和文字摘要；第三方独立加密压缩入口保持 409。上游新增的 Gemini 适配、计费和切换模型时的压缩改投分别测试。
- 统一会话从 `openai` 迁往更长的 `switchplus` 时，普通 JSONL 先备份并核对内容，再在原文件写回，保留已打开的追加句柄。还原后再次迁移复用预留空间。
- Windows 遇到短暂文件占用时有限重试原子替换。应用自身更新保持关闭，保留 CLI 工具更新。

2026-12-11 完整合入上游 `deb12b5c61ff2117f97dd0325ebcefa824063240`（4.0.52 及后续提交），
相较上次新增 61 个提交。产品版本为 **1.0.3**，数据库为 schema 31。
合入内容、兼容处理和验证见 [2026-12-11 同步记录](upstream-sync-20261211.md)。

2026-12-08 完整合入上游 `9e598900b54050701c60b485979c17e43e2a7c2f`（4.0.50 及后续提交），
相较上次新增 59 个提交。按用户要求将产品升级为 **1.0.3** 并打包安装，数据库保持 schema 31。
同步、适配和验证见 [2026-12-08 同步记录](upstream-sync-20261208.md)。

2026-12-05 在远程个人分支 `624053168` 基础上完整合入上游
`519440492cfaafa1374a326f901f8f7887a191aa`（4.0.48 及后续提交），新增 29 个上游提交。
产品保持 1.0.2、数据库 schema 31；合并和验证见 [2026-12-05 同步记录](upstream-sync-20261205.md)。

2026-12-03 完整同步到上游 `33c4b65e61d4a5999a299d86ddfe7f84d2387b02`（4.0.47 及后续提交），
从前一轮基线增加 50 个上游提交。产品保持 1.0.2，数据库 schema 从 30 升到 31，SQLite 仍为 3.45.0。
纳入 Qoder CLI 国内/国际版、引导教程、托盘扩展及 Codex/Claude/Antigravity 修复；
本轮适配和定向验证见 [2026-12-03 同步记录](upstream-sync-20261203.md)。

2026-12-01 完整同步到上游 `64c9fb44ada69bc932381a09f0e4403af86a3f85`（4.0.46 及后续提交），
从前一轮基线增加 45 个上游提交。产品保持 1.0.2，数据库 schema 从 29 升到 30，SQLite 仍为 3.45.0。
本轮功能、定制适配和验证见 [2026-12-01 同步记录](upstream-sync-20261201.md)。

2026-11-30 完整同步到上游 `f625bd493df343dd0e8cd50445223ce4333361e4`（4.0.45 及后续提交），
从前一轮基线增加 27 个上游提交。产品保持 1.0.2，数据库保持 schema 29，内置 SQLite 为 3.45.0。
本轮功能、定制适配和验证见 [2026-11-30 同步记录](upstream-sync-20261130.md)。

2026-11-29 的上游基线为 `cc325d987d598ff9ac16faf44e859ded4083c952`
（4.0.44 后续提交），在 2026-11-23 的 `721ca8e08c5233f41e9a79cc367d581ac1ec4bcd`
（4.0.40）基础上增加 126 个提交。源码版本保持 1.0.2，数据库 schema 从 27 升至 29，
完整纳入 CodeBuddy、ZCode 及其迁移、读写、导入导出、界面和测试。
保留网站可用性检测：每家独立开关、每 10 分钟、总超时 5 秒且不重试。
验证与合并范围见 [本轮同步记录](upstream-sync-20261129.md)。合并阶段仅完成本地源码同步；
同日随后按用户要求生成并安装 Mac ARM64 包，版本仍为 1.0.2，实际迁移及启动检查通过。
安装包源码为 `c5331d5c292dbcb9b13c41644eff98614ebfb4ab`，打包及安装记录见本轮同步记录末尾。
[2026-11-23 同步记录](upstream-sync-20261123.md)、
[2026-11-20 同步记录](upstream-sync-20261120.md) 和
[2026-11-16 同步记录](upstream-sync-20261116.md) 保留为历史参考。

## 历史记录（不再作为默认同步策略）

## 2026-11-13：1.0.0 选择合入

本轮保留 `8656ebd`（上游 4.0.28）为全量基线，选择合入以下修复，提交附有 `cherry picked from` 来源：

- Codex 请求兼容：`72e826e`、`a6200c1`、`08ec82a`、`74f0d41`。
- Windows/WSL 模型目录：`5c46226`；用量扫描与旧会话补记：`4376e5d`、`457f898`。
- 窗口/托盘：`5628bb1`、`479e632`、`063c22d`。
- 编辑页性能：`d0e47b2`；请求状态码筛选：`72fe4ed`。

不等同于完整升级到上游 4.0.31。隐私脱敏、新应用和新语言暂未引入，数据库保持 schema 24。
后续评估先用 `git log --cherry-pick` 或 `git cherry` 检查已移植提交，避免重复引入。
个人版从 1.0.0 独立编号，不同步上游版本号。NSIS 模板基于 Tauri CLI 2.12.4，
后续升级构建工具时需对比模板变化，保留版本迁移、当前用户 MSI 检测和安装路径恢复逻辑；
可用 `powershell -ExecutionPolicy Bypass -File scripts/test-installer-version.ps1` 验证真实 NSIS 版本判断。

## 2026-11-15：1.0.1 数据库备份兼容

补入上游 schema 25（Copilot CLI 开关）和 schema 26（WorkBuddy 开关及早期开发库补列）的数据库迁移。
数据库支持提升到 schema 26，MCP/Skills 保存时保留尚未在本版界面中开放的应用开关。
这是数据库兼容修复，不代表已全量升级到上游 4.0.31，也不代表已引入 Copilot CLI、WorkBuddy 应用管理功能。

## 首次准备

合并更新前，先检查并提交需要保留的本地改动，确保工作区干净。
源码压缩包不含 `.git`，持续维护应使用 Git 克隆的仓库，并将修改纳入提交。

本仓库 Git 提交署名使用 `6chow6 <6chow6@6chow6.com>`，软件显示作者仍为 `chow`。
换电脑或重新克隆后，在本仓库目录执行以下配置；只影响当前仓库，不改动全局身份或历史提交：

```sh
git config --local user.name 6chow6
git config --local user.email 6chow6@6chow6.com
git var GIT_AUTHOR_IDENT
git var GIT_COMMITTER_IDENT
```

先检查是否为浅克隆。必要时补齐历史后再判断共同祖先，不能使用
`--allow-unrelated-histories` 绕过共同历史检查。

```sh
# 已有同名 upstream 时，先用 git remote -v 核对地址，无需重复添加。
git remote add upstream https://github.com/farion1231/cc-switch.git
# 仅当 git rev-parse --is-shallow-repository 输出 true 时执行：
git fetch --unshallow origin
git fetch upstream
```

## 每次同步

在单独的同步分支上合并和验证，保留 fork 的功能提交及合并历史：

```sh
git switch switchplus-personal
git pull --ff-only origin switchplus-personal
git fetch upstream
git switch -c sync/upstream-YYYYMMDD
git merge upstream/main
```

如有冲突，结合两边行为处理并提交合并；重点检查供应商元数据、供应商编辑表单、
代理处理入口、重试头传递及摘要压缩适配，以及 `identity.rs`、`brand.ts`、Tauri 应用标识、
默认端口与更新禁用设置。不要用强制重置到 upstream 的方式同步，
那样会移除 fork 的功能提交。

过滤逻辑和测试集中在 `src-tauri/src/proxy/codex_v9_*`；压缩复用
`providers/codex_compaction.rs` 的识别、解码和协议转换，避免维护另一套摘要实现。

```sh
corepack pnpm install --frozen-lockfile
corepack pnpm typecheck
corepack pnpm vitest run tests/components/CodexFormFields.test.tsx tests/components/ProviderForm.codexCopilot.test.tsx tests/components/DatabaseCompatibility.test.tsx
cargo test --manifest-path src-tauri/Cargo.toml --locked --lib proxy::
corepack pnpm build:check
corepack pnpm build:renderer
```

验证通过后，将同步分支合并回 fork 的 `switchplus-personal`（也可在自己的 fork 提 PR），本次只完成源码同步。安装包必须等待用户明确要求升级版本号并打包。
GitHub 的 Sync fork 能处理无冲突的代码同步，但不会代替这些兼容测试。
本地构建配置关闭官方更新源，避免已安装的定制版本被不含过滤功能的官方二进制覆盖。
