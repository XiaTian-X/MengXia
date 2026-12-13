# 第三方材料与品牌标识说明

项目的允夏宽松许可仅覆盖许可人有权授权且已纳入采用范围的内容。本文件记录需要单独保留的品牌标识和第三方材料依据；引用、嵌入或随仓库保存这些材料，不改变其原有许可。

## 梦夏品牌图标

README 页首展示的“梦夏 MèngXià”图标单独适用 **《允夏品牌标识展示许可证》**，不纳入项目的《允夏宽松许可证》授权范围。根据 夏 Xià 于 2026 年 12 月 13 日发布的[使用声明](https://github.com/XiaTian-X/xia-logo/blob/bf4b947a81aa528db1d85ff9a469ea1c0b824e30/README.md#使用声明)，基准版和本次选用版均为 `2026.12.12`。

- 许可人及公开署名为 **夏 Xià**（个人）。使用声明允许 MengXia 官方项目用对应标志标识自身。
- [梦夏 r1 主标志](https://github.com/XiaTian-X/xia-logo/blob/68cef3f5ecb9789096b37f6aa6295c9aea0de72e/mengxia/latest/mengxia-primary-latest.svg)为 `primary` 彩色横版。2026 年 12 月 13 日核对时，README 引用的 `latest` 图样与该固定图样字节一致。
- README 依照[梦夏 r1 使用指南](https://github.com/XiaTian-X/xia-logo/blob/68cef3f5ecb9789096b37f6aa6295c9aea0de72e/mengxia/releases/r1/guide.md)以 380 px 宽度展示，保留原图比例、底板与配色。
- 接收者可在原授权范围内完整选用 [`2026.12.12` 版全文](https://github.com/XiaTian-X/xia-logo/blob/bf4b947a81aa528db1d85ff9a469ea1c0b824e30/LICENSE.md)或同一协议（`yunxia-brand-mark-display-license`）的任一后续正式版。同一次使用须完整遵守所选的一版。选版不扩大图样、账号或发行身份的授权范围，也不改变视觉规范或已有补正期限。[正式发布记录](https://github.com/XiaTian-X/YunXia-Agreements/releases/tag/yunxia-brand-mark-display-license/v2026.12.12)
- 依[原使用声明](https://github.com/XiaTian-X/xia-logo/blob/9fc6b19015150a349b5ccae4ca399400c0f3b6aa/README.md#使用声明)和[原许可 `2026.11.30`](https://github.com/XiaTian-X/xia-logo/blob/9fc6b19015150a349b5ccae4ca399400c0f3b6aa/LICENSE.md)取得的有效授权继续按原条件行使。转交历史材料时保留原署名。

核对摘要（SHA-256）：

| 材料 | SHA-256 |
| --- | --- |
| 固定图样 | `ec4fef7114ab8b9cb15a7dc68580883143b9bebf42d18fe95c7369bc0e4e0df3` |
| 品牌标识展示许可基准版及本次选用版 `2026.12.12` | `78502f33eede8fca8849a20302ec707240e6f679299d9bf4d5ab51d0f5dd5a55` |

后续 `latest` 图样发生变化时，应重新核对所指版本与采用声明。展示、转交及项目身份用途依品牌许可和相应声明处理，项目的代码许可不替代这些依据。

## 随仓库保存的第三方源码

`third_party/libsqlite3-sys-0.38.2/` 保留原有许可、版权和来源记录，不以本次项目采用替换其原许可。

| 内容 | 原有依据 |
| --- | --- |
| libsqlite3-sys 0.38.2 包的适用内容 | MIT；Copyright (c) 2014 The rusqlite developers。完整声明见 [原 LICENSE](third_party/libsqlite3-sys-0.38.2/LICENSE)。 |
| SQLite 3.53.4 的 `sqlite3.c` / `sqlite3.h` | 保留源文件中的版权放弃声明及原有说明；仓库来源记录标为 Public-Domain。 |
| 项目随附的来源与修改记录 | 保留 [MENGXIA_PROVENANCE.toml](third_party/libsqlite3-sys-0.38.2/MENGXIA_PROVENANCE.toml) 及目录内现有说明。 |

## 外部依赖和引用

Cargo 依赖、GitHub Actions、开发工具，以及文档链接到的第三方资料，仍依其各自许可和声明处理。`Cargo.toml`、`Cargo.lock` 或工作流中列出依赖，不表示对依赖本体重新授权。

2026-12-13 使用 `yunxia` 0.10.0 与 Cargo locked/offline metadata 核对了根工作区的 **139 个第三方包**；其中 **118 个**出现在 arm64 macOS、全部 feature 的工作区解析图中，包含开发和构建依赖。逐包版本、原许可表达式、核对分支和来源见 [Cargo 依赖许可清单](DEPENDENCY-LICENSES.md)，随包及补证的许可和声明保存在 [licenses/dependencies](licenses/dependencies)。这些副本保留原许可，不纳入项目允夏宽松许可。

除 crate 清单的许可字段外，还保留了 `unicode-ident` 和 `regex-syntax` 的 Unicode 声明，以及 `petgraph` 中仅适用于 Graphosaurus 图像的 CC BY-SA 声明。图像未复制到本项目；图像许可不扩大为整个 crate 的代码许可。四个未随 crate 附许可全文的包已按其记录的精确上游提交补入 MIT 原文。

该清单是源码项目的依赖许可记录，不是成品实际携带组件的认定。实际分发依赖源码或编译产物时，应按目标、feature、修改情况及交付内容保留适用声明。现有 [deny.toml](deny.toml) 许可策略本次检查通过；这不替代对实际交付物和各项权利的核对。
