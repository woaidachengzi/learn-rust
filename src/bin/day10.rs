// 第 10 天：Copy 与 Clone
// 阅读 lessons/day10.md 后完成 todo!。不要修改已有验收测试。
fn duplicate(text: String) -> (String, String) {
    (text.clone(), text)
}

fn main() {
    println!("第 10 天：Copy 与 Clone。请完成函数，并运行 cargo test --bin day10");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(duplicate("hi".into()), ("hi".into(), "hi".into()));
    }
}
