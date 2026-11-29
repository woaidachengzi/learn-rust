// 第 2 天：变量与可变性
// 阅读 lessons/day02.md 后完成 todo!。不要修改已有验收测试。
fn increment(n: i32) -> i32 {
    let mut x: i32 = n;
    x = x + 1;
    x
}

fn main() {
    println!("第 2 天：变量与可变性。请完成函数，并运行 cargo test --bin day02");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(increment(4), 5);
        assert_eq!(increment(-1), 0);
    }
}
