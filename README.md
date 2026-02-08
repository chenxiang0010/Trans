# Trans

基于 `gpui` + `gpui-component` 的 Windows 输入翻译应用。

## 当前功能

- 仅保留输入翻译（支持多引擎）
- 翻译引擎下拉切换：`caiyun`（默认）、`tencent`、`volcengine`、`youdao`
- 会记住上次选择的翻译引擎（配置文件：`%APPDATA%\Trans\settings.json`）
- 提供“重置设置”按钮，可一键恢复默认引擎 `caiyun`

## 代码结构

- `src/main.rs`：应用入口、窗口/托盘/热键/单实例管理
- `src/runtime/`：运行时模块
  - `src/runtime/app.rs`：应用启动与事件循环
  - `src/runtime/window.rs`：窗口打开/聚焦与置顶、隐藏
  - `src/runtime/hotkey.rs`：全局快捷键注册
  - `src/runtime/single_instance.rs`：单实例互斥
  - `src/runtime/tray/`：托盘菜单与图标
- `src/ui/`：翻译窗口模块
  - `src/ui/state.rs`：视图状态初始化与基础工具方法
  - `src/ui/actions.rs`：交互事件处理（翻译/切换/重置）
  - `src/ui/render.rs`：UI 渲染逻辑
  - `src/ui/options.rs`：语言选项常量
- `src/translator/`：翻译引擎模块
  - `src/translator/dispatch.rs`：引擎分发入口
  - `src/translator/settings.rs`：引擎配置持久化
  - `src/translator/lang.rs`：语言归一化与映射
  - `src/translator/utils.rs`：通用工具函数
  - `src/translator/providers/`：各引擎实现（彩云/腾讯/火山/有道）
- 程序启动后默认驻留系统托盘
- 托盘右键菜单仅有两项：`打开输入翻译`、`退出`
- 保留全局快捷键：`Ctrl+Alt+X`（唤起输入翻译窗口）

## 运行

```bash
cargo run
```

说明：

- 执行 `cargo run` 后不会立即弹出主窗口，这是预期行为
- 请在任务栏托盘图标上右键，点击 `打开输入翻译` 打开输入翻译窗口
- 或直接按 `Ctrl+Alt+X` 唤起输入翻译窗口
- 点击托盘菜单 `退出` 可完全退出程序
- 点击窗口右上角关闭按钮会隐藏到托盘，不会退出程序

## 打包（可选）

```bash
cargo build --release
```

可执行文件路径：`target/release/Trans.exe`

发布目录请同时放置图标文件：

```powershell
New-Item -ItemType Directory -Force target/release/assets | Out-Null
Copy-Item assets/app.ico target/release/assets/app.ico -Force
```

图标说明：

- `build.rs` 使用 `winresource` 将 `assets/app.ico` 嵌入到 `Trans.exe`（窗口/任务栏图标）
- 托盘图标也读取 `assets/app.ico`，请确保发布时保留：`target/release/assets/app.ico`
