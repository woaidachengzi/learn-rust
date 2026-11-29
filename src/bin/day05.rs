// 第 5 天：for 循环
// 阅读 lessons/day05.md 后完成 todo!。不要修改已有验收测试。
fn sum_to(n: u32) -> u32 {
    let mut total = 0;
    for i in 0..=n {
        total += i;
    }
    total
}

fn main() {
    println!("第 5 天：for 循环。请完成函数，并运行 cargo test --bin day05");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(sum_to(10), 55);
        assert_eq!(sum_to(0), 0);
    }
}
