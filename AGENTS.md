# Trans 项目总结（Windows）

## 项目定位
- 使用 `Rust + gpui + gpui-component` 开发的桌面翻译工具。
- 当前仅实现 Windows 端。

## 已实现功能
- 输入翻译（彩云接口请求格式）。
- 系统托盘常驻，托盘菜单：`打开输入翻译`、`退出`。
- 全局快捷键：`Ctrl + Alt + X` 唤醒/聚焦窗口。
- 点击窗口右上角 `X`：隐藏到托盘（不退出进程）。
- 窗口始终置顶（TopMost）。
- 语言功能：
  - 中间 `⇄` 交换 from/to；
  - 左右语言可点击展开面板选择；
  - 语言集合按需求扩展（含自动识别、中文简繁、英语、法德日韩俄西等）。
- 输入框键盘行为：
  - `Enter` 触发翻译；
  - `Ctrl + Enter` 换行；
  - 修复了回车翻译后光标跳到首行开头的问题。
- 单实例运行：重复启动第二个进程会直接退出。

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

## 备注
- 当前版本已移除划词翻译/HTTP 接口，仅保留输入翻译主流程。
