![截图](/2026-12-24_14-53-47.png )

![截图](/2026-12-24_14-54-05.png )


# fpassword 开发文档

## 1. 项目概述

`fpassword` 是一款面向 Linux 桌面环境的本地密码管理器，使用 Rust 编写，目标运行环境为 Ubuntu 20.04（glibc 2.31）及兼容旧版 Linux 桌面系统。

核心目标：
- 本地单文件加密存储，不依赖云端
- 主密码解锁，无系统密钥环依赖
- 逐条独立加密，单条损坏不影响其余条目
- 自动锁定与剪贴板自动清理
- 支持分组、搜索、导入、密码生成器
- 界面主题、字体大小、语言可在设置中调整

---

## 2. 技术选型

| 项目 | 选型 | 说明 |
|---|---|---|
| 语言 | Rust 2021 Edition | 单二进制，无运行时依赖 |
| GUI 框架 | `eframe` / `egui` 0.28 | 使用 `glow` 后端，兼容 X11/Wayland |
| 表格组件 | `egui_extras` 0.28（`svg` 特性） | 提供 `TableBuilder` 与 SVG 光栅化 |
| 图标 | 内嵌 SVG（`bytes://*.svg`） | 不依赖外部资源文件 |
| KDF | Argon2id | 内存 64MB，t=3，lanes=1 |
| 对称加密 | AES-256-GCM | 每条记录独立随机 nonce |
| 随机数 | `rand` + 系统熵源 | 盐 32 字节，nonce 12 字节 |
| 内存安全 | `zeroize` | 锁定/退出时清零密钥与密码 |
| 序列化 | `serde` + `serde_json` | 记录先 JSON 再加密 |
| 导入 | `csv` + `serde_json` | 通用 CSV 与 JSON |
| 剪贴板 | `arboard` | 复制密码 30 秒后自动清空 |
| 配置目录 | `dirs` | `~/.config/fpassword/config.json` |
| 数据目录 | `dirs` | `~/.local/share/fpassword/vault.pwm` |

> 曾评估 GTK3、Tauri v1、GPUI、Rune 等方案，最终因兼容性、构建稳定性、API 成熟度选择 egui。

---

## 3. 目录结构

```text
fpassword/
├── Cargo.toml
├── Cargo.lock
└── src/
	├── main.rs
	├── crypto.rs       # Argon2id, AES-256-GCM, zeroize
	├── vault.rs        # 单文件二进制格式, 加密条目
	├── model.rs        # 数据结构: Entry, Group
	├── config.rs       # 配置: 语言, 自动锁定时间
	├── i18n.rs         # 界面语言
	├── importer.rs     # CSV / JSON 导入
	├── password_gen.rs # 密码生成器, 强度提示
	├── clipboard.rs    # 剪贴板 30秒清空
	└── app/
	    ├── mod.rs        # 声明子模块 + 重导出 PwmApp
	    ├── state.rs      # PwmApp 结构与所有辅助状态类型
	    ├── actions.rs    # 业务动作（解锁/保存/复制/导入/锁定）
	    ├── ui.rs         # eframe::App 实现 + 主界面渲染
	    ├── dialogs.rs    # 各对话框渲染函数
	    └── util.rs       # 字体加载、vault 路径、菜单动作枚举
```

---

## 4. 模块职责

| 模块 | 职责 |
|---|---|
| `main.rs` | 加载配置、设置语言、创建 eframe 窗口并启动 `PwmApp` |
| `crypto.rs` | Argon2id 密钥派生、AES-256-GCM 加密/解密、随机数 |
| `model.rs` | `Group`、`Entry`、`Record` 数据结构与 ID 生成 |
| `vault.rs` | 单文件密码库读写、头部解析、原子保存、改密、锁定 |
| `config.rs` | 配置加载/保存（语言、自动锁定、主题、字体大小） |
| `i18n.rs` | 中英文文案表与运行时语言切换 |
| `password_gen.rs` | 密码生成器与强度评估 |
| `importer.rs` | CSV 自动列映射解析、JSON 导入 |
| `clipboard.rs` | 敏感复制、普通复制、剪贴板条件清空 |
| `validation.rs` | 所有表单输入校验，返回 i18n 键 |
| `app/state.rs` | `PwmApp` 主状态与对话框状态结构 |
| `app/actions.rs` | 业务动作：解锁、创建、保存、复制、导入、改密、锁定 |
| `app/ui.rs` | `eframe::App` 实现、菜单栏、分组栏、表格、详情面板 |
| `app/dialogs.rs` | 编辑条目、新建分组、设置、改密、导入、删除确认 |
| `app/util.rs` | SVG 图标定义、主题/字体应用、字体加载、路径、自动导入 |

---

## 5. 安全与存储设计

### 5.1 安全模型

- 纯主密码解锁，不接入 libsecret / GNOME Keyring
- Argon2id 派生 32 字节主密钥
- 主密码不落盘，盐随机 32 字节
- AES-256-GCM 认证加密，每条记录独立 nonce
- 头部保存明文的格式版本、KDF 参数、盐、校验块与记录数量
- 单条记录损坏只跳过该条，不影响其他记录
- 保存采用临时文件 + `rename`，实现原子写入
- 锁定与退出时对密钥和内存条目密码调用 `zeroize`
- 复制密码后 30 秒自动清空剪贴板（仅当内容未被改写）
- 空闲超时自动锁定，默认 5 分钟，可配置 0–120 分钟，0 表示禁用

### 5.2 密码库文件格式（`vault.pwm`）

小端字节序：


---

## 6. 数据模型

### 6.1 Group

```rust
pub struct Group {
    pub id: String,
    pub name: String,
}
```

分组为一级扁平结构，不支持嵌套。

### 6.2 Entry

```rust
pub struct Entry {
    pub id: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: String,
    pub notes: String,
    pub group_id: Option<String>,
}
```

### 6.3 落盘记录

```rust
#[serde(tag = "kind")]
pub enum Record {
    Group(Group),
    Entry(Entry),
}
```

---

## 7. 功能清单

### 7.1 密码库与条目
- 创建新库、解锁已有库
- 新建/编辑/删除条目，删除前确认
- 分组管理：新建分组、按分组过滤、不嵌套
- 搜索：按标题或用户名模糊匹配
- 条目表格展示：标题、用户名、分组、操作列
- 点击表格行在底部详情面板显示详细信息
- 详情面板高度可鼠标拖动调整，默认 220px，最小 120px，最大窗口高度 70%

### 7.2 密码与生成器
- 可配置长度与字符集（大小写、数字、符号）
- 默认 16 位全字符集
- 密码强度评估：很弱 / 弱 / 中等 / 强 / 很强

### 7.3 剪贴板与 URL
- 复制密码：30 秒后若剪贴板内容未变则清空
- 复制用户名、URL：普通复制，不清空
- 详情区密码可切换显示/隐藏
- URL 点击调用系统浏览器（`xdg-open`），并带复制按钮

### 7.4 导入
- 通用 CSV：根据表头自动识别标题/用户名/密码/URL/备注列
- JSON：数组格式，字段与 `Entry` 对齐
- 不做导出

### 7.5 设置
- 自动锁定时间：0–120 分钟
- 界面语言：中文 / English，实时切换
- 主题：深色 / 浅色 / 跟随系统（当前实现兜底深色）
- 字体大小：10–24，实时应用到 Body/Button/Small/Heading/Monospace
- 修改主密码：校验后重新派生密钥并全量重加密保存

### 7.6 右键菜单
表格行与详情标题行支持右键：
- 复制用户名
- 复制密码
- 复制 URL
- 编辑
- 删除

---

## 8. 界面与视觉规范

### 8.1 布局
- 顶部工具栏：仅图标按钮，悬停显示功能文字
- 左侧：分组面板，宽度可调，分组项占满宽度、行高 36、间距 8
- 中央：搜索框 + 条目表格，行高 48，表头高 30
- 底部：选中条目详情面板，可拖拽调整高度

### 8.2 图标规范
- 全部使用内嵌 SVG，URI 为 `bytes://*.svg`
- SVG 原始字符串必须使用 `r##"..."##`，避免 `fill="#fff"` 中的 `"#` 提前结束字符串
- 图标通过 `icon_image_tinted` 按当前主题着色：
  - 深色主题：近白色 `rgb(240,245,250)`
  - 浅色主题：深色 `rgb(20,25,30)`
- 工具栏按钮使用 `icon_only_button`，尺寸约 32×26/28，带悬停文字
- 对话框与详情按钮使用 `icon_button`，图标 + 文字

### 8.3 表单
- 所有表单使用 `egui::Grid` 两列对齐
- 解锁、编辑条目、新建分组、设置、修改主密码、导入均采用 Grid
- 错误信息统一以红色文字显示在表单内

---

## 9. 配置与国际化

### 9.1 配置文件

路径：`~/.config/fpassword/config.json`

```json
{
  "language": "zh",
  "auto_lock_minutes": 5,
  "theme": "dark",
  "font_size": 14.0
}
```

### 9.2 语言
- `i18n::set_language("zh" | "en")`
- `i18n::t(key)` 返回当前语言文案
- 语言切换即时生效，并写入配置

### 9.3 字体
- 启动时尝试加载系统中文字体：
  - `/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc`
  - `/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc`
  - `/usr/share/fonts/truetype/wqy/wqy-microhei.ttc`
  - `/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc`
- 未找到则使用 egui 默认字体

---

## 10. 输入校验规则

所有校验集中在 `src/validation.rs`，失败返回 i18n 键：

| 表单 | 规则 |
|---|---|
| 解锁 | 密码非空 |
| 创建库 | 非空、至少 8 字符、两次一致 |
| 修改主密码 | 非空、至少 8 字符、两次一致 |
| 条目 | 标题非空且 ≤200；密码非空且 ≤1000；URL 合法或为空；备注 ≤5000 |
| URL | 允许空；非空不能含空白/控制字符；支持 http/https/ftp；无协议时需含 `.` 或为 localhost |
| 分组 | 非空、≤50 字符、不重名 |
| 导入 | 路径非空、文件存在且是文件 |
| 设置 | 自动锁定 0–120、字体 10–24、主题/语言枚举合法 |

---

## 11. 构建与运行

### 11.1 系统依赖（Ubuntu 20.04）

```bash
sudo apt update
sudo apt install -y build-essential pkg-config \
    libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libxkbcommon-dev libssl-dev \
    libx11-dev libxi-dev libxcursor-dev libxrandr-dev \
    libwayland-dev \
    fonts-noto-cjk xdg-utils
```

> `fonts-noto-cjk` 用于中文显示；`xdg-utils` 用于 `xdg-open` 打开 URL。

### 11.2 Rust 工具链

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

### 11.3 构建

```bash
cargo clean
cargo build --release
```

运行：

```bash
./target/release/fpassword
```

### 11.4 关键构建约束

- **不要在 musl 目标上静态构建**：`eframe` 依赖 `glutin`/`libloading` 动态加载系统图形库，musl 静态链接会出现 `dlerror` 重复定义和 `dlopen` 桩问题。
- **不要使用 `[profile.release] rustflags`**：需要 unstable `profile-rustflags`，stable 工具链会报解析错误。
- 在 Ubuntu 20.04 或兼容旧 glibc 环境中使用默认 `x86_64-unknown-linux-gnu` 构建即可。

---

## 12. 开发规范与避坑记录

### 12.1 代码规范
- 业务逻辑放 `actions.rs`，UI 渲染放 `ui.rs`/`dialogs.rs`
- 输入校验统一在 `validation.rs`
- 修改状态后确保 `last_activity` 更新
- 敏感数据释放时使用 `zeroize`

### 12.2 egui 0.28 已知坑
- `Context` 无 `set_theme` / `system_theme`，主题通过 `set_visuals` 设置
- 不要把 `Theme` 根路径用于 0.28，避免版本差异
- `ui.horizontal(...)` 返回 `InnerResponse`，右键菜单需用 `.response.context_menu(...)`
- SVG 字符串用 `r##"..."##`，避免 `"#` 截断
- `TopBottomPanel::bottom` 需 `.resizable(true)` 才能拖动高度
- 动态图标颜色通过 `.tint(...)` 实现，并随深浅主题切换

### 12.3 加密格式坑
- 校验块长度必须精确为 `NONCE_LEN + plaintext.len() + TAG_LEN`
- 曾因 `VERIFIER_LEN` 多算 2 字节导致空库被误判“文件过短或已损坏”
- 修复后空库文件大小至少为 104 字节

---

## 13. 已知限制与后续方向

当前限制：
- 不做导出
- 不支持自定义字段与 TOTP
- 分组不支持嵌套
- “跟随系统主题”当前以深色兜底
- 无多库/多用户
- 无自动更新与安装包

后续可扩展：
- 加密导出/备份文件
- TOTP 与自定义字段
- AppImage 打包
- 更精细的系统主题检测
- 内存锁定与更多运行时防护
- 条目历史版本与回收站

---

## 14. 快速排障

| 现象 | 原因 | 处理 |
|---|---|---|
| `failed to parse manifest ... profile-rustflags` | 在 `[profile.release]` 写了 `rustflags` | 删除该配置，不用 nightly profile |
| `linking with cc failed` + `dlerror`/`dlopen` | 使用 musl 静态链接 | 改用默认 GNU 目标，在 Ubuntu 20.04 构建 |
| `Theme` 找不到 / `set_theme` 不存在 | egui 0.28 API 差异 | 使用 `ctx.set_visuals(Visuals::dark/light())` |
| SVG 报 `found "><path` | `r#"` 被 `fill="#fff"` 截断 | 改为 `r##"..."##` |
| 解锁报“文件过短或已损坏” | 旧 `VERIFIER_LEN` 计算错误 | 使用 `NONCE_LEN + 12 + TAG_LEN` |
| 中文显示方块 | 系统无中文字体 | 安装 `fonts-noto-cjk` 或文泉驿 |
| 点击 URL 无反应 | 缺 `xdg-open` | 安装 `xdg-utils` |

---

