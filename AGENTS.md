# Trans 项目总结（Windows）

## 项目定位
- 使用 `Rust + gpui + gpui-component` 开发的桌面翻译工具。
- 仅支持 Windows。

## 已实现功能
- 输入翻译：停顿约 0.6s 自动翻译（防抖 + 请求序号去重/覆盖），Enter 立即翻译。
- 划词翻译（两种方式）：
  - 鼠标划选或双击选中文本 → 光标旁弹出悬浮图标（与托盘同源的应用图标）→ 点击取词翻译；
  - 选中后按 `Ctrl+Alt+Z` 直接取词翻译。
  - 实现：低级鼠标钩子（WH_MOUSE_LL）判定拖选（≥15px 且 ≥150ms）或双击（两次按下的间隔/距离在系统双击参数内，GetDoubleClickTime + SM_CXDOUBLECLK）→ 模拟 Ctrl+C（先合成释放 Alt）→ 轮询剪贴板变化 → 注入窗口并翻译。三击（整行选中）会作为又一次双击自然触发。
  - 双击选词会先用 UI Automation（text_probe.rs）校验双击点下确为文本类元素（Edit/Document/Text 控件或支持 TextPattern）再弹图标，避免在资源管理器空白处、桌面等非文本区域双击时误弹。UIA 是跨进程 COM 调用有延迟，放在独立线程做（VERIFY_SENDER 通道），绝不在鼠标钩子回调里调用；UIA 不可用时退化为放行。
  - 悬浮图标是纯 Win32 分层窗口（UpdateLayeredWindow + 预乘 BGRA，内嵌 assets/app.png），带 WS_EX_NOACTIVATE 不抢焦点；图标的点击判定也在鼠标钩子里做（按下/抬起都落在图标矩形内 → IconClicked），不依赖窗口自身的输入事件。
  - 不用 gpui 窗口做图标的原因：gpui 对“隐藏创建、由外部 Win32 显示”的窗口不应用初始 bounds 且可能不重绘（会显示成 CW_USEDEFAULT 的默认大小或残帧）。
  - 托盘菜单「划词翻译」可开关，状态持久化。
- 多引擎：彩云（默认）/腾讯/火山/有道；失败自动降级到下一引擎，状态栏显示实际引擎与耗时。
- 共享 `reqwest::blocking::Client`（OnceLock），超时 10s；各 provider 复用统一的响应处理工具。
- 系统托盘常驻，菜单：`打开输入翻译`、`划词翻译`（勾选项）、`退出`。
- 全局快捷键：`Ctrl+Alt+X` 显示/隐藏窗口（切换）；`Ctrl+Alt+Z` 取词翻译。
- 窗口：gpui-component 自定义标题栏（原生窗口消息处理最小化/关闭）、始终置顶、关闭/Esc 隐藏到托盘、唤起时 SetForegroundWindow 抢焦点。
- 键盘：`Enter` 翻译（通过后注册键位绑定覆盖输入组件的插入换行，无需回滚文本）；`Ctrl+Enter` 换行；`Esc` 隐藏。
- 设置持久化 `%APPDATA%\Trans\settings.json`：引擎、源/目标语言、划词开关；`update_settings` 读改写避免互相覆盖。
- 单实例：重复启动通过命名事件唤起已运行实例的窗口后退出。
- UI：gpui-component 主题令牌（跟随系统明暗）、Select 下拉选择语言/引擎、译文区为可选中/可滚动的多行输入框、状态栏带彩色状态点。

## 关键实现注意点
- 键位绑定优先级：gpui 同上下文深度时后注册者优先，`app.rs` 中在 `gpui_component::init` 之后 `bind_keys` 才能覆盖 Input 的 `enter`/`escape`。
- 划词图标窗口必须 `WS_EX_NOACTIVATE`，否则点击图标时源窗口失去焦点、选区消失。
- 模拟 Ctrl+C 前要先合成释放 Alt（热键触发时用户仍按着 Ctrl+Alt）。
- 翻译请求用 `request_seq` 去重与过期丢弃；`last_request_key` 防止防抖与 Enter 重复翻译同一内容；清空时必须递增 `request_seq`，否则在途结果会回填。
- 图标 PNG（assets/app.png）由 app.ico 导出、经 include_bytes! 内嵌，运行期用 `image` crate 解码并按 DPI 缩放。

## 图标与打包
- 使用 `winresource` 在构建时将 `assets/app.ico` 嵌入可执行文件（窗口/任务栏图标）。
- 托盘图标优先读取：
  1) `exe同级/assets/app.ico`
  2) `当前工作目录/assets/app.ico`
  3) `CARGO_MANIFEST_DIR/assets/app.ico`
  4) 若都失败，回退内置像素图标（保证托盘可用，不阻塞启动）。

## 关键文件
- 主程序：`src/main.rs`
- 依赖配置：`Cargo.toml`
- 资源嵌入：`build.rs`
- 图标资源：`assets/app.ico`

## 运行与发布
- 开发运行：`cargo run`
- 发布构建：`cargo build --release`
- 发布目录建议保留图标文件：
  - `target/release/assets/app.ico`
