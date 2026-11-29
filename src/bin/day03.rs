// 第 3 天：函数与表达式
// 阅读 lessons/day03.md 后完成 todo!。不要修改已有验收测试。
fn maximum(a: i32, b: i32) -> i32 {
    if a > b {
        a
    } else {
        b
    }
}

fn main() {
    println!("第 3 天：函数与表达式。请完成函数，并运行 cargo test --bin day03");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(maximum(3, 8), 8);
        assert_eq!(maximum(-2, -5), -2);
    }
}
