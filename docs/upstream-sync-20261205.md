# 2026-12-05 上游同步记录

## 来源与范围

- 以远程 `origin/switchplus-personal` 的 `62405316884ed5910b429600275e70f6d1f0a7e5` 为基础，保留 12 月 3 日在 Windows 上完成的同步、V9 失败输出清理、测试兼容与维护记录。
- 在独立分支 `codex/sync-upstream-20261205` 使用普通 Git merge 完整合入上游 `519440492cfaafa1374a326f901f8f7887a191aa`，相较已合入的 `33c4b65e` 增加 29 个提交，保留共同历史。
- 上次中断的 `codex/sync-upstream-20261202` 未提交合并已保存补丁后撤销；从远程已完成的更完整基线继续，避免重复合入旧工作。
- 产品仍为 **1.0.2**，数据库仍为 **schema 31**，SQLite 引擎仍为 3.45.0；本轮数据库变更主要为模型价格种子和修复规则，没有新增 schema 版本。

## 合入内容

- Qoder 改用通用供应商卡片，支持分版本添加、移除、默认模型与官方账号；托盘和列表跟随版本及配置目录切换。
- 设置补齐各应用的自定义配置目录，并同步到 MCP、Skills、会话、终端和账号路径。
- 代理兼容带 SSE 响应头的 JSON Responses 正文；读取 Copilot 的 `reasoning_text`；原生 Responses 的 Gemini 模型移除不支持的托管搜索。
- GPT-6.2 的 Anthropic → Responses 转换使用 developer 前缀并推导稳定缓存键，保留显式缓存键、特殊上游和链式请求例外。
- 修复手动额度模式下 DeepSeek / Kimi 仍联网、Antigravity 切号后的供应商同步，更新 MiniMax-M4 等预设及计价；纳入教程、Linux 渲染与托盘、终端和会话修复。
- 同步 Cargo 依赖与锁文件：新增 dunce，纳入 rustls / webpki / quinn 更新。前端依赖锁文件保持原样。上游 .node-version 更新到 22.23.4，本机验证使用已安装的 Node 22.22.1。

## SwitchPlus 适配

- 保留 SwitchPlus、chow、`com.chow.switchplus`、`switchplus`、`.switchplus`、默认端口 15731、安装注册表及 MSI UpgradeCode、图标、配置所有权保护。
- 网站检测仍是每家独立开关、每 10 分钟、5 秒总超时且不重试；供应商卡片和托盘状态点保留。
- 保留 V9 常开、整轮缓冲、失败输出清理、重试及跨协议文字摘要压缩；扩展实际本机 HTTP 组合用例，覆盖 `reasoning_text` 只有推理时的失败及截断。
- 不恢复应用自身更新插件和入口；保留 CLI 工具管理。Linux 安装配置同时保留 SwitchPlus desktop 模板及上游 OpenSSL 依赖。
- 修正新增配置目录逻辑中的 `.cc-switch` 默认值、新增测试中的旧 `CC_SWITCH_TEST_HOME` 变量和隔离目录辅助工具接口；Copilot 启动测试使用串行隔离配置，消除与目录覆盖测试的竞态。
- 数据库兼容页继续允许选择、复制错误与路径，适配上游默认禁止选择文本的行为。

## 验证

使用 macOS ARM64、本机 Rust 1.95、pnpm 10.12.3，测试设置独立 HOME、SWITCHPLUS_TEST_HOME、AppData 和临时数据库。没有使用运行中软件的数据库或客户端配置，也没有运行真实钥匙串/付费 API 的忽略测试。

- 锁定依赖安装、TypeScript 类型、Knip、前端生产编译通过；资源块超过 500 kB 的原有构建提示仍存在。
- 前端累计 38 个不同测试文件、763 项用例通过。覆盖目录设置、Qoder、托盘和网站状态、教程、额度、数据库兼容、品牌、CI 与应用集成。数据库兼容单项在样式适配后复测通过，未重复计数。
- 后端库首轮 5,503 项中 5,488 通过、13 项按原有标记忽略，2 项测试隔离失败；修正测试目录变量与并发配置共享后，受影响模块 440 项通过、3 项忽略，其余已通过结果复用。合计覆盖全部 5,490 项非忽略库用例，包含数据库迁移/导入导出、代理/V9/压缩及网站检测。
- 后端集成 243 项、macOS 身份及历史数据库升级 3 项通过。升级测试覆盖两个历史文件名及 schema 27 / 29 / 30 → 31、原端口和网站设置保留。
- macOS 全目标 Clippy（`--all-targets -- -D warnings`）通过。
- Rust 库和集成测试目标原生编译通过；Rust 格式与修改过的前端冲突文件格式通过。macOS / Windows / Linux 构建身份配置检查通过。

仅完成本地源码合并与提交；未推送、升级产品版本、生成安装包或安装。Windows / Linux 本机编译安装、真实账号/供应商调用和真实云同步未验证。

本机精确命令、完整日志及前次未提交补丁保存在 `/var/folders/k5/3vvl0z7d40qfq_4j8396v7gh0000gn/T/switchplus-merge-20261205-i54idotb/`；日志目录指针为 `/tmp/switchplus-sync-20261205-testdir`。
