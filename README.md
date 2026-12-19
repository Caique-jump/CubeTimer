# CubeTimer 魔方计时器

一个给魔方玩家用的本地计时桌面小工具：按空格开始、再按空格停表，自动出打乱公式和打乱后的魔方图案，成绩自动记录并在本地持久化，附带统计。界面为手写的「液态玻璃」风格。

- 桌面形态：单个 exe 直接弹出窗口（内嵌系统 WebView2），不打开浏览器，不访问外网，成绩只存本机。
- 只做 **三阶（3x3）** 和 **二阶（2x2）** 两种魔方，两者打乱、成绩与统计互相独立。

## 功能

- **计时**：大号等宽数字显示秒（两位小数）。按住空格进入预备态，松开开始计时，再按一次停表并自动保存。
- **打乱公式 + 魔方图案**：每次停表后自动换一条合法打乱（3x3 约 20 步、2x2 约 11 步，相邻两步不同面且不相对、无末尾转向、无抵消步），同时按公式模拟魔方状态，用 2D 展开图渲染打乱后的六面颜色（色块为纯色铺满、黑色网格线分隔）；可手动点「换一条打乱」。
- **成绩列表**：按时间倒序显示序号、用时、打乱公式、时间；点击任意一条成绩打开详情弹窗，查看完整打乱公式、完成时间，以及以该次为最新一次的 ao5 / ao12 / ao50 / ao100；支持删除单条和清空全部（二次确认）。
- **统计面板**：针对当前魔方类型给出最佳成绩、ao5、ao12、ao50、ao100、总次数，并用 SVG 折线图画出最近成绩走势。aoN 取最近 N 次去掉一个最好和一个最差后平均，次数不足显示 `—`。
- **类型切换**：顶部切换 `3x3` / `2x2`，打乱步数、展开图规格、列表与统计随之切换。

## 直接运行

仓库根目录的 `cube-timer-backend.exe` 是已构建好的成品，前端已打包进 exe，可单独拷到任意空目录运行：

1. 双击 `cube-timer-backend.exe`（或 `start.bat`，它会在 exe 缺失时先构建）。
2. 应用窗口打开后即可使用；再次双击 exe 会把已有窗口切到前台，不会开第二个。
3. 结束程序：关闭窗口，或运行 `stop.bat`。

说明：

- 需要 Windows 10/11 且装有 WebView2 运行时（新版 Windows 通常自带）。
- 本地服务固定监听 `127.0.0.1:8788`，端口被其他程序占用时会弹窗提示失败原因。
- 启动失败的原因会写到 `%LOCALAPPDATA%\CubeTimer\error.log`。

## 数据存放位置

成绩保存在 `solves.json`，按下面的顺序选择目录：

1. 启动目录下已存在 `data/` 文件夹时，用 `data/solves.json`（在本仓库运行即 `data/solves.json`）。
2. 否则 exe 所在目录下已有 `data/` 时，用它下面的 `solves.json`。
3. 两者都没有（例如把 exe 单独发给别人）时，存到 `%LOCALAPPDATA%\CubeTimer\data\solves.json`。

## 从源码构建

环境要求：Windows、Rust（stable，MSVC 工具链）、Node.js 18+ 与 npm。`start.bat` 会优先探测 `D:\Tools\rust` 下的便携 Rust 工具链，找不到时用 PATH 里的 `cargo`。

```bat
rem 1. 构建前端（生成 frontend\dist）
cd frontend
npm install
npm run build

rem 2. 构建后端（build.rs 会把 frontend\dist 嵌进 exe）
cd ..
cargo build --release --manifest-path backend\Cargo.toml

rem 3. 取用产物
copy /Y backend\target\release\cube-timer-backend.exe cube-timer-backend.exe
```

修改前端后需要重新 `npm run build` 再编译后端，新页面才会嵌进 exe。

前端开发时可单独起 Vite 开发服务器（`npm run dev`），它会把 `/api` 代理到 `http://127.0.0.1:8788`，配合后端进程即可热更新调试。

## 项目结构

```
.
├─ backend/                     Rust 后端（axum + tao/wry）
│  ├─ src/main.rs               入口：后台线程起本地 API，主线程创建窗口
│  ├─ src/desktop.rs            原生窗口与 WebView2，已有实例时切到前台
│  ├─ src/routes.rs             路由：参数解析、校验、响应映射、内嵌静态资源
│  ├─ src/scramble.rs           打乱公式生成/校验与魔方状态模拟
│  ├─ src/store.rs              成绩 JSON 读写（加锁串行 + 临时文件原子替换）
│  ├─ src/stats.rs              最佳、ao5、ao12、ao50、ao100 等统计
│  ├─ build.rs                  编译期扫描 frontend/dist 生成内嵌资源表
│  └─ BACKEND_MODULES.md        后端模块清单与接口契约
├─ frontend/                    React 18 + Vite 前端
│  └─ src/
│     ├─ App.jsx                页面组合与状态
│     ├─ api.js                 接口调用
│     ├─ components/            计时大屏、打乱面板、成绩列表、单次详情弹窗、统计面板、类型切换
│     └─ styles/glass.css       液态玻璃样式
├─ data/                        本机成绩文件（不提交）
├─ start.bat / stop.bat         启动与停止脚本
├─ cube-timer-backend.exe       预构建成品（含内嵌前端）
└─ 魔方计时器-开发提示词.md     需求规格说明
```

## 技术栈

- 后端：Rust 2021、axum 0.8、tokio、serde、tao 0.38、wry 0.58
- 前端：React 18、Vite 5，无 UI 组件库与图表库（玻璃效果与折线图均手写）

## 本地接口

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | `/api/scramble?cube=3x3` | 返回 `{ "scramble", "state" }`，`state` 为贴纸颜色数组 |
| GET | `/api/solves?cube=3x3` | 成绩数组（最新在前） |
| POST | `/api/solves` | 请求体 `{ "cube", "time_ms", "scramble" }`，返回新记录（含 `id`） |
| DELETE | `/api/solves/{id}` | 删除单条成绩 |
| DELETE | `/api/solves?cube=3x3` | 清空该类成绩，不带 `cube` 清空全部 |
| GET | `/api/stats?cube=3x3` | 返回 `{ "best_ms", "ao5", "ao12", "ao50", "ao100", "count", "recent" }` |
| GET | `/*` | 内嵌前端静态资源，`/` 返回 `index.html` |

错误统一返回 `{ "error": "..." }`：参数非法 400，记录不存在 404，存储或读取失败 500。

## 仓库说明

`.gitignore` 已排除 `node_modules/`、`frontend/dist/`、`backend/target/`、`data/`、`.workbuddy/` 与日志，仅保留根目录的 `cube-timer-backend.exe` 作为免构建成品。
