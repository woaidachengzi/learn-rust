// 第 24 天：处理失败而非 panic
// 阅读 lessons/day24.md 后完成 todo!。不要修改已有验收测试。
fn value_at(values: &[i32], index: usize) -> Result<i32, String> {
    todo!()
}

fn main() {
    println!("第 24 天：处理失败而非 panic。请完成函数，并运行 cargo test --bin day24");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(value_at(&[5], 0), Ok(5));
        assert_eq!(value_at(&[], 0), Err("index out of bounds".into()));
    }
}
