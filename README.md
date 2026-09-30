# Rust 每天 30 分钟：42 天学习与练习

适合有 Java 经验、了解一点 C 的学习者。目标是掌握基础并完成文件搜索工具。

## 今天开始

在终端进入本目录：

```sh
cd /Users/jerry/temp/app/learn-rust
cargo run --bin day01
cargo test --bin day01
```

先读 [第 1 天](lessons/day01.md)，再编辑 `src/bin/day01.rs` 中的 `todo!()`。
测试初始失败是预期行为；完成后再运行同一条测试命令。
**不要一开始运行全量 cargo test**，它会执行所有尚未完成的题目。

每天：回顾 3 分钟 → 阅读 8 分钟 → 编码 16 分钟 → 记录 3 分钟。
卡住五分钟先看编译器信息，再展开课程提示。没完成就顺延；每周复习日也可补进度。

## 学习方式

- 练习无需第三方依赖。每题可独立编译，不必等待前一天完成。
- 前 35 天 main 仅显示入口提示，请用测试验证题目行为。
- 测试验证结果，不能自动保证你使用了指定语法；完成后自己检查学习要求。
- 不修改已有断言来让题目通过，可以补充边界测试。
- 不提供可直接复制的答案，提示在每日说明中；需要时可以带代码和报错继续讨论。
- 本地 rust-course 作为阅读教材，本仓库保存练习，两者独立。

## Java / C 对照提醒

| 已有经验 | Rust 要关注的差异 |
| --- | --- |
| Java 变量赋值和对象引用 | String 等值可能发生所有权移动，引用受借用规则限制 |
| Java interface | trait 用于行为约束，但不要直接套继承体系 |
| null / 异常 | 用 Option 表达缺失，用 Result 表达可恢复的失败 |
| C 指针与手动释放 | 先学安全引用和作用域释放，暂不使用裸指针和 unsafe |
| Java 字符串长度 | String::len 是 UTF-8 字节数，不是字符数量 |

## 每日目录

| 天数 | 主题与任务 | 验收命令 |
| --- | --- | --- |
| 1 | [Hello 与 Cargo](lessons/day01.md) | `cargo test --bin day01` |
| 2 | [变量与可变性](lessons/day02.md) | `cargo test --bin day02` |
| 3 | [函数与表达式](lessons/day03.md) | `cargo test --bin day03` |
| 4 | [match 分支](lessons/day04.md) | `cargo test --bin day04` |
| 5 | [for 循环](lessons/day05.md) | `cargo test --bin day05` |
| 6 | [数组与切片](lessons/day06.md) | `cargo test --bin day06` |
| 7 | [第一周复习](lessons/day07.md) | `cargo test --bin day07` |
| 8 | [作用域与所有权](lessons/day08.md) | `cargo test --bin day08` |
| 9 | [move](lessons/day09.md) | `cargo test --bin day09` |
| 10 | [Copy 与 Clone](lessons/day10.md) | `cargo test --bin day10` |
| 11 | [不可变借用](lessons/day11.md) | `cargo test --bin day11` |
| 12 | [可变借用](lessons/day12.md) | `cargo test --bin day12` |
| 13 | [字符串切片](lessons/day13.md) | `cargo test --bin day13` |
| 14 | [借用复习](lessons/day14.md) | `cargo test --bin day14` |
| 15 | [结构体](lessons/day15.md) | `cargo test --bin day15` |
| 16 | [impl 方法](lessons/day16.md) | `cargo test --bin day16` |
| 17 | [枚举](lessons/day17.md) | `cargo test --bin day17` |
| 18 | [带数据的枚举](lessons/day18.md) | `cargo test --bin day18` |
| 19 | [Option](lessons/day19.md) | `cargo test --bin day19` |
| 20 | [Vec 与 HashMap](lessons/day20.md) | `cargo test --bin day20` |
| 21 | [第三周复习](lessons/day21.md) | `cargo test --bin day21` |
| 22 | [Result](lessons/day22.md) | `cargo test --bin day22` |
| 23 | [问号传播错误](lessons/day23.md) | `cargo test --bin day23` |
| 24 | [处理失败而非 panic](lessons/day24.md) | `cargo test --bin day24` |
| 25 | [模块与可见性](lessons/day25.md) | `cargo test --bin day25` |
| 26 | [单元测试](lessons/day26.md) | `cargo test --bin day26` |
| 27 | [文件读取](lessons/day27.md) | `cargo test --bin day27` |
| 28 | [错误处理复习](lessons/day28.md) | `cargo test --bin day28` |
| 29 | [泛型](lessons/day29.md) | `cargo test --bin day29` |
| 30 | [trait](lessons/day30.md) | `cargo test --bin day30` |
| 31 | [trait bound](lessons/day31.md) | `cargo test --bin day31` |
| 32 | [生命周期](lessons/day32.md) | `cargo test --bin day32` |
| 33 | [闭包](lessons/day33.md) | `cargo test --bin day33` |
| 34 | [迭代器](lessons/day34.md) | `cargo test --bin day34` |
| 35 | [第五周复习](lessons/day35.md) | `cargo test --bin day35` |
| 36 | [项目规划与参数解析](lessons/day36.md) | `cargo test --bin minigrep args` |
| 37 | [文本搜索](lessons/day37.md) | `cargo test --bin minigrep search` |
| 38 | [文件读取与错误传播](lessons/day38.md) | `cargo test --bin minigrep file` |
| 39 | [连接命令行入口](lessons/day39.md) | `cargo test --bin minigrep` |
| 40 | [友好错误输出](lessons/day40.md) | `cargo test --bin minigrep` |
| 41 | [补充测试与整理](lessons/day41.md) | `cargo test --bin minigrep` |
| 42 | [独立验收与复盘](lessons/day42.md) | `cargo test --bin minigrep` |

## 第六周项目验收

完成第 39～40 天后：

```sh
cargo run --bin minigrep -- rust data/sample.txt
cargo run --bin minigrep -- nonexistent data/sample.txt
cargo run --bin minigrep -- rust data/missing.txt
cargo run --bin minigrep
```

依次应：输出 `I learn rust every day.`；无输出且成功；提示文件错误且退出 1；提示参数错误且退出 1。
完成所有课程后可以运行 `cargo test` 做总复习。

## 学习记录

每份每日说明末尾有记录区，可以直接填写。不要只记录“测试通过”，尝试解释一次移动、借用或错误传播。
