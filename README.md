# 小水滴·个人版（WaterWidget 个人改版）

小水滴·个人版是 l77788 基于开源项目 WaterWidget 修改的自用 Android 客户端。它使用独立包名 `com.l77788.waterwidget` 与独立签名，可与上游原版、社区个人版共存安装。

> 非官方项目，与慧生活798服务提供方无关。请仅使用你本人有权访问的账户和设备，并遵守相关服务规则。

## 个人版说明

- 个人版基线：`wasdwx/life-798` 的 `personal/main` 分支 v5.6.2（MIT License）。
- 本仓库保留上游原作者 `nocookies111/life-798` 与社区维护者 `wasdwx/life-798` 的署名与许可证。
- 个人化改动：应用名「小水滴·个人版」、独立包名 `com.l77788.waterwidget`、波奇酱自适应图标（草莓粉→蜜桃橙→晴空青渐变底 + 耳机波奇圆框徽章 + 单色主题图标）、版本 `5.6.2-personal.10`（versionCode 41，《孤独摇滚》三图双主题：暗色「暗夜舞台」用 night-stage 四人舞台合影，明亮「暖灯冬日」用 winter-night 店门暖灯四人，图标用 headphone-evening 耳机波奇特写；共用 Kyant0/AndroidLiquidGlass 液态玻璃并可在设置中自由切换；应用内直接下载更新 APK 并调起系统安装）、独立发布签名、应用内更新检查与仓库链接改指向 `l77788/life-798`。
- 短信登录、设备启停和 App 端积分任务均使用源码中公开的官方 `3.1.11` 协议签名（`OctSignature`/`ProtocolSign`），不依赖隐藏盐值；`SIGN_SALT`、`MINI_SIGN_SALT`、`API_CID` 只在小程序遗留分支和手动导入旧 token 时才会用到。
- 本个人版不保证服务端长期可用或积分到账，请遵守平台规则并自担使用风险。

## 功能

- 饮水设备一键启动，接水结束后通知本次消费与估算水量
- 自动同步设备名称，支持设备别名、快捷移除和控制中心默认设备切换
- 短信登录与账户管理：统一使用官方 App 通道（`3.1.11`）登录，单次登录即可同步和启动设备、钱包充值、开关「使用积分抵扣」并执行积分任务（已移除不可用的支付宝小程序登录）
- 查看校园钱包余额，并通过支付宝完成充值；支持在应用内同步切换服务端「使用积分抵扣」偏好
- 扫描二维码或手动添加设备编号
- 每日签到、积分任务与任务执行记录，通知栏实时显示任务进度与累计积分
- 每日定时运行全部账号任务，自动跳过已切至广告平台服务端回调（SSV）的激励视频任务；提供精确闹钟与后台运行设置入口
- 启动后支持实时轮询设备侧状态，设备本体退出或应用内停止后立即可再次启动并查询结算；通知上的“结束提醒”仍只停止本地监测
- 检查个人版仓库更新，支持自动检查频率与预发布开关，不自动安装 APK
- 诊断日志：请求往返脱敏后记录并轮转，可在设置页一键导出，正式版默认关闭
- 本地优先的今日 / 本月 / 本年消费与预计饮水量统计
- 桌面小部件、设备启动快捷设置磁贴
- 浅色、深色和跟随系统的显示模式

## 运行环境

- Android 13（API 33）及以上
- 仅提供 `arm64-v8a` 安装包，适用于现代 64 位 Android 设备

## 构建

项目采用 Gradle Kotlin DSL、Gradle 9.5、JDK 21、Kotlin 2.4 和 Jetpack Compose。源码通过 Gradle `sourceSets` 直接使用仓库根目录的 `src/main` 和 `src/test`。

### Rust 核心（渐进式重构）

项目已按「Rust 核心 + Kotlin/Compose 界面」完成渐进式重构并合入 `personal/main`（`rust-refactor` 分支已同步）：

- Rust workspace：`rust/Cargo.toml`，核心 crate 为 `rust/water-core`（`cdylib` + `rlib`）。
- JNI 桥：`src/main/kotlin/com/water/widget/RustCore.kt`，对应 Rust 侧 `rust/water-core/src/jni_bridge.rs`。
- 已迁移：3.1.11 协议签名（`oct.rs`/`protocol.rs`）、旧版 MD5 签名（`signer.rs`）、任务合并/过滤/拆轮规划（`mission.rs`）、每日签到与连签奖励规划（`daily_sign_in.rs`）、设备详情/位置解析与错误文案（`device_detail.rs`）、任务请求体与失败分类（`task_protocol.rs`）、多轮任务复查与阻塞键规划（`task_pass.rs`）、账户并发通道划分（`account_planner.rs`）、账单/积分流水饮水消费识别与结算解析（`water_consumption.rs`）、扫码/URL 设备编号解析（`device_id.rs`）、Token 有效性分类（`token_validity.rs`）、手动导入登录信息的平台判定与合并决策（`token_import.rs`）、任务限流调度计算（`rate_limiter.rs`）、应用版本解析/排序、Release 选择与自动检查策略（`app_updates.rs`）、诊断日志脱敏、摘要渲染与登录令牌展示遮罩（`auth_redactor.rs`，详细模式 tagger 通过 JNI 回调 Kotlin）、设备状态分类与局部响应解析（`device_status.rs`）、任务通知栏摘要文案（`task_notification.rs`）、任务运行日志格式化/聚合/账号分组（`task_log.rs`）、任务批次纯状态归约（`task_run.rs`）、饮水量估算格式化（`water_estimate.rs`，与 Java `String.format` 一致的 HALF_UP 舍入）、小部件 HSV 配色与透明度（`widget_palette.rs`，匹配 Kotlin Float 运算）、钱包/充值产品/支付宝回执/积分兑换响应解析与钱包页账号指纹/账号显示名/金额格式化（`wallet.rs`）、本地用水账本去重/撤销/差额补记与日汇总（`usage_ledger.rs`，本地时区日期键通过 JNI 回调 Kotlin `UsageHistoryStore.dayKeyFor`）、任务批次独占租约协调（`task_lease.rs`，账户标识/冲突检测/原子占用/所有者释放，定时释放调度留在 Kotlin）、任务页面状态推导（`task_ui.rs`，可运行账号数/启动条件/摘要/失败标记/账号显示名）、登录页提示与按钮可用状态（`login_ui.rs`）、积分看板状态与流水解析/方向判定/标题清理（`score_ui.rs`，时间文本由 Kotlin 原 `SimpleDateFormat` 预格式化传入）、服务端「使用积分」偏好读写评估/决策/对账（`use_score.rs`）、`IlifeApi` 纯请求/结果辅助（`ilife_request.rs`：充值订单与 useScore 请求体、幂等重试判定、时钟偏移合理性校验、设备启停与收藏结果码映射及错误文案）、接水消费记录列表过滤/去重/排序与支付明细拆分（`water_bill_log.rs`）、诊断日志文件轮转与头部裁剪（`diag_rotation.rs`，文件路径通过 JNI 传入）、账户数据模型设备迁移/记住/选择/别名/移除/显示名/序列化/token 元数据更新（`account.rs`，Java 保留公开字段并作为 JSON 快照适配层）、小部件动作名与任务/积分/用量摘要文案（`widget_text.rs`，RemoteViews 布局与取数仍在 Kotlin）、水务轮询间隔/积分起始时间/启动结果判定与失败详情文案（`water_service.rs`，定时器与前台服务编排留在 Java）、诊断日志重复折叠状态机（`diag_repeat.rs`，60 秒滑动窗口、重复计数补行与重置）、任务今日已完成数统计（`task_done.rs`，按本地零点和 adId 分组计数，零点毫秒由 Kotlin `Calendar` 传入）、主页摘要与账号列表状态推导（`dashboard_ui.rs`，账号/登录文案、钱包积分金额、设备列表、今日/本月/本年用水汇总与账号设备摘要；本地零点由 Kotlin 预计算，本地日期键通过 JNI 回调 `UsageHistoryStore.dayKeyFor`）、定时自动任务补跑计划/分钟钳制/网络恢复宽限判定（`auto_tasks.rs`，`java.time` 的时区/DST 下次运行时间仍留 Kotlin）、接水会话停止权限与陈旧回调预留号守卫（`water_control.rs`，StateFlow 容器仍留 Kotlin）。Kotlin/Java 侧对应类只保留数据类、展示属性、线程安全状态容器与 JSON/JNI 适配。
- Gradle 集成：`cargoBuildHost` 构建 host 动态库供 `testDebugUnitTest` 通过 JNI 调用；`cargoBuildAndroid` 交叉编译 `arm64-v8a` 的 `libwater_core.so` 并在打包时自动打入 APK。`rust/target/` 已忽略。

本地构建 Rust 核心需要：

1. Rust stable 工具链，并安装 Android 目标：`rustup target add aarch64-linux-android`
2. Android NDK `28.2.13676358`（`sdkmanager "ndk;28.2.13676358"`），并设置 `ANDROID_HOME` 或 `ANDROID_SDK_ROOT`
3. `cargo` 位于 `PATH` 中（或通过 `CARGO` 指定）

```bash
# Rust 核心单测
cargo test --manifest-path rust/Cargo.toml

# 可选：单独构建 host / Android 原生库
cargo build --release --manifest-path rust/Cargo.toml
cargo build --release --manifest-path rust/Cargo.toml --target aarch64-linux-android -p water-core
```

> `cargo test` 在 Windows 上需要可写的 `TMP/TEMP`；Gradle 测试会自动构建 host DLL 并传入 `water.core.lib`。

### 配置参数

项目中的 API 地址、签名盐值等信息通过 `secrets.properties` 注入，**不会提交到版本控制**。构建前需手动创建：

1. 复制项目根目录的 `secrets.properties.example` 为 `secrets.properties`
2. 将其中的占位值替换为实际值

```bash
cp secrets.properties.example secrets.properties
# 然后编辑 secrets.properties 填入实际的 API_GATEWAY / SIGN_SALT / MINI_SIGN_SALT / API_CID
```

> **说明**：未配置 `API_GATEWAY` 时项目仍可正常编译，但构建出的 APK 因缺少服务端地址无法连接。个人版只需要在本地 `secrets.properties`（不提交）写入 `API_GATEWAY=https://i.ilife798.com/api/v1`；其余三个值仅用于遗留通道。

App 端登录、设备启停与积分上报已对齐官方 `3.1.11` 协议签名；`SIGN_SALT` / `MINI_SIGN_SALT` 仅保留协议兼容。
GitHub Actions 也需配置同名的 secret；缺少任何发布配置时工作流会在生成正式 APK 前失败。

### 个人版发布规则

Tag 必须等于 `v` 加 `app/build.gradle.kts` 中的 `versionName`，个人版为 `v5.6.2-personal.10`。
带 `-personal.1` 后缀的版本视为预发布；应用内的更新检查读取 `l77788/life-798` 的 Release，忽略草稿及没有就绪 APK 的 release，预发布默认不提示。
GitHub Actions 也会安装 Rust 与 NDK 并运行 `cargo test`、Gradle 单测、lint 和签名构建；本地构建使用 JDK 21、Gradle 9.5、Android SDK（platform 37.0、build-tools 36.0.0）、NDK 28.2 和自有签名密钥。

自动任务默认关闭。在“我的 → 任务与更新”启用并允许精确闹钟后生效；重启只重排闹钟，不直接执行任务。
是否能准时运行仍受系统后台策略影响，可选择解除电池优化。任务不会自动启动饮水设备。

### 构建命令

```bash
# JVM 单元测试
./gradlew testDebugUnitTest

# Debug APK
./gradlew assembleDebug

# 正式 Release（需设置签名环境变量）
./gradlew assembleRelease
```

APK 默认输出位置：

```text
app/build/outputs/apk/debug/app-debug.apk
app/build/outputs/apk/release/app-release.apk
```

## 隐私与数据

应用的账户和设备配置保存在本机。请不要将设备控制登录信息、账户数据或二维码内容分享给他人。

## 致谢与第三方项目

- [miuix](https://github.com/compose-miuix-ui/miuix)：使用 `miuix-ui` 的下拉刷新组件和 `miuix-blur` 的模糊能力，并在应用内适配刷新布局与状态衔接；Apache-2.0 License。
- [QuickieExtended](https://github.com/T8RIN/QuickieExtended)：提供基于 CameraX 与 ML Kit 的二维码扫描能力；MIT License。

上述项目及其代码继续遵循各自的许可证，本项目的 MIT License 不替代其许可证。

## 免责声明

本项目按现状提供，不对可用性、准确性或使用结果作任何保证，使用风险由使用者自行承担。

## 许可证

本项目采用 [MIT License](LICENSE)。
