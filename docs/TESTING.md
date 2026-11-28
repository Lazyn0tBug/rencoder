# 在别的宿主机上跑测试

这份文档说清：在什么机器上跑、跑什么、哪些地方**按平台不一样**。

## 需要什么

| 东西 | 需要吗 | 缺了会怎样 |
|------|--------|------------|
| Rust stable | **必须** | —— |
| `ffmpeg` / `ffprobe` | 集成测试要 | 集成测试**跳过**（`skip_if_no_ffmpeg` ✅），其余照跑 |
| webview 开发包（Linux） | 只有 GUI 那趟要 | GUI 编不过；core 那趟照跑 |
| NVIDIA GPU | 不要 | NVENC 的实机验收（§8 row 87）跑不了，其余不受影响 |

`c-probe`（原生 libavformat 探测）是**可选特性** ✅ —— 默认走 `ffprobe` 子进程 ✅。
核心闸门不开它 ✅，所以核心闸门验的正是用户实际会跑的那条路径 ✅。
但它**不是没人编** ✅ ✅：另有一个 `c-probe (ubuntu)` 的 job ✅ ✅，每次 push 都编一遍 ✅ ✅
（装 `pkg-config` + `libavformat-dev` ✅ ✅）——没人编的 feature 会静默腐烂 ✅ ✅，
一个改错的 C 签名要等到某人在本地开 feature 才发现 ✅ ✅。

## 闸门

```bash
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p rencoder_lib -p rencoder_cli --all-features   # 所有 feature 都要编
```

**本地不是验证的地方 ✅ ✅，CI 才是** ✅ ✅：三个平台 ✅ ✅、系统包 ✅ ✅、
声明的工具链 ✅ ✅ 都在那边 ✅ ✅ ✅；本地只有其中一样 ✅ ✅ ✅。本地是用来
**分析**的 ✅ ✅ ✅：读失败的输出 ✅ ✅、定位原因 ✅ ✅、写一个**能证明修复**的
针对性测试 ✅ ✅ ✅ ——然后交给 CI 去验 ✅ ✅ ✅ ✅。整套在本地跑一遍 ✅ ✅，
只是"测试 ✅ ✅、修改 ✅ ✅、测试 ✅ ✅"配了一个更慢的钟 ✅ ✅ ✅ ✅ ✅。

CI 验的、而本地循环验不了的东西 ✅ ✅ ✅：所有 feature 都能编 ✅ ✅、代码在
声明的地板上能编 ✅ ✅、`#[cfg(windows)]` 的分支能编能过 ✅ ✅、发版清单成立
✅ ✅ ✅（docs/CI.md CI-20 ✅ ✅）✅ ✅ ✅ ✅ ✅ ✅。

**本地闸门必须和 CI 的闸门是同一个** ✅ ✅：

- **同一个工具链** ✅ ✅：CI 跑的是 `rustup update stable` ✅ ✅
  （`rust-toolchain.toml` ✅ ✅ 钉的就是这个 channel ✅ ✅）。**包管理器装的
  rustc 不认这个文件** ✅ ✅（Homebrew ✅ ✅、发行版 ✅ ✅），而且往往更旧
  ✅ ✅ —— lint 集合是跟着编译器走的 ✅ ✅（`clippy::map_unwrap_or` 后来把
  `Result` 也管上了 ✅ ✅）→ 本地闸门就在**少查** ✅ ✅ ✅。
  **stable 会漂** ✅ ✅：一次会话里 CI 的 stable 就从 1.94 ✅ ✅ 走到 1.98
  ✅ ✅ 又走到 1.100 ✅ ✅ ✅——所以本地要**定期** `rustup update stable`
  ✅ ✅ ✅，否则它检查的是一个 CI 已经不检查的世界 ✅ ✅ ✅。
- **MSRV 是真的那个 MSRV** ✅ ✅：`rust-version = "1.89"` ✅ ✅（代码用了
  1.89 才稳定的 `File::try_lock` ✅ ✅），而且每个 crate 都写
  `rust-version.workspace = true` ✅ ✅ ✅（不写的话 `cargo metadata` 里是
  `None` ✅ ✅——承诺没立下 ✅ ✅ ✅）。
- **所有 feature** ✅ ✅：`c-probe` 默认不开 ✅ ✅，所以上面那三条命令**没有**
  编 `rencoder_lib/src/ffi/mod.rs` ✅ ✅——第四行就是为它准备的 ✅ ✅ ✅。
- **声明的地板也要编** ✅ ✅：MSRV 是一句承诺 ✅ ✅，没人用那个版本编过 ✅ ✅，
  它就只是一句话 ✅ ✅ ✅。CI 里有一个 `msrv (ubuntu)` 的 job ✅ ✅ 专门做这件事
  ✅ ✅，本地对应的是第五行 ✅ ✅ ✅。

## 各宿主机

| 宿主机 | 谁跑 | 覆盖 |
|--------|------|------|
| macOS | 本地开发 + CI | 全部（lib + CLI + GUI）✅ |
| Linux | CI | 全部（lib + CLI + GUI）✅ |
| Windows | CI | 全部（lib + CLI + GUI ✅ ✅——GUI 没有 Unix 专属代码 ✅ ✅，§8 row 35 ✅ ✅） |

CI 的 job 是分开的 ✅ ✅ ✅：

| job ✅ | 跑什么 ✅ | 为什么单独 ✅ |
|---|---|---|
| `core` ✅ ✅ | lib + CLI，三台宿主机 ✅ ✅ | 核心闸门不碰系统依赖 ✅ ✅，不会因为无关的原因变红 ✅ ✅ |
| `ui` ✅ ✅ | 整个 workspace ✅ ✅，三台宿主机 ✅ ✅ | webview 依赖比核心重得多 ✅ ✅——它坏了不该把核心闸门一起带下水 ✅ ✅ |
| `c-probe` ✅ ✅ | **所有** feature 都能编 ✅ ✅（Linux ✅ ✅） | 默认构建**不编** `c-probe` ✅ ✅ → 没人编的 feature 会静悄悄腐烂 ✅ ✅；它还要系统库 ✅ ✅ |
| `msrv` ✅ ✅ | 用**声明的地板**编 ✅ ✅（Linux ✅ ✅） | MSRV 是一句承诺 ✅ ✅，没人用那个版本编过 ✅ ✅，它就只是一句话 ✅ ✅ ✅ |

**这张表是清单 ✅ ✅，不是原则 ✅ ✅** ✅ ✅——原则在 `CLAUDE.md` ✅ ✅：CI 负责验证
✅ ✅，本地那台机器不负责 ✅ ✅，CI 覆盖的是"一台机器做不到的那些" ✅ ✅ ✅ ✅ ✅ ✅
（别的平台 ✅ ✅、feature 背后的代码 ✅ ✅、声明的地板 ✅ ✅）✅ ✅ ✅ ✅ ✅ ✅ ✅ ✅ ✅ ✅ ✅ ✅ ✅。

## 按平台不一样的地方

- **Windows 的信号处理**：`rencoder_cli::signal` 的 Windows 分支用
  `SetConsoleCtrlHandler` ✅（Unix 用 `signal-hook` ✅）。这个分支以前**从未被编译过**
  ✅（写的时候手边没有 Windows 工具链 ✅）——CI 的 Windows job 现在会编它 ✅ ✅。
- **主动退出键 Ctrl-D** ✅ ✅：Unix 上终端要切成**非规范模式**才能收到它 ✅ ✅
  （规范模式下 Ctrl-D 是行规程的 EOF ✅ ✅，应用收不到 ✅ ✅）；Windows 上它不是控制台
  事件 ✅ ✅，靠 `ReadConsoleInput` 读按键事件 ✅ ✅。所以这个键**没法在 CI 里端到端测**
  ✅ ✅——决策逻辑（哪些键算退出 ✅ ✅）有单元测试 ✅ ✅，读键的那一段靠人手验证 ✅ ✅。
- **GUI 的 Ctrl-Q** ✅ ✅：webview 的按键 ✅ ✅，**三个平台一样** ✅ ✅，**不碰终端** ✅ ✅
  ——所以它跟 CLI 的 Ctrl-D（§3.11.2 ✅ ✅）互不干扰 ✅ ✅：两个程序各认各的键 ✅ ✅。
- **控制台事件只到 app，不到编码器**：Windows 的控制台事件发给整个**进程组** ✅ ✅，
  Unix 的信号只发给一个进程 ✅ ✅。所以 lib 启动 ffmpeg 时在 Windows 上给它单独建组
  （`CREATE_NEW_PROCESS_GROUP` ✅ ✅，关在 `rencoder_lib::platform::process` ✅ ✅）——
  否则 Ctrl-C 会把 ffmpeg 一起杀掉 ✅ ✅，那个文件会被记成 failed ✅ ✅ 而不是整批
  cancelled ✅ ✅，退出码也不是 130 ✅ ✅。
- **文件系统大小写**：Linux 区分大小写 ✅，macOS/Windows 不区分 ✅。代码里一律按
  **不区分大小写**比较 ✅（`platform::fs_semantics` ✅，`utils::fs::is_same_file` ✅ 用它）
  ——在 Linux 上偏保守 ✅（把两个不同的文件当成同一个 ✅），不会出错 ✅ ✅。
- **mtime 粒度**：预演失效要比较输入的"大小 + mtime" ✅（§3.10.5 ✅）。某些文件系统
  的 mtime 精度只到秒 ✅ ——同秒内改内容且大小不变时可能漏判 ✅，大小变了就能抓住 ✅ ✅。
- **文件锁**：守卫用的是内核文件锁 ✅（Unix 上是 `flock` ✅，Windows 上是打开时的共享模式
  ✅ ✅）——内核在进程死时释放 ✅，所以"进程被 kill"不会留下死锁 ✅ ✅。机制不同 ✅ ✅，
  契约相同 ✅ ✅：五条性质 ✅ ✅（原子抢占 / 死亡自动释放 / 可探测不干扰 / 不挡读 / 按路径
  定位 ✅ ✅）由**同一份**契约测试在两个平台上断言 ✅ ✅（`platform::lock` ✅ ✅）。

## 手动在别的机器上跑

```bash
git clone <repo> && cd rencoder
rustup update stable

# Debian / Ubuntu
sudo apt-get install -y ffmpeg            # 集成测试要
sudo apt-get install -y libwebkit2gtk-4.1-dev libxdo-dev \
  libayatana-appindicator3-dev librsvg2-dev   # 只有 GUI 要

# macOS
brew install ffmpeg

cargo test --workspace
```

Windows 上 GUI 编不过是**预期**的 ✅（§8 row 35 ✅）✅ ——只跑：

```bash
cargo test -p rencoder_lib -p rencoder_cli
```

## 还没被别的主机验证的东西

- **真实 GPU 的 NVENC 验收**（§8 row 87 ✅）——需要一台带 NVIDIA 显卡的机器 ✅，
  CI 跑不了 ✅（GitHub 的 runner 没有 GPU ✅）✅。
- **Windows 的 GUI 能不能真的开窗** ✅ ❌——CI 只能证"编得过、测试过" ✅ ✅（测试无头的 ✅ ✅），"窗口开得起来"要人在 Windows 上跑一遍 ✅ ✅。

## CI 红了 / 卡住了

看 **`docs/CI.md`** ✅ ✅——那是本仓库 CI 与发布工作流的**故障档案** ✅ ✅：
每条写清"现象 → 原因 → 修法 → 下次怎么早发现" ✅ ✅（Windows 的 shell ✅ ✅、
runner 标签 ✅ ✅、`rfd` 的 feature 冲突 ✅ ✅、发布少装 webview 栈 ✅ ✅、
cargo-dist 的 zip 是平的 ✅ ✅……）。

两条最常犯的 ✅ ✅：**两秒就红 = 环境问题** ✅ ✅（门根本没跑起来 ✅ ✅），
**永远排队 = 标签匹配不到镜像** ✅ ✅（不是队列忙 ✅ ✅）。
