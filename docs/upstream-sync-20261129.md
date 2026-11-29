# 2026-11-29 完整同步上游

## 来源与范围

- 合并前个人分支：`e8c60436b14e41e4abf01f34f9ef3cd03af2c473`。
- 原上游基线：`721ca8e08c5233f41e9a79cc367d581ac1ec4bcd`（4.0.40）。
- 本轮上游：`cc325d987d598ff9ac16faf44e859ded4083c952`（4.0.44 及其后续 29 个提交）。
- 完整纳入 126 个上游提交；两次上游基线之间实际差异为 515 个文件、增加 52,203 行、删除 15,473 行。
- 在独立 worktree 的 `codex/upstream-20261129` 上以 Git merge 合并，保留两侧祖先关系；通过检查后快进本地 `switchplus-personal`。
- 产品版本保持 1.0.2，数据库 schema 从 27 升至 29。合并阶段不推送、不打包、不安装、不启动应用；同日后续打包和安装见末尾记录。

## 合入内容与定制适配

- 路由版本检查防止旧请求的故障转移结果覆盖用户刚刚手动切换的供应商；保留 V9 外层重试的请求快照和过滤后历史。
- 合入全局代理配置原子切换、连接复用、Copilot Auto、Codex/Gemini/Anthropic 工具调用与 SSE 修复。
- CodeBuddy、ZCode 的应用类型、账号/供应商、MCP/Skills、数据库迁移、导入导出和界面完整合入。
- 合入额度自动查询控制、供应商卡片缓存隔离、会话和用量修复、侧栏动画、按需加载语言。
- Antigravity 账号按上游改用原生 agy 登录及 `/usage`；移除旧的直接 OAuth/额度网络模块，账号副本仍位于 SwitchPlus 配置目录。
- macOS 退出时保留菜单栏图标位置，重启辅助进程等待旧进程退出再打开应用；测试使用临时模拟 opener，未启动已安装应用。
- 保留 `SwitchPlus`、`com.chow.switchplus`、`switchplus`、`chow`、独立数据目录和默认端口 15731；已有数据库文件名、端口及客户端配置所有权保护继续保留。
- VS Code Copilot 联动采用独立的 `switchPlusCopilotCli` 归属字段和备份名，新增回归确认不会删除原版管理的分组。Linux desktop 模板与可执行名改为 `switchplus`，菜单显示 SwitchPlus。
- 新增模块的测试 HOME 和 CodeBuddy 授权目录覆盖变量使用 SwitchPlus 命名；供应商预设保留个人版键名与中性注册链接。
- 新语言加载器在按需加载后应用品牌转换，保留个人版说明和许可归属。应用自身更新入口及 updater 插件继续移除，CLI 更新仍保留。
- 网站检测继续每家单独开启、立即检测后每 10 分钟重复、5 秒总超时且不重试；名字旁绿/红/灰点、关闭取消、旧结果作废及备份恢复均保留。

## 验证

所有运行测试使用临时 HOME / SWITCHPLUS_TEST_HOME / XDG / AppData 目录、临时数据库或本地模拟服务，清除继承的外部工具配置覆盖变量；只复用 Cargo 编译缓存，不读取真实供应商凭据或应用数据库。

- `pnpm install --frozen-lockfile --offline` 通过，Cargo 使用 `--locked --offline`，锁文件与声明一致。
- 前端全量 Vitest：353 个文件，共 4,672 项。首次 4,671 项通过，1 项新增插件缓存测试仍使用原版缓存键；修正测试键名后，包含该项、侧栏、构建身份和语言切换的 57 项定向复测全部通过。最终全部有效用例通过。
- Rust 库全量：5,154 项通过、0 失败、13 忽略。首次发现网站检测两项测试缺少环境互斥，可能重置并发 WebDAV 测试的全局设置；补上 `serial_test` 后重新执行全量通过。
- Rust 集成测试 231 项、身份/升级测试 3 项通过。升级测试将两种兼容数据库文件名的隔离库恢复为 schema 27，再验证迁移到 29 后网站检测开关、地址、设置和原端口不丢失。
- 已覆盖数据库迁移/导入导出、网站检测、V9 过滤与重试/取消/压缩、路由并发、协议转换、配置所有权、macOS 重启辅助脚本。
- `pnpm typecheck`、`pnpm knip`、`pnpm format:check`、`pnpm build:check`、前端生产构建通过。
- `cargo fmt --check`、`cargo clippy --locked --offline --all-targets -- -D warnings` 通过，零警告。
- Git 差异空白检查通过；不存在未解决冲突。

13 项忽略用例沿用原条件，涉及真实凭据、钥匙串、远程服务、备份语料或手动基准。合并阶段未做真实供应商连通测试、运行中应用端到端操作、Windows/Linux 编译或安装测试，也未生成本轮 Release 可执行文件或安装包。前端构建保留大 chunk 提示，不影响构建成功。

## 本地文件保护

原工作区的 120 个未跟踪云同步副本未加入合并；合回前后按文件名和 SHA256 核对。测试没有停止、替换或重启正在运行的 SwitchPlus。

## 同日后续：安装检查、Mac 打包及本机安装

用户随后要求检查 Mac/Windows 安装，并确认没有 Windows 测试机，先完成可做的检查；再明确要求打 Mac 包、提交推送，并直接替换本机安装。以下属于后续执行结果，不代表前面的合并阶段操作。

- 包源码为干净提交 `c5331d5c292dbcb9b13c41644eff98614ebfb4ab`，包含上游 `cc325d987d598ff9ac16faf44e859ded4083c952`；后续仅补充本文及维护文档，未改程序代码或版本号。
- 使用统一入口 `pnpm build --target aarch64-apple-darwin` 构建，锁定依赖并复用本地 Cargo 缓存；前端生产构建、Rust Release、APP 和 DMG 生成通过。
- 产物：`release/1.0.2/20261129-c5331d5c/SwitchPlus_1.0.2_aarch64_20261129_c5331d5c.dmg`。
- DMG SHA256：`e0e3357a0dcc3ad02fa923e8f5a23bd99cef0ce68029809f1b2c002aabd92a6b`；构建元数据、安装检查和本机安装记录保存在同目录，产物目录不纳入 Git。
- DMG 校验和只读挂载、APP 标识/版本/图标/许可证、签名完整性、系统动态库依赖、临时目录覆盖验证通过。签名会改变 Mach-O 签名数据；包内程序与编译产物的 14 个文件区段内容一致，DMG 内 APP 与用于安装的 APP 哈希一致。
- 实际机器为 Apple 芯片 Mac，macOS 27.2.1。包架构 ARM64，最低系统标记 12.0；未实测 Intel Mac 或 macOS 12.0。
- 包继续使用 ad hoc 签名，`codesign --verify --deep --strict` 通过，但 Gatekeeper `spctl --assess` 拒绝（退出码 3）。本机从本地构建包安装和启动成功，不代表另一台 Mac 下载后的首次启动能通过 Gatekeeper。
- 替换前确认旧版已退出，备份旧 APP、完整 `.switchplus`、应用路径/窗口状态、SQLite 一致性副本及相关客户端配置；备份位于本机 `Library/Application Support/SwitchPlus Install Backups/20261129-164719-c5331d5c/`，未提交任何用户数据。
- 已替换 `/Applications/SwitchPlus.app` 并启动，程序 SHA256 为 `74ad7c1a3f72cc584b571ba529febfcb706a3ff5d5b20a57130f07e5edb9559b`。实际数据库从 schema 27 升到 29，完整性检查通过，供应商、网站检测开关和已有端口均保留，客户端配置哈希未变。
- 已观察主界面正常加载，新增 CodeBuddy/ZCode 入口和网站检测红绿点可见。启动检查窗口内无 ERROR 或 panic；19 条 WARN 均为 Codex 会话用量导入等待父会话数据，不是安装或迁移失败。
- 旧 APP 压缩备份已解包验证哈希和签名，安装临时副本已清理。原有 120 个未跟踪文件保持原状。

Windows 构建配置测试 5 项、安装器源码静态断言 13 项及两平台配置检查通过。安装身份、模板和 Cargo 依赖与此前包源码一致；缺少 WebView2 时默认需要联网下载。没有执行 Windows 编译、NSIS/PowerShell 实测或真实安装，不能据此认定 Windows 安装已通过实测。此前已有的完整合并测试结果仍适用于本包代码，本次未重复运行全量测试。
