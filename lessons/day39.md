# 第 39 天：连接命令行入口

预计 30 分钟：阅读 8 分钟、编码 17 分钟、记录 5 分钟。

[本地项目教程](/Users/jerry/temp/app/rust-course/src/basic-practice/intro.md)

## 今日任务

替换 main 中的 todo!：收集 std::env::args，解析参数，调用 run，逐行打印结果。先用 data/sample.txt 手动验证。

在同一份 [项目代码](../src/bin/minigrep.rs) 上继续修改。

```sh
cargo test --bin minigrep
```

前几天只运行对应测试；尚未完成的其他测试失败是预期的。第 39 天后再运行程序入口。

## 记录

- 已完成：
- 错误及解决方式：
- 为什么这里需要拥有数据或借用数据：
