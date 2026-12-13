# Cargo 依赖许可清单

2026 年 12 月 13 日使用 `yunxia` 0.10.0 和 Cargo 的 locked/offline metadata 格式 1 核对了依赖清单。解析过程未执行项目构建脚本。本次更新 serde_json、serde、serde_core、serde_derive 和 pin-project-lite，依赖关系保持不变。详见[安全修复记录](docs/development/serde-security-update-2026-12-13.md)。

## 核对范围

- 根工作区锁定图：157 个包，其中 18 个项目成员、139 个第三方包（138 个 registry 包和 1 个本地替换包）。
- `aarch64-apple-darwin`、`--all-features` 的工作区解析图：136 个包，其中 118 个第三方包；包含开发和构建依赖，不等同于成品实际携带的组件。
- 其余 21 个第三方包属于未被该平台解析图选入的锁定项；列出它们不代表新增平台支持。
- 静态扫描提示 `cargo_source_overrides_require_resolution`。Cargo metadata 已确认 `libsqlite3-sys 0.38.2` 使用仓库的 `third_party/libsqlite3-sys-0.38.2/`；保留静态提示及解析依据，不把替换包误认为原 registry 产物。

所有依赖继续使用其原许可，项目的允夏许可不覆盖依赖本体。表内“核对分支”是此次核对采用的上游许可选项；保留上游提供的其他有效选项与完整声明。历史 `/` 写法在“原声明”列原样保留。

## 许可文本与特殊范围

- 138 个 registry 包的本地 `.crate` 字节均与 `Cargo.lock` 的 SHA-256 一致；随包许可和声明按原字节保留。
- `jsonschema-regex`、`jsonschema-value`、`uuid-simd`、`vsimd` 的包内未附许可全文；已根据包内 `.cargo_vcs_info.json` 指定的精确提交，从对应上游仓库补入 MIT 原文。固定来源链接和摘要见下表及 JSON 清单。
- `r-efi` 的 MIT 全文及署名在 `AUTHORS` 中，两个版本均已保留；此次选择 MIT，不把多选表达式误作必须同时适用 LGPL。
- `unicode-ident` 须同时保留 Unicode-3.0 声明；`regex-syntax` 的 Unicode 数据表另有 1991–2018 Unicode 声明，也已保留。
- `petgraph` 的 Graphosaurus 图像使用 CC BY-SA 4.0；本次只保留其范围声明，未复制这些图像，不将图像许可扩大到整个代码包。
- `num-cmp` 的原文还含公有领域奉献、CC0 后备安排与 MIT/Apache 选项；原文完整保留，表内采用 MIT 路径。

现有 `deny.toml` 的许可策略检查结果为 `licenses ok`。该检查及本清单核对的是声明、许可分支和来源文本，不是对全部著作权、专利、实际组合方式或未来成品交付的认证。品牌图标另见[第三方与品牌说明](THIRD-PARTY-NOTICES.md#梦夏品牌图标)。

## 按包索引

“直接”表示至少一个工作区成员直接声明该包；其余为传递依赖。“macOS”表示出现在上述工作区解析图中，不表示一定随最终程序分发。

| 包 / 版本 | 关系 | 解析范围 | 原声明 | 核对分支 | 许可与声明原文 |
| --- | --- | --- | --- | --- | --- |
| `ahash 0.8.12` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/ahash-0.8.12/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/ahash-0.8.12/LICENSE-MIT) |
| `aho-corasick 1.1.5` | 传递 | macOS | `Unlicense OR MIT` | `MIT` | [COPYING](licenses/dependencies/aho-corasick-1.1.5/COPYING) · [LICENSE-MIT](licenses/dependencies/aho-corasick-1.1.5/LICENSE-MIT) · [UNLICENSE](licenses/dependencies/aho-corasick-1.1.5/UNLICENSE) |
| `allocator-api2 0.2.21` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/allocator-api2-0.2.21/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/allocator-api2-0.2.21/LICENSE-MIT) |
| `anyhow 1.0.104` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/anyhow-1.0.104/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/anyhow-1.0.104/LICENSE-MIT) |
| `autocfg 1.5.1` | 传递 | macOS | `Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/autocfg-1.5.1/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/autocfg-1.5.1/LICENSE-MIT) |
| `bit-set 0.8.0` | 传递 | macOS | `Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/bit-set-0.8.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/bit-set-0.8.0/LICENSE-MIT) |
| `bit-vec 0.8.0` | 传递 | macOS | `Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/bit-vec-0.8.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/bit-vec-0.8.0/LICENSE-MIT) |
| `bitflags 2.13.1` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/bitflags-2.13.1/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/bitflags-2.13.1/LICENSE-MIT) |
| `block-buffer 0.12.1` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/block-buffer-0.12.1/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/block-buffer-0.12.1/LICENSE-MIT) |
| `borrow-or-share 0.2.4` | 传递 | macOS | `MIT-0` | `MIT-0` | [LICENSE](licenses/dependencies/borrow-or-share-0.2.4/LICENSE) |
| `bumpalo 3.20.3` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/bumpalo-3.20.3/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/bumpalo-3.20.3/LICENSE-MIT) |
| `bytecount 0.6.9` | 传递 | macOS | `Apache-2.0/MIT` | `MIT` | [LICENSE.Apache2](licenses/dependencies/bytecount-0.6.9/LICENSE.Apache2) · [LICENSE.MIT](licenses/dependencies/bytecount-0.6.9/LICENSE.MIT) |
| `bytes 1.12.1` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/bytes-1.12.1/LICENSE) |
| `cfg-if 1.0.4` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/cfg-if-1.0.4/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/cfg-if-1.0.4/LICENSE-MIT) |
| `cpufeatures 0.3.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/cpufeatures-0.3.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/cpufeatures-0.3.0/LICENSE-MIT) |
| `crypto-common 0.2.2` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/crypto-common-0.2.2/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/crypto-common-0.2.2/LICENSE-MIT) |
| `data-encoding 2.11.1` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/data-encoding-2.11.1/LICENSE) |
| `deranged 0.5.8` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-Apache](licenses/dependencies/deranged-0.5.8/LICENSE-Apache) · [LICENSE-MIT](licenses/dependencies/deranged-0.5.8/LICENSE-MIT) |
| `digest 0.11.3` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/digest-0.11.3/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/digest-0.11.3/LICENSE-MIT) |
| `either 1.18.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/either-1.18.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/either-1.18.0/LICENSE-MIT) |
| `email_address 0.2.9` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/email_address-0.2.9/LICENSE) |
| `equivalent 1.0.2` | 传递 | macOS | `Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/equivalent-1.0.2/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/equivalent-1.0.2/LICENSE-MIT) |
| `errno 0.3.14` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/errno-0.3.14/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/errno-0.3.14/LICENSE-MIT) |
| `fallible-iterator 0.3.0` | 传递 | macOS | `MIT/Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/fallible-iterator-0.3.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/fallible-iterator-0.3.0/LICENSE-MIT) |
| `fallible-streaming-iterator 0.1.9` | 传递 | macOS | `MIT/Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/fallible-streaming-iterator-0.1.9/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/fallible-streaming-iterator-0.1.9/LICENSE-MIT) |
| `fancy-regex 0.19.1` | 传递 | macOS | `MIT` | `MIT` | [AUTHORS](licenses/dependencies/fancy-regex-0.19.1/AUTHORS) · [LICENSE](licenses/dependencies/fancy-regex-0.19.1/LICENSE) |
| `fastrand 2.5.0` | 传递 | macOS | `Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/fastrand-2.5.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/fastrand-2.5.0/LICENSE-MIT) |
| `fixedbitset 0.5.7` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/fixedbitset-0.5.7/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/fixedbitset-0.5.7/LICENSE-MIT) |
| `fluent-uri 0.4.1` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/fluent-uri-0.4.1/LICENSE) |
| `foldhash 0.1.5` | 传递 | macOS | `Zlib` | `Zlib` | [LICENSE](licenses/dependencies/foldhash-0.1.5/LICENSE) |
| `foldhash 0.2.0` | 传递 | macOS | `Zlib` | `Zlib` | [LICENSE](licenses/dependencies/foldhash-0.2.0/LICENSE) |
| `fraction 0.17.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/fraction-0.17.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/fraction-0.17.0/LICENSE-MIT) |
| `futures-core 0.3.34` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/futures-core-0.3.34/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/futures-core-0.3.34/LICENSE-MIT) |
| `futures-task 0.3.34` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/futures-task-0.3.34/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/futures-task-0.3.34/LICENSE-MIT) |
| `futures-util 0.3.34` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/futures-util-0.3.34/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/futures-util-0.3.34/LICENSE-MIT) |
| `getrandom 0.3.4` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/getrandom-0.3.4/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/getrandom-0.3.4/LICENSE-MIT) |
| `getrandom 0.4.3` | 直接 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/getrandom-0.4.3/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/getrandom-0.4.3/LICENSE-MIT) |
| `hashbrown 0.15.5` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/hashbrown-0.15.5/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/hashbrown-0.15.5/LICENSE-MIT) |
| `hashbrown 0.17.1` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/hashbrown-0.17.1/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/hashbrown-0.17.1/LICENSE-MIT) |
| `heck 0.5.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/heck-0.5.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/heck-0.5.0/LICENSE-MIT) |
| `hybrid-array 0.4.14` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/hybrid-array-0.4.14/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/hybrid-array-0.4.14/LICENSE-MIT) |
| `indexmap 2.14.0` | 传递 | macOS | `Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/indexmap-2.14.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/indexmap-2.14.0/LICENSE-MIT) |
| `itertools 0.14.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/itertools-0.14.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/itertools-0.14.0/LICENSE-MIT) |
| `itoa 1.0.18` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/itoa-1.0.18/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/itoa-1.0.18/LICENSE-MIT) |
| `js-sys 0.3.104` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/js-sys-0.3.104/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/js-sys-0.3.104/LICENSE-MIT) |
| `jsonschema 0.56.0` | 直接 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/jsonschema-0.56.0/LICENSE) |
| `jsonschema-regex 0.56.0` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/jsonschema-regex-0.56.0/LICENSE) · [固定上游](https://github.com/Stranger6667/jsonschema/blob/1e244c994dd81a1feb7801556a813c6bf2d45dad/LICENSE) |
| `jsonschema-value 0.56.0` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/jsonschema-value-0.56.0/LICENSE) · [固定上游](https://github.com/Stranger6667/jsonschema/blob/1e244c994dd81a1feb7801556a813c6bf2d45dad/LICENSE) |
| `libc 0.2.189` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/libc-0.2.189/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/libc-0.2.189/LICENSE-MIT) |
| `libsqlite3-sys 0.38.2` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](third_party/libsqlite3-sys-0.38.2/LICENSE) |
| `linux-raw-sys 0.12.1` | 传递 | 其他锁定项 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT` | [COPYRIGHT](licenses/dependencies/linux-raw-sys-0.12.1/COPYRIGHT) · [LICENSE-APACHE](licenses/dependencies/linux-raw-sys-0.12.1/LICENSE-APACHE) · [LICENSE-Apache-2.0_WITH_LLVM-exception](licenses/dependencies/linux-raw-sys-0.12.1/LICENSE-Apache-2.0_WITH_LLVM-exception) · [LICENSE-MIT](licenses/dependencies/linux-raw-sys-0.12.1/LICENSE-MIT) |
| `lock_api 0.4.14` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/lock_api-0.4.14/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/lock_api-0.4.14/LICENSE-MIT) |
| `log 0.4.34` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/log-0.4.34/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/log-0.4.34/LICENSE-MIT) |
| `memchr 2.8.3` | 传递 | macOS | `Unlicense OR MIT` | `MIT` | [COPYING](licenses/dependencies/memchr-2.8.3/COPYING) · [LICENSE-MIT](licenses/dependencies/memchr-2.8.3/LICENSE-MIT) · [UNLICENSE](licenses/dependencies/memchr-2.8.3/UNLICENSE) |
| `micromap 0.3.0` | 传递 | macOS | `MIT` | `MIT` | [LICENSE.txt](licenses/dependencies/micromap-0.3.0/LICENSE.txt) |
| `mio 1.2.2` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/mio-1.2.2/LICENSE) |
| `multimap 0.10.1` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/multimap-0.10.1/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/multimap-0.10.1/LICENSE-MIT) |
| `num 0.4.3` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/num-0.4.3/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/num-0.4.3/LICENSE-MIT) |
| `num-bigint 0.4.8` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/num-bigint-0.4.8/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/num-bigint-0.4.8/LICENSE-MIT) |
| `num-cmp 0.1.0` | 传递 | macOS | `MIT/Apache-2.0` | `MIT` | [LICENSE.txt](licenses/dependencies/num-cmp-0.1.0/LICENSE.txt) |
| `num-complex 0.4.6` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/num-complex-0.4.6/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/num-complex-0.4.6/LICENSE-MIT) |
| `num-conv 0.2.2` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-Apache](licenses/dependencies/num-conv-0.2.2/LICENSE-Apache) · [LICENSE-MIT](licenses/dependencies/num-conv-0.2.2/LICENSE-MIT) |
| `num-integer 0.1.47` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/num-integer-0.1.47/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/num-integer-0.1.47/LICENSE-MIT) |
| `num-iter 0.1.46` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/num-iter-0.1.46/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/num-iter-0.1.46/LICENSE-MIT) |
| `num-rational 0.4.2` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/num-rational-0.4.2/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/num-rational-0.4.2/LICENSE-MIT) |
| `num-traits 0.2.19` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/num-traits-0.2.19/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/num-traits-0.2.19/LICENSE-MIT) |
| `once_cell 1.21.4` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/once_cell-1.21.4/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/once_cell-1.21.4/LICENSE-MIT) |
| `outref 0.5.2` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/outref-0.5.2/LICENSE) |
| `parking_lot 0.12.5` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/parking_lot-0.12.5/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/parking_lot-0.12.5/LICENSE-MIT) |
| `parking_lot_core 0.9.12` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/parking_lot_core-0.9.12/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/parking_lot_core-0.9.12/LICENSE-MIT) |
| `percent-encoding 2.3.2` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/percent-encoding-2.3.2/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/percent-encoding-2.3.2/LICENSE-MIT) |
| `petgraph 0.8.3` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/petgraph-0.8.3/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/petgraph-0.8.3/LICENSE-MIT) · [assets/images/LICENSE.md](licenses/dependencies/petgraph-0.8.3/assets/images/LICENSE.md) |
| `pin-project-lite 0.2.19` | 传递 | macOS | `Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/pin-project-lite-0.2.19/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/pin-project-lite-0.2.19/LICENSE-MIT) |
| `powerfmt 0.2.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-Apache](licenses/dependencies/powerfmt-0.2.0/LICENSE-Apache) · [LICENSE-MIT](licenses/dependencies/powerfmt-0.2.0/LICENSE-MIT) |
| `ppv-lite86 0.2.21` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/ppv-lite86-0.2.21/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/ppv-lite86-0.2.21/LICENSE-MIT) |
| `proc-macro2 1.0.107` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/proc-macro2-1.0.107/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/proc-macro2-1.0.107/LICENSE-MIT) |
| `proptest 1.11.0` | 直接 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/proptest-1.11.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/proptest-1.11.0/LICENSE-MIT) |
| `prost 0.14.4` | 直接 | macOS | `Apache-2.0` | `Apache-2.0` | [LICENSE](licenses/dependencies/prost-0.14.4/LICENSE) |
| `prost-build 0.14.4` | 直接 | macOS | `Apache-2.0` | `Apache-2.0` | [LICENSE](licenses/dependencies/prost-build-0.14.4/LICENSE) |
| `prost-derive 0.14.4` | 传递 | macOS | `Apache-2.0` | `Apache-2.0` | [LICENSE](licenses/dependencies/prost-derive-0.14.4/LICENSE) |
| `prost-types 0.14.4` | 直接 | macOS | `Apache-2.0` | `Apache-2.0` | [LICENSE](licenses/dependencies/prost-types-0.14.4/LICENSE) |
| `quote 1.0.47` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/quote-1.0.47/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/quote-1.0.47/LICENSE-MIT) |
| `r-efi 5.3.0` | 传递 | 其他锁定项 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | `MIT` | [AUTHORS](licenses/dependencies/r-efi-5.3.0/AUTHORS) |
| `r-efi 6.0.0` | 传递 | 其他锁定项 | `MIT OR Apache-2.0 OR LGPL-2.1-or-later` | `MIT` | [AUTHORS](licenses/dependencies/r-efi-6.0.0/AUTHORS) |
| `rand 0.9.5` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [COPYRIGHT](licenses/dependencies/rand-0.9.5/COPYRIGHT) · [LICENSE-APACHE](licenses/dependencies/rand-0.9.5/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/rand-0.9.5/LICENSE-MIT) |
| `rand_chacha 0.9.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [COPYRIGHT](licenses/dependencies/rand_chacha-0.9.0/COPYRIGHT) · [LICENSE-APACHE](licenses/dependencies/rand_chacha-0.9.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/rand_chacha-0.9.0/LICENSE-MIT) |
| `rand_core 0.9.5` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [COPYRIGHT](licenses/dependencies/rand_core-0.9.5/COPYRIGHT) · [LICENSE-APACHE](licenses/dependencies/rand_core-0.9.5/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/rand_core-0.9.5/LICENSE-MIT) |
| `rand_xorshift 0.4.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [COPYRIGHT](licenses/dependencies/rand_xorshift-0.4.0/COPYRIGHT) · [LICENSE-APACHE](licenses/dependencies/rand_xorshift-0.4.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/rand_xorshift-0.4.0/LICENSE-MIT) |
| `redox_syscall 0.5.18` | 传递 | 其他锁定项 | `MIT` | `MIT` | [LICENSE](licenses/dependencies/redox_syscall-0.5.18/LICENSE) |
| `ref-cast 1.0.27` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/ref-cast-1.0.27/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/ref-cast-1.0.27/LICENSE-MIT) |
| `ref-cast-impl 1.0.27` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/ref-cast-impl-1.0.27/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/ref-cast-impl-1.0.27/LICENSE-MIT) |
| `referencing 0.56.0` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/referencing-0.56.0/LICENSE) |
| `regex 1.13.1` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/regex-1.13.1/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/regex-1.13.1/LICENSE-MIT) |
| `regex-automata 0.4.18` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/regex-automata-0.4.18/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/regex-automata-0.4.18/LICENSE-MIT) |
| `regex-syntax 0.8.11` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/regex-syntax-0.8.11/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/regex-syntax-0.8.11/LICENSE-MIT) · [src/unicode_tables/LICENSE-UNICODE](licenses/dependencies/regex-syntax-0.8.11/src/unicode_tables/LICENSE-UNICODE) |
| `rusqlite 0.40.2` | 直接 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/rusqlite-0.40.2/LICENSE) |
| `rustix 1.1.6` | 直接 | macOS | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT` | [COPYRIGHT](licenses/dependencies/rustix-1.1.6/COPYRIGHT) · [LICENSE-APACHE](licenses/dependencies/rustix-1.1.6/LICENSE-APACHE) · [LICENSE-Apache-2.0_WITH_LLVM-exception](licenses/dependencies/rustix-1.1.6/LICENSE-Apache-2.0_WITH_LLVM-exception) · [LICENSE-MIT](licenses/dependencies/rustix-1.1.6/LICENSE-MIT) |
| `rustversion 1.0.23` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/rustversion-1.0.23/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/rustversion-1.0.23/LICENSE-MIT) |
| `scopeguard 1.2.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/scopeguard-1.2.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/scopeguard-1.2.0/LICENSE-MIT) |
| `semver 1.0.28` | 直接 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/semver-1.0.28/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/semver-1.0.28/LICENSE-MIT) |
| `serde 1.0.230` | 直接 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/serde-1.0.230/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/serde-1.0.230/LICENSE-MIT) |
| `serde_core 1.0.230` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/serde_core-1.0.230/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/serde_core-1.0.230/LICENSE-MIT) |
| `serde_derive 1.0.230` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/serde_derive-1.0.230/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/serde_derive-1.0.230/LICENSE-MIT) |
| `serde_json 1.0.157` | 直接 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/serde_json-1.0.157/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/serde_json-1.0.157/LICENSE-MIT) |
| `sha2 0.11.0` | 直接 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/sha2-0.11.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/sha2-0.11.0/LICENSE-MIT) |
| `signal-hook-registry 1.4.8` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/signal-hook-registry-1.4.8/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/signal-hook-registry-1.4.8/LICENSE-MIT) |
| `slab 0.4.12` | 传递 | 其他锁定项 | `MIT` | `MIT` | [LICENSE](licenses/dependencies/slab-0.4.12/LICENSE) |
| `smallvec 1.15.2` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/smallvec-1.15.2/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/smallvec-1.15.2/LICENSE-MIT) |
| `socket2 0.6.5` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/socket2-0.6.5/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/socket2-0.6.5/LICENSE-MIT) |
| `strum 0.28.0` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/strum-0.28.0/LICENSE) |
| `strum_macros 0.28.0` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/strum_macros-0.28.0/LICENSE) |
| `syn 2.0.119` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/syn-2.0.119/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/syn-2.0.119/LICENSE-MIT) |
| `syn 3.0.3` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/syn-3.0.3/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/syn-3.0.3/LICENSE-MIT) |
| `tempfile 3.27.0` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/tempfile-3.27.0/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/tempfile-3.27.0/LICENSE-MIT) |
| `time 0.3.55` | 直接 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-Apache](licenses/dependencies/time-0.3.55/LICENSE-Apache) · [LICENSE-MIT](licenses/dependencies/time-0.3.55/LICENSE-MIT) |
| `time-core 0.1.9` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-Apache](licenses/dependencies/time-core-0.1.9/LICENSE-Apache) · [LICENSE-MIT](licenses/dependencies/time-core-0.1.9/LICENSE-MIT) |
| `time-macros 0.2.32` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-Apache](licenses/dependencies/time-macros-0.2.32/LICENSE-Apache) · [LICENSE-MIT](licenses/dependencies/time-macros-0.2.32/LICENSE-MIT) |
| `tokio 1.53.3` | 直接 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/tokio-1.53.3/LICENSE) |
| `tokio-macros 2.7.2` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/tokio-macros-2.7.2/LICENSE) |
| `typenum 1.20.1` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE](licenses/dependencies/typenum-1.20.1/LICENSE) · [LICENSE-APACHE](licenses/dependencies/typenum-1.20.1/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/typenum-1.20.1/LICENSE-MIT) |
| `unarray 0.1.4` | 传递 | macOS | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/unarray-0.1.4/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/unarray-0.1.4/LICENSE-MIT) |
| `unicode-general-category 1.1.0` | 传递 | macOS | `Apache-2.0` | `Apache-2.0` | [LICENSE](licenses/dependencies/unicode-general-category-1.1.0/LICENSE) |
| `unicode-ident 1.0.24` | 传递 | macOS | `(MIT OR Apache-2.0) AND Unicode-3.0` | `MIT AND Unicode-3.0` | [LICENSE-APACHE](licenses/dependencies/unicode-ident-1.0.24/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/unicode-ident-1.0.24/LICENSE-MIT) · [LICENSE-UNICODE](licenses/dependencies/unicode-ident-1.0.24/LICENSE-UNICODE) |
| `uuid 1.24.1` | 直接 | macOS | `Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/uuid-1.24.1/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/uuid-1.24.1/LICENSE-MIT) |
| `uuid-simd 0.8.0` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/uuid-simd-0.8.0/LICENSE) · [固定上游](https://github.com/Nugine/simd/blob/d74c030d9dc4f3cae02146d1f497ff62726ef09a/LICENSE) |
| `version_check 0.9.5` | 传递 | macOS | `MIT/Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/version_check-0.9.5/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/version_check-0.9.5/LICENSE-MIT) |
| `vsimd 0.8.0` | 传递 | macOS | `MIT` | `MIT` | [LICENSE](licenses/dependencies/vsimd-0.8.0/LICENSE) · [固定上游](https://github.com/Nugine/simd/blob/d74c030d9dc4f3cae02146d1f497ff62726ef09a/LICENSE) |
| `wasi 0.11.1+wasi-snapshot-preview1` | 传递 | 其他锁定项 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/wasi-0.11.1+wasi-snapshot-preview1/LICENSE-APACHE) · [LICENSE-Apache-2.0_WITH_LLVM-exception](licenses/dependencies/wasi-0.11.1+wasi-snapshot-preview1/LICENSE-Apache-2.0_WITH_LLVM-exception) · [LICENSE-MIT](licenses/dependencies/wasi-0.11.1+wasi-snapshot-preview1/LICENSE-MIT) |
| `wasip2 1.0.4+wasi-0.2.12` | 传递 | 其他锁定项 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/wasip2-1.0.4+wasi-0.2.12/LICENSE-APACHE) · [LICENSE-Apache-2.0_WITH_LLVM-exception](licenses/dependencies/wasip2-1.0.4+wasi-0.2.12/LICENSE-Apache-2.0_WITH_LLVM-exception) · [LICENSE-MIT](licenses/dependencies/wasip2-1.0.4+wasi-0.2.12/LICENSE-MIT) |
| `wasm-bindgen 0.2.127` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/wasm-bindgen-0.2.127/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/wasm-bindgen-0.2.127/LICENSE-MIT) |
| `wasm-bindgen-macro 0.2.127` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/wasm-bindgen-macro-0.2.127/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/wasm-bindgen-macro-0.2.127/LICENSE-MIT) |
| `wasm-bindgen-macro-support 0.2.127` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/wasm-bindgen-macro-support-0.2.127/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/wasm-bindgen-macro-support-0.2.127/LICENSE-MIT) |
| `wasm-bindgen-shared 0.2.127` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [LICENSE-APACHE](licenses/dependencies/wasm-bindgen-shared-0.2.127/LICENSE-APACHE) · [LICENSE-MIT](licenses/dependencies/wasm-bindgen-shared-0.2.127/LICENSE-MIT) |
| `windows-link 0.2.1` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [license-apache-2.0](licenses/dependencies/windows-link-0.2.1/license-apache-2.0) · [license-mit](licenses/dependencies/windows-link-0.2.1/license-mit) |
| `windows-sys 0.61.2` | 传递 | 其他锁定项 | `MIT OR Apache-2.0` | `MIT` | [license-apache-2.0](licenses/dependencies/windows-sys-0.61.2/license-apache-2.0) · [license-mit](licenses/dependencies/windows-sys-0.61.2/license-mit) |
| `wit-bindgen 0.57.1` | 传递 | 其他锁定项 | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/wit-bindgen-0.57.1/LICENSE-APACHE) · [LICENSE-Apache-2.0_WITH_LLVM-exception](licenses/dependencies/wit-bindgen-0.57.1/LICENSE-Apache-2.0_WITH_LLVM-exception) · [LICENSE-MIT](licenses/dependencies/wit-bindgen-0.57.1/LICENSE-MIT) |
| `zerocopy 0.8.56` | 传递 | macOS | `BSD-2-Clause OR Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/zerocopy-0.8.56/LICENSE-APACHE) · [LICENSE-BSD](licenses/dependencies/zerocopy-0.8.56/LICENSE-BSD) · [LICENSE-MIT](licenses/dependencies/zerocopy-0.8.56/LICENSE-MIT) |
| `zerocopy-derive 0.8.56` | 传递 | 其他锁定项 | `BSD-2-Clause OR Apache-2.0 OR MIT` | `MIT` | [LICENSE-APACHE](licenses/dependencies/zerocopy-derive-0.8.56/LICENSE-APACHE) · [LICENSE-BSD](licenses/dependencies/zerocopy-derive-0.8.56/LICENSE-BSD) · [LICENSE-MIT](licenses/dependencies/zerocopy-derive-0.8.56/LICENSE-MIT) |
| `zmij 1.0.23` | 传递 | macOS | `MIT` | `MIT` | [LICENSE-MIT](licenses/dependencies/zmij-1.0.23/LICENSE-MIT) |

机器可读的来源、版本、许可字段、逐文件 SHA-256 和导出参数见 [manifest.json](licenses/dependencies/manifest.json)。原始 Cargo metadata 与工具报告保存在私有 `.yunxia/` 中，不进入公开交付。

## 交付边界

这里补充的是源码项目的依赖许可记录和声明原文，未复制所有依赖源码、生成二进制或制作发布包。实际交付编译产物时，仍须按所用目标、feature、修改情况和实际包含的材料核对署名、NOTICE、许可全文及其他适用义务。GitHub Actions、开发工具和外部文档不属于本 Cargo 清单。
