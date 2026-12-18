//! CubeTimer 桌面应用入口：同一进程里运行本地 API 服务，并创建应用自己的窗口。
//! 双击 exe 直接弹出桌面窗口（内嵌系统 WebView2 加载页面，不打开浏览器）；再次双击会切回已有窗口。
//! release 构建不显示黑色控制台窗口；出错时弹出系统提示框并写入日志。

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod desktop;
mod routes;
mod scramble;
mod stats;
mod store;

use routes::AppState;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use store::Store;

const BIND_ADDR: &str = "127.0.0.1:8788";
const PAGE_URL: &str = "http://localhost:8788";

fn main() {
    if let Err(err) = start() {
        report_error(&err);
        std::process::exit(1);
    }
}

fn start() -> Result<(), String> {
    let server_running = probe_existing_server();

    // 已有本应用的窗口在运行：把它切到前台即可，不再开第二个窗口
    if server_running && desktop::focus_existing_window() {
        return Ok(());
    }

    // 服务没在运行就自己起一个（后台线程）；若端口上是本应用的旧服务（只有服务没有窗口），
    // 则直接开窗口连过去。
    if !server_running {
        start_server_thread()?;
    }

    desktop::run_window(PAGE_URL)
}

/// 在当前进程的后台线程里启动本地服务（axum + tokio），主线程留给窗口事件循环。
/// 前端页面已内嵌进 exe（build.rs 打包），这里只负责 API 与内嵌页面；成绩按 resolve_data_path 落盘。
fn start_server_thread() -> Result<(), String> {
    let cwd = std::env::current_dir().map_err(|e| format!("获取工作目录失败: {e}"))?;
    let data_path = resolve_data_path(&cwd);
    let store = Store::new(data_path)?;

    let state = Arc::new(AppState {
        store: Arc::new(store),
    });
    let app = routes::build_router(state);

    let addr: SocketAddr = BIND_ADDR
        .parse()
        .map_err(|e| format!("解析监听地址失败: {e}"))?;
    let std_listener = std::net::TcpListener::bind(addr).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AddrInUse {
            format!("端口 {BIND_ADDR} 已被其他程序占用（不是 CubeTimer 在运行）: {e}")
        } else {
            format!("端口 {BIND_ADDR} 监听失败: {e}")
        }
    })?;
    std_listener
        .set_nonblocking(true)
        .map_err(|e| format!("设置监听为非阻塞失败: {e}"))?;

    std::thread::Builder::new()
        .name("cube-timer-server".to_string())
        .spawn(move || {
            let runtime = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("[CubeTimer] 创建异步运行时失败: {e}");
                    return;
                }
            };
            runtime.block_on(async move {
                let listener = match tokio::net::TcpListener::from_std(std_listener) {
                    Ok(listener) => listener,
                    Err(e) => {
                        eprintln!("[CubeTimer] 接管监听端口失败: {e}");
                        return;
                    }
                };
                if let Err(e) = axum::serve(listener, app).await {
                    eprintln!("[CubeTimer] 服务运行出错: {e}");
                }
            });
        })
        .map_err(|e| format!("启动服务线程失败: {e}"))?;

    Ok(())
}

/// 探测本机端口上是否已有 CubeTimer 在运行（以 /api/stats 返回 best_ms 字段为准）。
fn probe_existing_server() -> bool {
    let Ok(addr) = BIND_ADDR.parse::<SocketAddr>() else {
        return false;
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(400)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(800)));
    let request = "GET /api/stats?cube=3x3 HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    if stream.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut buf = [0u8; 512];
    match stream.read(&mut buf) {
        Ok(n) => std::str::from_utf8(&buf[..n])
            .map(|text| text.contains("best_ms") && text.contains("HTTP/1.1 200"))
            .unwrap_or(false),
        Err(_) => false,
    }
}

/// 启动失败时的兜底提示：写日志 + Windows 弹窗（release 没有控制台，用户仍能看到原因）。
fn report_error(message: &str) {
    eprintln!("[CubeTimer] 启动失败: {message}");
    let log_path = desktop::local_data_dir().join("error.log");
    let _ = std::fs::write(&log_path, format!("CubeTimer 启动失败: {message}\n"));

    #[cfg(target_os = "windows")]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBoxW(
                hwnd: *mut std::ffi::c_void,
                text: *const u16,
                caption: *const u16,
                box_type: u32,
            ) -> i32;
        }
        let text: Vec<u16> = format!("CubeTimer 启动失败：\n\n{message}")
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();
        let caption: Vec<u16> = "CubeTimer".encode_utf16().chain(std::iter::once(0)).collect();
        // 0x10 = MB_ICONERROR
        let _ = unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), caption.as_ptr(), 0x10) };
    }
}

/// 决定成绩文件 `solves.json` 的位置：
/// 1. 如果当前目录（或 exe 所在目录）里有 `data` 文件夹，就沿用这个便携数据目录（工作文件夹启动时即如此）；
/// 2. 否则（例如 exe 被单独拷到 Downloads 里发给别人）存到 `%LOCALAPPDATA%\CubeTimer\data\solves.json`。
fn resolve_data_path(cwd: &Path) -> PathBuf {
    let local = cwd.join("data");
    if local.is_dir() {
        return local.join("solves.json");
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let portable = dir.join("data");
            if portable.is_dir() {
                return portable.join("solves.json");
            }
        }
    }
    desktop::local_data_dir().join("data").join("solves.json")
}
