// 第 32 天：生命周期
// 阅读 lessons/day32.md 后完成 todo!。不要修改已有验收测试。
fn longer<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

fn main() {
    println!("第 32 天：生命周期。请完成函数，并运行 cargo test --bin day32");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(longer("abc", "x"), "abc");
        assert_eq!(longer("a", "xyz"), "xyz");
        assert_eq!(longer("ab", "cd"), "ab");
    }
}
