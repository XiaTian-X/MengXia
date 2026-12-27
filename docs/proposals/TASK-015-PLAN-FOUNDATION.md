# TASK-015 纯内存工作流规划启动合同

2026-12-26 · v0.1.1 · macOS · PLAN_FOUNDATION · ACCEPTED · 纯规划 DONE · 实施权限 NONE · 产品权限 NONE

本合同落实[规范 §0.7、§8.3](../spec/IMPLEMENTATION_SPEC.md) 和
[ADR-0020](../spec/adr/ADR-0020-builtin-first-macos-delivery.md) 中可独立进行的设计。
唯一前置为已完成的 TASK-009。完整 TASK-015 仍等待 TASK-014 等集成条件。
[当前行动](../spec/IMPLEMENTATION_PLAN.md#current-action)由计划统一维护。既有执行限制保持不变。

## 1. 交付目标

给定一个作品修订、对应的项目规格修订、明确选定的资产修订和一组配方步骤，
检查每个步骤需要的能力、输入和参数，产生按依赖顺序排列的不可变 `PlanCandidate`。
例如，用同一份视频制作两个预览，再把两个预览拼成对照图。规划过程可解释
每张预览来自哪一份输入、哪个步骤必须先完成，且不需要打开视频。

**唯一输出为不可运行的候选。** 它没有执行入口、Run 身份、许可、Provider、
插件版本、包摘要或运行时依赖。禁止用空串、假摘要和默认 Provider 补成
`ExecutionPlan`。后续解析器取得独立校验的真实目录、完整约束和依赖后才能另建
正式计划。启动和每次敏感操作仍须验证实时权限。

不引入媒体读取、文件路径、网络、时钟、随机数、线程、FFmpeg、外部程序、
数据库、迁移、IPC、CLI 或通用脚本解释器。Recipe JSON Schema、API-001 的配方部分、
0005、Run、Take、重启恢复与可执行集成仍归原任务。此处只接受类型化内存输入。

## 2. 固定输入与结果

输入取自调用方提供的单个 Library 上下文。调用方须能在以后证明同库、一致快照及
权限。纯函数只比较给定事实，不能证明修订真实存在、当前可读或可信。
复用 `mengxia_types::Id<T>` 和现有 domain 标记。输入已有 ID，不调用 `try_new()`。
已有的项目、规格、作品、作品修订、资产、资产修订标记直接复用。在 `plan.rs` 新增 `Recipe`、`RecipeRevision`、
`RecipeStep` 三个独立空枚举。不同标记的 ID 不互转，不按裸字节跨类型判重。
以下每项的集合用有长度的只读切片表示，先验限再复制。

| 输入 | 校验与保留内容 |
|---|---|
| 作品与项目 | 作品事实含 Project、WorkItem、WorkRevision 的类型化 ID 和修订序号。规格事实含 Project、ProjectSpecRevision 的 ID 和序号。两个 Project 必须一致。序号均为正 u32，不混用并发计数 RevisionNo |
| 配方 | Recipe、RecipeRevision 的类型化 ID、正 u32 序号、固定的候选输入格式版本 1、步骤集合。该版本仅标识本内存合同 |
| 资产 | 修订事实顺序固定为 `[Asset ID, AssetRevision ID, ContentKind]`。按修订 ID 唯一，包括重复同值也拒绝。允许同一 Asset 的不同修订。外部绑定必须明确携带两个 ID，并与事实匹配。传入的修订事实集合须恰好等于实际使用集 |
| 能力目录 | 输入为显式、有限、按完整版本标识精确匹配的能力描述。每项包含命名输入、命名输出、参数描述。输入和输出各带 ContentKind。参数仅限必填布尔或闭区间内的有符号 64 位整数，区间端点同型且下界不大于上界。先验证整个目录，即使某条目未被引用。目录不声明已安装或可执行 |
| 步骤 | RecipeStep ID、完整能力标识、直接依赖 ID 集合、按输入端口命名的绑定、命名参数。每个绑定只允许一个来源，取上述修订对，或指定上游步骤 ID 和输出端口。此范围拒绝 Provider 约束及无法表达的参数，禁止截断、忽略或默认补值 |

输入的 ContentKind 使用借用文本，按原始字节限 64，超长归 `LimitExceeded`。
在预算通过后按领域 `ContentKind::new` 校验，失败归 `InvalidShape`，允许其原有点和连字符规则。
计费包括每次出现的绑定目标和上游输出名，不计派生文本。步骤显式带有 Provider 约束存在标记，
参数描述与值都提供不携带原文的“不支持”变体。任一命中均为 `InvalidShape`，
不得从外部格式静默丢弃。无相关格式的解析、解析器回调或运行时注入。

作品的 `WorkSpecification.asset_ids()` 表示关系，不能据此挑选最新修订、替代修订对照
或推断读取权限。沿用 [TASK-009 §4.2](TASK-009-GATE-PROPOSAL.md)，资产在库内全局共享，
不新增“必须归属该 Project”的限制。尚无具体业务数据的测试只使用显式的虚构输入。

能力名遵守 [TASK-010 §3.3](TASK-010-GATE-PROPOSAL.md) 的语法，整串 5 至 128 个
ASCII 字节，名称为 2 至 8 个点分段，每段匹配 `[a-z][a-z0-9_]{0,31}`。
单个 `@` 之后为 1 至 4294967295 的最短十进制，拒绝正负号、前导零、空白和溢出。
端口及参数名采用相同单段规则。同一能力内部，输入、输出、参数分别判重，各步骤内部依赖、绑定目标、实参也分别判重。
不同能力或不同步骤可以使用同名端口。能力 ID 不含路径，
不模糊匹配版本，错误和诊断不暴露任何用户原文。domain 不反向依赖插件包或 ports。

成功后私有字段持有上述作品、规格、配方身份和序号、已用修订事实、已用能力描述、
步骤及其全部依赖、参数和绑定。只提供只读访问，不保留可变别名。每种已用能力仅存一份。
集合按 ID 原始 16 字节或名称 ASCII 升序规范化，步骤采用 §3 的拓扑顺序。
未用的合法目录项不影响结果。比较候选使用结构相等，禁止用 Debug 文本计算身份。
例如完整标识的 ASCII 顺序为 `media.copy@10` 先于 `media.copy@2`。
目录或调用方输入随后变化不能修改已返回的候选。
调用同步且不共享状态。同一输入重试和并行调用的结果结构相等。
无认证主体、外部操作、事务、超时等待或自动重试，调用方对后续使用单独鉴权。

## 3. 预算、顺序与失败

以下数值仅适用于本版本的一次内存调用，不得作为生产执行配置。
字段数先按原始条目统计，重复项也占预算。长度和累计量均用受检算术。
超过上限时禁止先排序、去重或按输入长度预分配。

| 项目 | 已接受边界 |
|---|---|
| 步骤、能力目录、外部修订事实 | 分别 1–64、1–64、0–64 |
| 每个能力的输入、输出、参数 | 分别 0–16、1–16、0–16。允许无输入的源步骤 |
| 每步直接依赖、绑定、参数 | 每类 0–16。每类全图合计至多 512 |
| 文本 | 每个位置按原始 UTF-8 字节逐次计费，合法值只含 ASCII，包括目录中未引用的字段。所有能力标识、端口名、参数名和 ContentKind 文本累计至多 65,536 字节。ContentKind 单值沿用现有构造器及 64 字节上限 |
| 工作量 | 目录三类描述合计至多 3,072 条，独立于绑定和实参。至多 64 个顶点、512 条边。迭代排序，每顶点出队一次、每条边释放一次，最多处理 512 个绑定和 512 个实参。不递归，不枚举所有路径或复制上游子图 |

按下列先后顺序报告第一个失败类别，同类不带输入位置、原文或部分计划。
按阶段检查全部相关输入，不能让输入排列改变错误优先级。

1. `LimitExceeded`。先核对全部顶层和局部数量、字段字节上限、累计量与溢出。能力整串超过 128 字节、端口或参数名超过 32 字节归此类。
2. `InvalidShape`。检查最小数量、版本、序号、名字语法、参数描述范围及不支持字段。预算内的非 ASCII、能力名称内单段过长等语法错误归此类。
3. `Duplicate`。检查步骤、目录、修订事实、端口、依赖、绑定目标及参数的重复项。
4. `ContextMismatch`。作品与规格跨项目、资产修订缺失、所属资产错误或多余事实。
5. `UnknownCapability`。目录中缺少请求的完整能力版本。
6. `InvalidDependency`。拒绝不存在的前驱、自依赖和未声明为直接前驱的步骤输出。
   允许没有数据绑定的显式顺序边。一个上游可供多个输入使用，边只计一次。
7. `InvalidBinding`。每个声明的输入恰好绑定一次，拒绝未知输入、缺失输出和
   ContentKind 不同。按上游能力描述检查输出，不依据步骤在输入数组的位置。
8. `InvalidParameter`。键集合精确相等，按类型和区间判断。禁止布尔与整数隐式转换。
9. `Cycle`。用 Kahn 算法，始终取当前入度为零的最小原始步骤 ID。处理一个顶点后
   先加入所有新就绪步骤再取最小值。出队数不足即整图拒绝，包括与有效分量分离的环。
   不公布已排出的前缀。

各类上限先按原始切片长度、字符串长度核对，任一超限即可终止。
同类首个失败即可返回该类别，禁止在尚未排除更高优先级错误时返回较低类别。
目录 3,072 条是 64 项各有 16 个输入、16 个输出和 16 个参数时的上限，
超过它必然也超过至少一个局部或顶层上限。

## 4. 可复算的验收样例

以下 JSON 只是测试数据的简记法，不作为产品输入格式。所有示例 ID 的正整数 n 均映射
到相应标记的 UUIDv7，前十字节固定为十六进制 `00000000000170008000`，余六字节为 n 的
大端值。资产行依次为 Asset ID、AssetRevision ID 和 ContentKind。端口右值中 `asset` 后接资产及修订编号，`step` 后接步骤编号和输出名。
目录用有序数组保留重复键，端口对依次为名和种类。整数声明末两项为含端点范围。

```json
{
  "format": 1,
  "work": {"project": 101, "item": 102, "revision": 103, "sequence": 2},
  "spec": {"project": 101, "revision": 104, "sequence": 1},
  "recipe": {"id": 105, "revision": 106, "sequence": 3},
  "assets": [[107, 108, "video"]],
  "catalog": [
    ["media.preview@1", [["src","video"]], [["frame","image"]], [["at","integer",0,120]]],
    ["media.compare@1", [["left","image"],["right","image"]], [["sheet","image"]], [["labels","boolean"]]],
    ["media.copy@1", [["src","image"]], [["frame","image"]], []]
  ],
  "steps": [
    [40, "media.compare@1", [30,20], [["right","step",30,"frame"],["left","step",20,"frame"]], [["labels",true]]],
    [30, "media.preview@1", [], [["src","asset",107,108]], [["at",120]]],
    [20, "media.copy@1", [10], [["src","step",10,"frame"]], []],
    [10, "media.preview@1", [], [["src","asset",107,108]], [["at",0]]]
  ],
  "expected_order": [10,20,30,40]
}
```

这张图有两个初始可用步骤 10、30。选择 10 后，20 已就绪且小于 30，必须先选 20。
将 40 的左右输入都指向 30，依赖只留 30，仍合法。该例只有一条入边。
每个反例都从原样例独立派生，以下变更不叠加。

| 变更 | 期望 |
|---|---|
| 将规格项目改成 109，或把步骤 10 的外部绑定改为资产 109、修订 108 | ContextMismatch |
| 重复加入相同的能力描述，或将 40 的依赖改为 20、30、30 | Duplicate |
| 将 10 的能力版本改为 2 | UnknownCapability |
| 将 10 的能力版本改成 +1、01、0 或 4294967296 | InvalidShape |
| 将 40 的依赖仅保留 20，保持右输入来自 30 | InvalidDependency |
| 将 40 的右输入输出名改为 sheet，或把共享的 media.preview@1 输出描述改为 video | InvalidBinding |
| 将 10 的 at 改为 121 或布尔值，将 40 的 labels 改为整数 1，分别验证 | InvalidParameter |
| 给 10 增加来自 40 的纯顺序依赖 | Cycle |
| 以超过 64 条步骤的切片同时携带重复项 | LimitExceeded |

## 5. 验收与测试

编号已查重并在规范 §19、§20 分别发布。未实施的测试不得登记为通过。

| 验收 | 测试和精确落点 | 必验行为 |
|---|---|---|
| AC-112 | TEST-PLAN-INPUT-001，`crates/mengxia-domain/tests/plan_candidate.rs` 的 `validate_inputs` | 身份、语法、版本、目录、绑定、参数、重复、错属及优先级。所有可达数量及字节边界取下限、上限、上限加一 |
| AC-113 | TEST-PLAN-GRAPH-001，同一测试文件的 `deterministic_graph` | §4 的 24 种步骤排列、目录和端口逆序、菱形、多根、孤立环、自环、共享输出、最长链、同输入重复调用。修改调用方输入后验证候选快照独立 |
| AC-114 | TEST-PLAN-ACCOUNTING-001，`crates/mengxia-testkit/tests/document_traceability.rs` 的 `plan_foundation_accounting_is_closed` | 旧记录兼容、单独启动、依赖、状态、证据、权限和错序拒绝。独立核对未新增执行或授权转换 API |

完整调用使用 `cargo test --locked --offline -p mengxia-domain --test plan_candidate`
和 `cargo test --locked --offline -p mengxia-testkit --test document_traceability`。
逐名核对以上实际运行结果，零匹配、忽略、过滤或缺失不通过。另跑 domain 的
Doc-tests、现有架构测试、docs 和完整 developer 门禁。Doc-tests 用同一可编译正例
调用只读访问器，分别仅改变一处来验证私有字段构造、修改及跨标记 ID 传值会失败。
不能用不存在的类型、未引入的依赖或其他编译错误充当反例。
在 document_traceability.rs 中补充模块边界反例，独立检查 plan.rs 的导入、调用和公开
接口。现有架构测试核对依赖方向，不能单独证明没有文件、进程、时钟或网络操作。分别记录本地、受审 PR 和精确
合并后 main 的证据。只贡献 FUNC-005、REQ-006、SEC-017、CFG-003 的本范围证据。
AC-012、AC-013、AC-014、AC-015、AC-016、AC-031 和 REQ-009 不在此结项。

## 6. 实施前必须同步的边界

本次独立交付以 main `41d7ee37438fb0115e404519118b69e5ba3ae776` 的 565 个文件为基线。
EXPECTED_GAP 仅指缺少纯规划类型和范围记账。按 §0.7 独立启动本范围，
保留完整任务对 TASK-014 的依赖。主线已有纯准入和 Broker 基础，本次不引入执行机制台账或实现。

已接受的文件范围如下。超出时先核定实际需要。

- `crates/mengxia-domain/src/plan.rs` 新增候选类型与构造函数，
  `crates/mengxia-domain/src/lib.rs` 仅声明模块和显式导出，
  `crates/mengxia-domain/tests/plan_candidate.rs` 承担外部接口测试。
  只用已有类型和标准库，不改清单、依赖或分层。禁止操作系统调用、全局状态和隐式授权。
- `docs/spec/task-lifecycle-records.toml`、`crates/mengxia-testkit/tests/support/lifecycle.rs`
  和 `crates/mengxia-testkit/tests/document_traceability.rs` 一起加入封闭子范围和拒绝样本。
  保持旧记录及其全部校验。不得通过删除当前行动断言或篡改机制状态启用。
- `docs/spec/` 下的 IMPLEMENTATION_SPEC.md、DECISIONS.md、IMPLEMENTATION_PLAN.md、
  IMPLEMENTATION_REVIEW.md、PROJECT_INTAKE_REPORT.md，以及 AGENTS.md、本稿和
  PROJECT-RIGHTS.md 只同步受审范围、编号、权限、验证和历史。当前行动只在计划中维护。
  如果必须变更 CONFIRMED 项，先另列并接受相应 ADR。

`[plan_foundation]` 的历史启动样本如下。当前验收状态以台账和 §7 为准。

```toml
[plan_foundation]
id = "PLAN_FOUNDATION"
owner = "TASK-015"
status = "IN_PROGRESS"
authority = "PLAN_FOUNDATION_ONLY"
product_authority = "NONE"
gate = "ACCEPTED"
task009 = "DONE"
features = "FUNC-005"
requirements = "REQ-006.SEC-017.CFG-003"
acceptance = "AC-112.AC-113.AC-114"
test_input = "TEST-PLAN-INPUT-001"
test_graph = "TEST-PLAN-GRAPH-001"
accounting_test = "TEST-PLAN-ACCOUNTING-001"
output = "NON_RUNNABLE_PLAN_CANDIDATE"
parent_completion = "NOT_CLAIMED"
local_evidence = "PENDING"
pr_head = "PENDING"
pr_run = "PENDING"
main_head = "PENDING"
main_run = "PENDING"
```

保留 4096 字节、纯 ASCII、单字段 64 字节、拒绝未知和重复字段。无该节时保留现有
全部路由。新增节只接受上述进行态，或证据齐全、实施权限撤销为 NONE 的 DONE。
两态均须交叉验证计划中的 TASK-009 实际完成行。DONE 另需 LOCAL_PASS、不同的
非零 40 位小写提交摘要和不同的正十进制 run ID，按既有规则复核来源，拒绝复用其他
任务证据。台账本身不能证明远端通过。父任务、产品权限和候选输出限制在两态均不变。
本节只能追加在最后，进行态的五项证据为 PENDING。本地通过单独留存，不能将台账提前改为 DONE。
完成态两次提交与两次运行须分别不同，禁止与其他已登记节的任一同类证据重复，
运行编号为无前导零的正 u64。先完成记账实现和反例，再允许写入完成状态或供下游消费。
旧机制的变异样本限定在其独立小节内。完整原件仍需整份解析验证。
覆盖独立规划及追加在各既有基础范围后的组合，保留原断言并拒绝未登记的小节。

路由在原有记录全部通过验证后再判定。若本节进行中，计划唯一行动值为
`COMPLETE_PLAN_FOUNDATION`，TASK-015 仅持有纯规划范围。若本节不存在或完成，
按各基础范围的既有状态推导行动。测试须拒绝双行动、错误 owner、越权、
错序和伪完成，即使本节有效也不能掩盖旧记录错误。保留原有独立证据和正式资格限制。
本节不得触发 LIVE 或授权其他范围。
开发反例失败保留首因，修正后重验。需要撤回时仅反向应用本次差异，复核 565 项原始摘要，
保留并发工作和既有证据。权限或范围不明确、旧检查退化或不能复原时停止相关工作。
原启动授权不含结项、执行接线、迁移或任何 LIVE 批次。

<a id="plan-foundation-acceptance"></a>

## 7. 纯规划范围验收（2026-12-27）

用户批准合并 [PR #28](https://github.com/XiaTian-X/MengXia/pull/28) 并核验合并后的 main。
本次只验收 §5 的三项标准，撤销本范围实施权限。第 6 节的启动样本保留供历史校验。

| 检查对象 | 固定版本与独立证据 |
|---|---|
| 本地 | 从 `41d7ee37438fb0115e404519118b69e5ba3ae776` 独立准备 14 项改动。受审 Git 树为 `585868b9d1e2cc7406a1188aa7f864fdec849165`，共 568 项。非实现者复核、隔离回退、§5 两个完整目标、领域文档测试、架构、`scripts/verify-repository.sh docs` 和 `scripts/verify-repository.sh developer` 均通过 |
| 受审 PR | 源提交 `811c11ca54301e7fbca692b2388276d1456f3bea`。[CI 52088256008](https://github.com/XiaTian-X/MengXia/actions/runs/52088256008) 检出测试合并提交 `8fc6b76314bddf77ca1fc953c08980706917de04`。[CodeQL 52088254687](https://github.com/XiaTian-X/MengXia/actions/runs/52088254687) 通过 |
| 合并后 main | 压缩合并为 `7fba1a237473e4a448d3a40d6df4eb4569115a14`，父提交、文件树及差异与所审范围一致。[push CI 52109233537](https://github.com/XiaTian-X/MengXia/actions/runs/52109233537) 与 [CodeQL 52109233143](https://github.com/XiaTian-X/MengXia/actions/runs/52109233143) 独立通过 |

两次仓库工作流均按首次尝试核对实际检出、正式原生检查、第二用户、共享供应链和合并门禁。
分别核实 `validate_inputs`、`deterministic_graph`、`plan_foundation_accounting_is_closed`
及领域文档正例与三个编译失败反例。按 §5 验收 AC-112、AC-113、AC-114。
开发门禁按模式保留的规模与第二用户检查由远端实际执行。第二用户证据限于已测对端在读取帧前被拒，
未单独证明产品端点拒绝连接的具体错误码。原始日志、失败更正、逐项回读及恢复记录按阶段留在本机
`target/local-route.nye3ieue/` 和 `target/p15-main.jmUg5QTO/`。

[生命周期记录](../spec/task-lifecycle-records.toml)只将 PLAN_FOUNDATION 记为 DONE，
实施及产品权限均为 NONE。完整 TASK-015 仍为 PENDING。未运行新 LIVE、真实 Run、迁移或发布。
本次证据不覆盖其他未提交改动、执行资格或新的工具链分发。若身份或结果发生冲突，停止依赖该结论，
保留首因及证据，按相应基线反向核对本次记账差异，不自动恢复实施权限。
