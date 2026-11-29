// 第 4 天：match 分支
// 阅读 lessons/day04.md 后完成 todo!。不要修改已有验收测试。
fn label(n: i32) -> &'static str {
    match n {
        0 => "zero",
        1 => "one",
        _ => "other",
    }
}

fn main() {
    println!("第 4 天：match 分支。请完成函数，并运行 cargo test --bin day04");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(label(0), "zero");
        assert_eq!(label(1), "one");
        assert_eq!(label(9), "other");
    }
}
