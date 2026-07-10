# Trans

基于 `gpui` + `gpui-component` 的 Windows 桌面翻译工具，常驻托盘。

## 功能

- **输入翻译**：停止输入约 0.6s 自动翻译，也可按 `Enter` 或点击「翻译」立即翻译
- **划词翻译**：在任意程序中划选或双击选中文本后，光标旁会弹出翻译图标，点击即取词翻译（可在托盘菜单关闭）；也可选中后直接按 `Ctrl+Alt+Z`
- **多引擎 + 自动降级**：`彩云`（默认）/`腾讯`/`火山`/`有道`，当前引擎失败时自动切换到下一个可用引擎，状态栏会注明实际使用的引擎与耗时
- **设置持久化**：引擎、源/目标语言、划词开关保存在 `%APPDATA%\Trans\settings.json`，可一键恢复默认
- **单实例**：重复启动会唤起已运行实例的窗口

## 快捷键

| 快捷键 | 作用 |
|---|---|
| `Ctrl+Alt+X` | 显示 / 隐藏翻译窗口（全局） |
| `Ctrl+Alt+Z` | 取词翻译选中文本（全局） |
| `Enter` | 翻译 |
| `Ctrl+Enter` | 输入框内换行 |
| `Esc` | 隐藏窗口到托盘 |

## 代码结构

- `src/main.rs`：应用入口、单实例检测
- `src/runtime/`：运行时模块
  - `app.rs`：应用启动、按键绑定与事件循环
  - `window.rs`：窗口打开/聚焦/置顶/隐藏、划词结果注入
  - `hotkey.rs`：全局快捷键注册（Ctrl+Alt+X / Ctrl+Alt+Z）
  - `capture.rs`：模拟 Ctrl+C 取词并触发翻译
  - `mouse_hook.rs`：低级鼠标钩子，检测划选动作
  - `select_icon.rs`：划词后的悬浮翻译图标窗口（不抢焦点）
  - `single_instance.rs`：单实例互斥与唤起信号
  - `tray/`：托盘图标与菜单（打开 / 划词开关 / 退出）
- `src/ui/`：翻译窗口模块
  - `state.rs`：视图状态初始化、输入防抖自动翻译
  - `actions.rs`：翻译/复制/清空/语言切换等交互逻辑
  - `render.rs`：界面渲染（gpui-component 主题、自定义标题栏）
  - `options.rs`：语言与引擎选项
- `src/translator/`：翻译引擎模块
  - `dispatch.rs`：引擎分发与失败自动降级
  - `settings.rs`：配置持久化
  - `lang.rs`：语言归一化与映射
  - `utils.rs`：共享 HTTP 客户端等工具
  - `providers/`：各引擎实现（彩云/腾讯/火山/有道）

## 运行

```bash
cargo run
```

说明：

- 启动后不弹主窗口，程序驻留系统托盘（预期行为）
- 按 `Ctrl+Alt+X` 或托盘右键菜单「打开输入翻译」打开窗口
- 点击窗口关闭按钮 / 按 `Esc` 会隐藏到托盘，不会退出
- 托盘菜单「划词翻译」可开关划词图标功能
- 托盘菜单「退出」完全退出程序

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
