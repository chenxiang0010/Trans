//! 双击选词的文本元素校验：用 UI Automation 判断屏幕某点下的元素
//! 是否是可能含有文字选区的文本类控件（编辑框/文档/文本，或支持 TextPattern）。
//!
//! 用途：低级鼠标钩子只能看到“双击”这个手势，无法知道双击处有没有文字，
//! 若不校验，在资源管理器空白处、桌面等任何地方双击都会误弹翻译图标。
//!
//! UIA 是跨进程 COM 调用，可能耗时数十毫秒，调用方必须在独立线程使用，
//! 绝不能放进低级鼠标钩子回调（会拖慢全局鼠标响应，超时还会被系统摘除钩子）。

#[cfg(target_os = "windows")]
use std::cell::OnceCell;

#[cfg(target_os = "windows")]
use windows::Win32::Foundation::POINT;
#[cfg(target_os = "windows")]
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED,
};
#[cfg(target_os = "windows")]
use windows::Win32::UI::Accessibility::{
    CUIAutomation, IUIAutomation, UIA_DocumentControlTypeId, UIA_EditControlTypeId,
    UIA_TextControlTypeId, UIA_TextPatternId,
};

#[cfg(target_os = "windows")]
thread_local! {
    /// 每线程惰性初始化的 UIA 客户端；None 表示初始化失败
    static AUTOMATION: OnceCell<Option<IUIAutomation>> = const { OnceCell::new() };
}

/// 该屏幕坐标（物理像素）下是否为文本类元素。
///
/// UIA 不可用或元素查询失败时返回 true，退化为旧行为（宁可偶尔误弹，
/// 也不让划词功能在提权窗口等拿不到 UIA 信息的场景整体失效）。
#[cfg(target_os = "windows")]
pub fn is_text_element_at(x: i32, y: i32) -> bool {
    AUTOMATION.with(|cell| {
        let automation = cell.get_or_init(|| unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            CoCreateInstance(&CUIAutomation, None, CLSCTX_INPROC_SERVER).ok()
        });
        let Some(automation) = automation else {
            return true;
        };

        unsafe {
            let Ok(element) = automation.ElementFromPoint(POINT { x, y }) else {
                return true;
            };

            let is_text_control = element.CurrentControlType().is_ok_and(|control_type| {
                control_type == UIA_EditControlTypeId
                    || control_type == UIA_DocumentControlTypeId
                    || control_type == UIA_TextControlTypeId
            });

            // GetCurrentPattern 对不支持的模式返回空指针（映射为 Err），
            // 兜住控件类型不标准但支持文本选区的自绘编辑器
            is_text_control || element.GetCurrentPattern(UIA_TextPatternId).is_ok()
        }
    })
}
