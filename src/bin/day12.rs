// 第 12 天：可变借用
// 阅读 lessons/day12.md 后完成 todo!。不要修改已有验收测试。
fn emphasize(text: &mut String) {
    *text += "!";
}

fn main() {
    println!("第 12 天：可变借用。请完成函数，并运行 cargo test --bin day12");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        let mut s = String::from("hi");
        emphasize(&mut s);
        assert_eq!(s, "hi!");
    }
}
