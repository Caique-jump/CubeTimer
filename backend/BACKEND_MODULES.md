# 后端模块清单（CubeTimer · Rust / axum）

桌面应用形态：单个 exe 进程内同时运行本地 API 服务（后台线程，`127.0.0.1:8788`）与原生窗口（主线程，内嵌系统 WebView2 加载同源页面 `http://localhost:8788`），不打开浏览器。前端构建产物 `frontend/dist/` 在编译时由 `build.rs` 通过 `include_bytes!` 打包进 exe，运行时直接返回内嵌字节，**exe 可单独拷到任意空目录运行**。
数据只落本机，不访问外网。

## 模块总览

| 模块 | 位置 | 职责 | 公开入口 | 依赖 | 数据归属 |
| --- | --- | --- | --- | --- | --- |
| `main` / 入口 | `src/main.rs` | 组装状态（存储）、在后台线程启动本地服务、选择数据文件位置、探测已有实例、创建窗口、错误弹窗与日志 | `main` | `desktop`、`routes`、`store`、`scramble`、`stats` | 无 |
| `build.rs` 构建脚本 | `build.rs` | 编译时扫描 `frontend/dist/` 生成静态表 `OUT_DIR/embedded_assets.rs`，把前端文件嵌入 exe | 构建期自动运行 | 标准库 | 生成 `embedded_assets.rs` |
| `desktop` 桌面窗口 | `src/desktop.rs` | tao 原生窗口（标题/图标/居中/最小尺寸）+ wry 内嵌 WebView2 加载页面；已运行实例时把已有窗口切到前台；WebView2 缓存与错误日志目录 `%LOCALAPPDATA%\CubeTimer` | `run_window`、`focus_existing_window`、`local_data_dir` | tao / wry / user32 FFI | 无 |
| `routes` 路由层 | `src/routes.rs` | 解析路径/查询/请求体、参数校验、映射 JSON 响应；从内嵌静态表返回页面与资源并按扩展名给 MIME | `build_router(state)`、`serve_static` | `scramble`、`store`、`stats` | 无 |
| `scramble` 打乱 | `src/scramble.rs` | 生成合法打乱公式（3x3 20 步、2x2 11 步）并校验合法性；按公式模拟魔方状态输出颜色数组（U R F D L B 顺序） | `CubeKind`、`generate`、`validate`、`simulate` | 仅标准库 | 无 |
| `store` 成绩存储 | `src/store.rs` | 本地 JSON 成绩的读取、追加、删除、清空；互斥锁串行化写入，临时文件 + 重命名原子落盘 | `Store::{new,list,add,delete,clear}`、`Solve` | serde / serde_json | `data/solves.json` |
| `stats` 统计 | `src/stats.rs` | 按魔方类型计算最佳、ao5、ao12、ao50、ao100、总次数、最近成绩序列 | `compute(solves)`、`average_of_last` | `store::Solve` | 无（只读） |

## 接口契约

| 方法 | 路径 | 说明 |
| --- | --- | --- |
| GET | `/api/scramble?cube=3x3` | `{ "scramble": "R U R' ...", "state": ["W", ...] }` |
| GET | `/api/solves?cube=3x3` | 成绩数组（时间倒序，最新在前） |
| POST | `/api/solves` | body `{ "cube", "time_ms", "scramble" }`，返回新记录（含 id） |
| DELETE | `/api/solves/{id}` | 删除单条成绩 |
| DELETE | `/api/solves?cube=3x3` | 清空该类成绩（不带 `cube` 清空全部） |
| GET | `/api/stats?cube=3x3` | `{ "best_ms", "ao5", "ao12", "ao50", "ao100", "count", "recent" }` |
| GET | `/*` | `frontend/dist/` 静态文件，`/` → `index.html` |

错误统一返回 `{ "error": "..." }`：参数非法 400，记录不存在 404，存储/读取失败 500。

## 调用关系

```
main ──┬─► desktop（原生窗口 + WebView2 → 访问本机页面）
       └─► 后台线程：tokio + axum(routes) ──┬─► scramble（生成 / 校验 / 模拟）
                                            ├─► store（加锁读改写 + 原子写盘）
                                            └─► stats（纯函数计算）
```

- `routes` 只做输入解析、校验与响应映射，不持有业务规则。
- 每类成绩的过滤（`cube`）由 `store` 的查询参数完成，统计基于过滤后的结果计算，规格互不混淆。
- 数据目录：优先用启动目录或 exe 所在目录下已存在的 `data/` 文件夹（工作文件夹里即 `F:\learn\data\solves.json`）；两者都没有时（如 exe 被单独拷给别人）存 `%LOCALAPPDATA%\CubeTimer\data\solves.json`。
- 修改前端后需重新 `npm run build`（在 `frontend/`）再编译后端，`build.rs` 会把新的 `dist` 嵌进 exe。
