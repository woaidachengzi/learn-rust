// 第 6 天：数组与切片
// 阅读 lessons/day06.md 后完成 todo!。不要修改已有验收测试。
fn count_even(values: &[i32]) -> usize {
    // todo!()
    let mut count: usize = 0;
    for &value in values {
        if value % 2 == 0 {
            count += 1;
        }
    }
    count
}

fn main() {
    println!("第 6 天：数组与切片。请完成函数，并运行 cargo test --bin day06");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn acceptance() {
        assert_eq!(count_even(&[1, 2, 4, -6]), 3);
        assert_eq!(count_even(&[]), 0);
    }
}
