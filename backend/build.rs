//! 构建脚本：把 frontend/dist 下的全部静态文件生成一张静态表，用 include_bytes! 编译进 exe。
//! 这样 exe 单个文件拷到任何目录都能直接打开，不再依赖旁边的 frontend/dist 文件夹。

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let dist = manifest_dir.join("..").join("frontend").join("dist");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));

    println!("cargo:rerun-if-changed={}", dist.display());

    let mut files: Vec<(String, PathBuf)> = Vec::new();
    if dist.is_dir() {
        collect_files(&dist, &dist, &mut files);
    } else {
        println!(
            "cargo:warning=未找到 frontend/dist，exe 将不包含前端页面；请先在 frontend 目录执行 npm run build"
        );
    }
    // 固定顺序，保证每次构建产出的源码一致
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let mut code = String::from(
        "// 由 build.rs 自动生成：前端构建产物静态表（相对路径, 文件内容）\nstatic EMBEDDED_FILES: &[(&str, &[u8])] = &[\n",
    );
    for (relative, absolute) in &files {
        let path = absolute.to_string_lossy().replace('\\', "/");
        code.push_str(&format!("    ({relative:?}, include_bytes!({path:?})),\n"));
    }
    code.push_str("];\n");

    fs::write(out_dir.join("embedded_assets.rs"), code).expect("写入 embedded_assets.rs 失败");
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(String, PathBuf)>) {
    println!("cargo:rerun-if-changed={}", dir.display());
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, out);
        } else if path.is_file() {
            println!("cargo:rerun-if-changed={}", path.display());
            if let Ok(rel) = path.strip_prefix(root) {
                let rel_str = rel.to_string_lossy().replace('\\', "/");
                out.push((rel_str, path));
            }
        }
    }
}
