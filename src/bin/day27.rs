// 第 27 天：文件读取
// 阅读 lessons/day27.md 后完成 todo!。不要修改已有验收测试。
fn file_lines(path: &std::path::Path) -> std::io::Result<usize> {
    todo!()
}

fn main() {
    println!("第 27 天：文件读取。请完成函数，并运行 cargo test --bin day27");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let p = std::env::temp_dir().join(format!("learn-rust-day27-{}.txt", std::process::id()));
        std::fs::write(&p, "a\nb\n").unwrap();
        let result = file_lines(&p);
        std::fs::remove_file(&p).unwrap();
        assert_eq!(result.unwrap(), 2);
        assert!(file_lines(&p).is_err());
    }
}
