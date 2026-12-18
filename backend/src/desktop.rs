//! 桌面窗口模块：tao 创建原生窗口，wry 内嵌系统 WebView2 加载本地页面。
//! 页面仍是同一套 React 前端与本地 Rust 服务，只是装进了应用自己的窗口，不依赖浏览器界面。

use std::path::PathBuf;
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::{Icon, WindowBuilder};
use wry::{NewWindowResponse, WebContext, WebViewBuilder};

pub const WINDOW_TITLE: &str = "CubeTimer · 魔方计时器";
const WIN_W: f64 = 1320.0;
const WIN_H: f64 = 920.0;
const MIN_W: f64 = 880.0;
const MIN_H: f64 = 620.0;

/// 本机数据目录（WebView2 缓存与错误日志），默认 `%LOCALAPPDATA%\CubeTimer`。
pub fn local_data_dir() -> PathBuf {
    if let Some(base) = std::env::var_os("LOCALAPPDATA") {
        let dir = PathBuf::from(base).join("CubeTimer");
        if std::fs::create_dir_all(&dir).is_ok() {
            return dir;
        }
    }
    let fallback = std::env::temp_dir().join("CubeTimer");
    let _ = std::fs::create_dir_all(&fallback);
    fallback
}

/// 把已经在运行的 CubeTimer 窗口切到前台；找不到窗口时返回 false。
pub fn focus_existing_window() -> bool {
    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn FindWindowW(
                class_name: *const u16,
                window_name: *const u16,
            ) -> *mut std::ffi::c_void;
            fn IsIconic(hwnd: *mut std::ffi::c_void) -> i32;
            fn ShowWindow(hwnd: *mut std::ffi::c_void, cmd_show: i32) -> i32;
            fn SetForegroundWindow(hwnd: *mut std::ffi::c_void) -> i32;
        }
        let title: Vec<u16> = WINDOW_TITLE.encode_utf16().chain(std::iter::once(0)).collect();
        let hwnd = unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) };
        if hwnd.is_null() {
            return false;
        }
        unsafe {
            const SW_RESTORE: i32 = 9;
            if IsIconic(hwnd) != 0 {
                ShowWindow(hwnd, SW_RESTORE);
            }
            SetForegroundWindow(hwnd);
        }
        true
    }
    #[cfg(not(target_os = "windows"))]
    {
        false
    }
}

/// 创建应用窗口并阻塞在当前线程的事件循环里，直到用户关闭窗口。
pub fn run_window(url: &str) -> Result<(), String> {
    let event_loop = EventLoop::new();

    let mut builder = WindowBuilder::new()
        .with_title(WINDOW_TITLE)
        .with_inner_size(LogicalSize::new(WIN_W, WIN_H))
        .with_min_inner_size(LogicalSize::new(MIN_W, MIN_H));
    if let Some(icon) = app_icon() {
        builder = builder.with_window_icon(Some(icon));
    }
    // 在主显示器上居中（高度略偏上，避开任务栏观感）
    if let Some(monitor) = event_loop.primary_monitor() {
        let scale = monitor.scale_factor();
        let size = monitor.size();
        let w = WIN_W * scale;
        let h = WIN_H * scale;
        if size.width as f64 > w && size.height as f64 > h {
            let x = ((size.width as f64 - w) / 2.0) / scale;
            let y = ((size.height as f64 - h) / 2.0) / scale - 24.0;
            builder = builder.with_position(LogicalPosition::new(x.max(0.0), y.max(0.0)));
        }
    }
    let window = builder
        .build(&event_loop)
        .map_err(|e| format!("创建应用窗口失败: {e}"))?;

    // WebView2 的用户数据目录放到 LOCALAPPDATA，避免污染工作文件夹
    let data_dir = local_data_dir().join("webview2");
    let _ = std::fs::create_dir_all(&data_dir);
    let mut context = WebContext::new(Some(data_dir));
    let background: wry::RGBA = (238, 242, 255, 255);

    let webview = WebViewBuilder::new_with_web_context(&mut context)
        .with_url(url)
        .with_background_color(background)
        .with_devtools(cfg!(debug_assertions))
        .with_new_window_req_handler(|_url, _features| NewWindowResponse::Deny)
        .build(&window)
        .map_err(|e| format!("创建内嵌页面失败（请确认系统已安装 WebView2 运行时）: {e}"))?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent {
            event: WindowEvent::CloseRequested,
            ..
        } = event
        {
            *control_flow = ControlFlow::Exit;
        }
        // 让 webview 与 context 活到事件循环结束（关闭窗口即结束进程）
        let _ = (&webview, &context);
    });
}

/// 程序生成的 64x64 应用图标：蓝紫渐变圆角方块 + 2x2 白色玻璃小块（与界面左上角 logo 一致）。
fn app_icon() -> Option<Icon> {
    const SIZE: u32 = 64;
    const SS: u32 = 2; // 2x2 超采样，弱化圆角边缘锯齿
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let mut acc = [0f32; 4];
            for sy in 0..SS {
                for sx in 0..SS {
                    let fx = x as f32 + (sx as f32 + 0.5) / SS as f32;
                    let fy = y as f32 + (sy as f32 + 0.5) / SS as f32;
                    let c = sample_icon(fx, fy);
                    for i in 0..4 {
                        acc[i] += c[i];
                    }
                }
            }
            let n = (SS * SS) as f32;
            let idx = ((y * SIZE + x) * 4) as usize;
            for i in 0..4 {
                rgba[idx + i] = (acc[i] / n).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE).ok()
}

fn sample_icon(x: f32, y: f32) -> [f32; 4] {
    // 圆角矩形（圆角半径 14）的有符号距离，外部透明
    let half = 32.0_f32;
    let radius = 14.0_f32;
    let dx = (x - half).abs() - (half - radius);
    let dy = (y - half).abs() - (half - radius);
    let dist = (dx.max(0.0).powi(2) + dy.max(0.0).powi(2)).sqrt() + dx.max(dy).min(0.0) - radius;
    if dist > 0.0 {
        return [0.0, 0.0, 0.0, 0.0];
    }

    // 从左上到右下的蓝紫渐变 #5d7bff → #7b5cff
    let t = ((x + y) / (2.0 * half)).clamp(0.0, 1.0);
    let mut c = [
        93.0 + (123.0 - 93.0) * t,
        123.0 + (92.0 - 123.0) * t,
        255.0,
        255.0,
    ];

    // 2x2 小块：12..30 与 34..52，对角两块更亮
    let cell_index = |v: f32| -> Option<bool> {
        if (12.0..30.0).contains(&v) {
            Some(false)
        } else if (34.0..52.0).contains(&v) {
            Some(true)
        } else {
            None
        }
    };
    if let (Some(cx), Some(cy)) = (cell_index(x), cell_index(y)) {
        let opacity = if cx == cy { 0.92 } else { 0.55 };
        c[0] += (255.0 - c[0]) * opacity;
        c[1] += (255.0 - c[1]) * opacity;
        c[2] += (255.0 - c[2]) * opacity;
    }
    c
}
