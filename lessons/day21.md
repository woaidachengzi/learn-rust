# 第 21 天：第三周复习

预计 30 分钟：回顾 3 分钟，阅读 8 分钟，编码 16 分钟，记录 3 分钟。

## 阅读

本地《Rust 语言圣经》：[对应章节](/Users/jerry/temp/app/rust-course/src/basic/collections/vector.md)。
只读与今天任务有关的小节，不要求读完整章。

## 动手任务

按位置删除标题并返回它；位置越界返回 None。

编辑 [练习代码](../src/bin/day21.rs)，替换 `todo!()`。验收测试保留，可添加自己的边界用例。

```sh
cargo test --bin day21
cargo run --bin day21
```

`cargo run` 仅显示练习入口提示，正确性由测试验证。`todo!()` 是待完成标记，执行到它会 panic，初始测试失败是预期行为。

## 完成标准

- 本题测试通过。
- 能解释函数签名中的输入、输出，以及哪里发生移动或借用。
- 改变一组输入，先预测结果再验证。

<details>
<summary>卡住 5 分钟后再看提示</summary>

先检查 index < len，再调用 remove。

</details>

## 学习记录

- 今天理解了：
- 编译错误及原因：
- 我怎么修复：
- 下次要复习：
