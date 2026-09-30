// 第 34 天：迭代器
// 阅读 lessons/day34.md 后完成 todo!。不要修改已有验收测试。
fn even_squares(values: &[i32]) -> Vec<i32> {
    todo!()
}

fn main() {
    println!("第 34 天：迭代器。请完成函数，并运行 cargo test --bin day34");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(even_squares(&[1, 2, -4, 3]), vec![4, 16]);
        assert!(even_squares(&[]).is_empty());
    }
}
