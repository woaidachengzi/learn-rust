// 第 21 天：第三周复习
// 阅读 lessons/day21.md 后完成 todo!。不要修改已有验收测试。
fn remove_title(titles: &mut Vec<String>, index: usize) -> Option<String> {
    todo!()
}

fn main() {
    println!("第 21 天：第三周复习。请完成函数，并运行 cargo test --bin day21");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let mut v = vec!["a".into(), "b".into()];
        assert_eq!(remove_title(&mut v, 0), Some("a".into()));
        assert_eq!(v, vec!["b"]);
        assert_eq!(remove_title(&mut v, 9), None);
    }
}
