# 上游同步记录：1982a0cac

通过独立分支的 Git merge，将上游 `1982a0cacfdd2fbadf3875da537c6742154b3b47`
完整合入 SwitchPlus，并合并远端个人分支 `0921be1c983287d7586e196990cf861b14eac881`。
远端已包含上游 `26d6ac196b409287f0d5f15e9845e997b99ffd8c`（4.0.65），本轮在此基础上
新增 35 个上游提交；相对 4.0.52 的 `deb12b5c61ff2117f97dd0325ebcefa824063240`
累计新增 486 个。产品版本保持 **1.0.3**，数据库保持远端已有的 **schema 32**，
同时合入 Cargo / pnpm 依赖声明和锁文件。

初次检查时，本地 origin 的 fetch 配置仅跟踪 main，个人分支的缓存引用过期。
交付前已显式刷新个人分支并合并其提交，避免覆盖 Windows 版本已有的个人版修复。

## 合入与适配

- 纳入年度用量报告、Step Code 及 MCP/Skills 开关、供应商独立代理、自定义隐私过滤规则、
  会话搜索与恢复、用量和定价改进，以及上游 Codex / Claude / Gemini / Antigravity 修复。
- 保留 SwitchPlus 产品名、chow 发布者、`com.chow.switchplus`、独立数据目录、新配置端口
  15731、图标、Windows 安装注册表及固定 MSI UpgradeCode。保留配置所有权保护和网站状态点。
- 不引入应用自身 updater、检查更新、下载或安装入口；保留 CLI、插件和 Skills 的更新功能。
- 整合新版回合前压缩改投与 V9：失败后可按会话新选的模型重发，仍经过历史过滤和响应缓冲，
  共用外层重试预算。将体积较大的转发 future 放到堆上，解决组合调用的栈溢出。
- 保留第三方 `/responses/compact` 和服务端密文压缩的拒绝规则；Gemini 的回归测试改用
  `compaction_trigger` 验证可移植文字摘要，错误经过 V9 缓冲后交付。
- 合入 Codex 用户自定义路由 id 的保留逻辑，同时兼容 SwitchPlus 和旧预设路由 id。
  只按供应商行里的 id 和地址证据清理旧表，保留用户自建表和 profile 引用。
- 保留远端历史 JSONL 迁移修复：较长的个人版路由 id 无法放入原槽位时，先备份、校验原文，
  再在原文件写回并保留追加句柄；还原后再次迁移复用预留空格。只读和压缩文件沿用备份后
  替换路径。相关打开句柄的回归测试覆盖迁移、还原与再次迁移，真实 Codex 并发迁移未实测。
- 保留远端 Windows 原子保存对短暂文件占用的有限重试；保留 SwitchPlus 的路径写入保护。
- 新增葡萄牙语中的个人版和网站检测文案；统一新预设的个人版前缀，以及测试缓存键和隔离 HOME。
- 新增 Grok Desktop 用量 hook 使用 `switchplus-grok-desktop-usage`，插件镜像使用
  `.switchplus-managed.json`；回归测试确认原版 hook 和镜像标记不会被本版当作自身条目管理。

## 源码合并阶段的验证

验证使用 macOS ARM64、隔离 HOME、临时数据库和本地模拟 HTTP 服务。
日志与编译缓存位于 `/tmp/sp31.27kinwvh/`，前端产物也输出到该临时目录。
未读取运行中客户端的配置或数据库，未调用真实模型或付费供应商。

- 前端全量：438 个测试文件、6,408 项测试通过，最终使用 2 个 worker 运行。此前并发运行时
  出现过 worker 通信超时，相关文件单独复测和本次完整复跑均通过。
- 后端库：6,590 项通过、13 项按已有配置忽略；覆盖数据库迁移/导入导出、代理、V9 与压缩。
- 集成测试：266 项通过；身份测试：3 项通过，包含旧 schema、两种数据库文件名及数据隔离。
  新增上游测试中的链接协议、生成路由名和数据库路径已适配个人版；用户表保留测试使用
  独立的自建路由 id，避免与上游新增识别的历史预设 id 混淆。
- TypeScript、Knip、Clippy 全目标（`-D warnings`）、Rust 和前端格式检查、Git 空白检查通过。
- frozen-lockfile 依赖安装、构建配置检查与前端生产编译通过。生产编译有已有的大 chunk 提示，
  没有生成安装包。

初次交付为本地源码合并，目标分支为 `switchplus-personal`；该阶段未推送、打包、安装或重启应用。
未验证 Windows / Linux 实机、真实账号和供应商端到端调用。

合并远端个人分支后，后端库 6,590 项、集成测试 266 项和身份测试 3 项复测通过，
13 项保持忽略；TypeScript、Knip、Clippy 全目标、格式及构建身份检查通过。
用户随后要求在本机打包安装并提交推送，沿用 1.0.3，不单独升级产品版本号。
交付前前端全量为 6,405 项通过、2 项失败，两项都来自葡萄牙语残留的已移除 updater 文案。
删除该文案后，语言覆盖、一致性和后台通知相关 60 项复测通过；正式安装包重新构建。

## Mac ARM64 打包与安装

- 最终构建源码为 `0af476c5aacf12d54cc9734ce2081ca5b3c31ec5`，分支 `switchplus-personal`，
  构建时工作区干净。后续发布记录提交仅修改文档，不改变安装包内的代码。
- 最终前端全量复跑：438 个文件、6,407 项通过。后端库 6,590 项、集成 266 项、
  身份测试 3 项通过，13 项按原配置忽略；类型、Knip、Clippy、格式及构建身份检查通过。
- 使用统一入口 `corepack pnpm build` 在隔离 HOME 中完成 macOS ARM64 发布编译、
  APP 封装和 DMG 生成。应用版本仍为 **1.0.3**，标识仍为 `com.chow.switchplus`。
- DMG 为 `SwitchPlus_1.0.3_aarch64.dmg`，大小 28,867,425 字节，SHA256：
  `310cb44bb01fb8547a3142eb3d5f003b400bf742c543f92c8fd5d01ab5b32184`。
  本地交付目录为 `release/macos/0af476c5a/`，含构建信息、检查日志和安装报告。
- `codesign --verify --deep --strict` 与 DMG 校验通过。安装直接取自该 DMG，
  `/Applications/SwitchPlus.app` 的程序 SHA256 与镜像内一致：
  `9058ab238adcd73e4fad913db341328febfc22caabd3ef955dd1ea0dda6afcca`。
- 覆盖安装前备份旧应用、应用数据、独立 SQLite 快照及客户端配置，位于交付目录下的
  `backup-before-install/`。旧应用保存为 ZIP，不在 Applications 里保留第二份应用；
  SQLite 快照完整性检查通过。
- 新版已启动，真实数据库 schema **31 → 32**，完整性检查通过。原 19 个供应商均保留，
  启动时按已有逻辑补入本机 Antigravity 卡后共 20 个；MCP 6、Skills 6、提示词 1 均保留，
  已有各应用代理端口 **15721** 均未改变。未调用真实模型作测试。

安装包、备份和本地检查日志保持在 Git 忽略目录；代码推送目标为 `origin/switchplus-personal`，
保留远端个人分支和上游的祖先关系。本次没有生成 Windows 包，Windows / Linux 实机未验证。
