<p align="center">
  <img src="https://raw.githubusercontent.com/XiaTian-X/xia-logo/main/mengxia/latest/mengxia-primary-latest.svg" alt="梦夏 MèngXià" width="380">
</p>

<h1 align="center">梦夏 MèngXià</h1>

<p align="center">
  <strong>帮助个人创作者和小团队在本地管理 AI 短片、广告与视觉项目的素材，追溯每个镜头的创作过程。</strong>
</p>

<p align="center">
  <a href="#项目概览">项目概览</a> ·
  <a href="#开发入口">开发入口</a> ·
  <a href="#当前进展">当前进展</a> ·
  <a href="#架构与数据模型">架构与数据模型</a> ·
  <a href="#仓库导航">仓库导航</a> ·
  <a href="#文档与参与">文档与参与</a> ·
  <a href="#许可">许可</a>
</p>

> [!NOTE]
> 梦夏正在开发中。当前可在 arm64 macOS 上构建和查看命令行帮助。资产管理与创作记录已有基础实现，完整生产执行链和 Ubuntu 支持尚未交付。

## 项目概览

梦夏的目标是构建**本地优先、可自由配置供应商的生成式资产图与生产运行时**。例如，为一个镜头制作多版画面时，可用创作记录关联工作项、修订和候选成果，再从选中的结果追溯到对应的素材版本。

仓库名为 `MengXia`，项目 ID 为 `mengxia`。项目使用 Rust 开发，首版以命令行客户端 `mengxia` 和守护进程 `mengxiad` 提供的 Core API 为入口。

### 核心方向

- **本地资产库**用 SQLite 保存元数据，按内容寻址存储文件。相同文件可以复用存储空间，各自保留独立的资产记录。
- **创作记录**把项目、主体、工作项、修订和候选成果连接起来，保留选择与状态变化。
- **供应商配置**计划通过统一接口接入 CLI、HTTP、本地或混合服务。供应商适配和受控执行仍在开发中。

首版范围不含 Studio UI、时间线编辑器、自有 Agent 循环、多用户协作或公共插件市场。

## 开发入口

先构建工作区，再查看客户端和守护进程的帮助。请在**仓库根目录**执行下列命令。

> [!IMPORTANT]
> 先阅读 [AGENTS.md](AGENTS.md) 中的阶段限制和停止条件。下列开发命令不授权启动原生执行验证或续跑历史批次。

### 环境准备

使用 arm64 macOS、完整 Xcode 和 rustup。独立的 Command Line Tools 不足以完成构建。使用 [rust-toolchain.toml](rust-toolchain.toml) 指定的 Rust 1.98.0、Clippy 和 rustfmt。SQLite 由仓库随附，无需安装系统版本。

首次准备或缺少缓存时，以下两条命令需要联网。第一条按锁文件下载依赖，第二条校验固定版本的 cargo-deny 并安装到仓库的 `target/` 下。已有缓存可直接进入[构建与查看帮助](#构建与查看帮助)。

```sh
cargo fetch --locked
scripts/dev-toolchain.sh prepare --network
```

### 构建与查看帮助

完成[环境准备](#环境准备)后，先检查工具，再离线构建。若提示 `NEEDS_PREPARATION` 或 `UNVERIFIABLE`，请按[开发环境与工具维护](docs/development/toolchain-maintenance.md#失败与恢复)排查。

```sh
scripts/dev-toolchain.sh inspect
scripts/dev-toolchain.sh build
target/debug/mengxia --help
target/debug/mengxiad --help
```

客户端帮助列出 `mengxia handshake`、`mengxia asset` 等命令，守护进程帮助显示 `mengxiad serve` 的启动参数。查看帮助不会启动服务或打开资产库。

### 命令导航

| 命令组 | 已实现操作 |
| --- | --- |
| `library` | `status` · `verify` · `issues` |
| `asset` | `ingest-copy` · `list` · `inspect` · `materialize`<br>`create-revision` · `retire` · `restore` |
| `project` / `subject` / `work` / `take` | 项目、主体、作品修订和候选成果的创作记录操作 |

具体参数以 CLI 帮助和相应规范为准。

## 当前进展

| 领域 | 当前状态 |
| --- | --- |
| 工程基础 | Cargo 工作区有 18 个包，工具链版本固定，模块边界由测试检查 |
| 本地资产库 | 已实现 SQLite 初始化、迁移、所有权检查、加锁、持久化和恢复 |
| CLI 与 Core 通信 | 已实现本地受保护端点、消息大小限制、握手和客户端身份校验 |
| 资产管理 | 已支持复制导入、查询、校验、导出副本、创建修订、退役与恢复 |
| 创作记录 | 已实现项目、主体、工作项、修订和候选成果的记录与状态流转 |
| 插件基础 | 已实现清单校验、权限差异比较和私有协议测试。尚未开放插件安装与运行 |
| 后续能力 | 受控工具执行、授权集成、Recipe / Run、供应商适配、凭据与网络管理、权利管理和存储回收仍待交付 |

**原生插件还不能运行。** 当前公开版本已完成插件运行输入的读取策略和审计记录设计，并通过了内存模型测试。下一步是制定原生插件执行环境的验收标准。

<details>
<summary>查看验证进度与阶段边界</summary>

[Broker 基础工作](docs/proposals/BROKER-FOUNDATION-GATE-PROPOSAL.md)只验证了读取请求的判定逻辑和拟记录的审计内容，尚未接入实际文件读取、审计持久化或插件进程启动。严格隔离任务 `TASK-012` 仍处于阻塞状态。

详见[实施计划](docs/spec/IMPLEMENTATION_PLAN.md)、[实现审查](docs/spec/IMPLEMENTATION_REVIEW.md)和[当前执行范围](AGENTS.md#当前状态)。

</details>

## 架构与数据模型

### 核心架构

命令行客户端通过本地接口访问守护进程，由应用服务协调数据库和文件存储。

```mermaid
flowchart LR
    CLI["mengxia · CLI"] -->|"本地 IPC / proto3"| Core["mengxiad · Core daemon"]
    Core --> App["应用服务与领域模型"]
    App --> DB["SQLite · 元数据 / 命令 / 事件"]
    App --> CAS["本地 CAS · 资产内容"]
```

### 三个数据图

三个图分别记录创作目标、素材版本和执行过程。

| 图 | 主要对象 | 用途 |
| --- | --- | --- |
| 创作意图图 | Project → WorkItem → WorkRevision → Take | 描述要创作什么，以及候选成果如何选择与流转 |
| 资产图 | Asset → AssetRevision → Representation<br>→ Resource → ResourceMember → Blob → Location | 分离业务身份、内容版本、物理字节与存储位置 |
| 执行图（规划中） | Recipe / RecipeRevision / RecipeStep<br>ExecutionPlan → Run → StepRun → Attempt / Job | 描述计划、执行、尝试及恢复历史 |

Core 持有权威状态与存储边界。CLI 和外部 Agent 通过 API 交互，不能直接取得数据库或 CAS 的内部权限。Provider 差异在适配器边界处理。

**技术栈** · Rust 2024 · Tokio · SQLite · Protocol Buffers / proto3 · JSON Schema 2020-12 · Cargo Workspace

## 仓库导航

| 路径 | 内容 |
| --- | --- |
| [`bins/mengxia`](bins/mengxia) | 命令行客户端 |
| [`bins/mengxiad`](bins/mengxiad) | Core 守护进程与服务组合 |
| [`crates`](crates) | 领域、应用、端口、协议、存储、平台及插件基础模块 |
| [`proto`](proto) / [`schemas`](schemas) | 版本化协议和 Manifest Schema |
| [`migrations/sqlite`](migrations/sqlite) | SQLite 迁移 |
| [`scripts`](scripts) | 工具链维护、分层验证和研究脚本 |
| [`docs/spec`](docs/spec) | 规范、决策、审查、实施计划与基线证据 |
| [`docs/proposals`](docs/proposals) | 各阶段设计、准入方案及验证记录 |
| [`docs/development`](docs/development) | 开发环境与维护说明 |

## 文档与参与

开始分析或修改前，按顺序阅读以下文档。

1. [实现规范](docs/spec/IMPLEMENTATION_SPEC.md)：目标架构与主要规范依据。
2. [决策日志](docs/spec/DECISIONS.md)：已接受决策、开放问题与冲突。
3. [实现审查](docs/spec/IMPLEMENTATION_REVIEW.md)：可行性、安全边界与阻塞项。
4. [实施计划](docs/spec/IMPLEMENTATION_PLAN.md)：当前阶段、任务依赖与验收条件。
5. [仓库基线报告](docs/spec/PROJECT_INTAKE_REPORT.md)：仓库与工具环境的历史观察证据。

项目范围与阶段准入以这些文档为准。发现规范与实现不一致时，应先记录并按 `EXPECTED_GAP`、`SPEC_STALE`、`REPO_STALE`、`CONFLICT` 或 `UNKNOWN` 分类。

### 验证入口

先完成[环境准备](#环境准备)，确认[当前阶段](AGENTS.md#当前状态)允许执行。完整本地检查会联网更新安全公告数据库，不能替代正式 CI 验证。

| 用途 | 在仓库根目录执行 |
| --- | --- |
| 工作区测试 | `scripts/dev-toolchain.sh test` |
| 完整本地检查 | `scripts/verify-repository.sh developer` |

安全问题请遵循 [Security Policy](SECURITY.md)，通过私密漏洞报告渠道提交。

## 许可

许可人及公开署名为 **夏 Xià**，授权身份为个人。

| 内容 | 许可与范围 |
| --- | --- |
| [项目权利和范围声明](PROJECT-RIGHTS.md)列明的自有代码、文档、脚本、测试和配置 | 已采用 **[《允夏宽松许可证》](LICENSE.md)**，基准版和本次选用版均为 `2026.12.12`。接收者可在授权范围内完整选用该版或同一协议的任一后续正式版。 |
| README 页首的“梦夏 MèngXià”品牌图标 | 单独适用 **《允夏品牌标识展示许可证》`2026.12.12`**，署名 **夏 Xià**。参见[图标来源、选版声明与视觉规范](THIRD-PARTY-NOTICES.md#梦夏品牌图标)。 |
| 第三方源码、依赖与引用材料 | 保留各自原许可及署名。参见[第三方与品牌说明](THIRD-PARTY-NOTICES.md)、[Cargo 依赖许可清单](DEPENDENCY-LICENSES.md)及[保留范围清单](THIRD-PARTY.md)。 |
