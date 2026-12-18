fn main() {
    // icon.ico 是 Windows 资源脚本直接引用的文件；只重新生成图标时，
    // 显式跟踪它，避免增量构建继续链接旧的图标资源。
    println!("cargo:rerun-if-changed=icons/icon.ico");
    tauri_build::build()
}
