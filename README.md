# Mini Shell OS

Mini Shell OS 是一个基于 rCore-Tutorial-v3 `ch2` 构建的 RISC-V 64 位教学操作系统。
项目使用 Rust `no_std` 开发，在 QEMU 中完成从固件、内核到用户态 Shell 的完整启动过程。

当前目标是先完成一个最小但可演示的操作系统交互闭环：

```text
RustSBI → 内核 → 用户态 Shell → 内置应用 → syscall → 内核 → SBI
```

Shell、计算器和记事本运行在 U 模式，内核运行在 S 模式，RustSBI 固件运行在 M 模式。

## 当前状态

- 基于 rCore-Tutorial-v3 `ch2` 批处理内核
- 一个默认用户态程序：Mini Shell
- 三个系统调用：`read`、`write`、`exit`
- 支持命令解析和内置应用调度
- 计算器支持整数表达式求值
- 记事本支持最多 2048 字节的内存存储
- 默认镜像只嵌入 Shell，执行 `exit` 后正常关机
- 保留原始批处理测试程序，可单独构建运行

## 功能

### Mini Shell

| 命令 | 功能 |
|---|---|
| `help` | 显示命令帮助 |
| `echo <text>` | 输出文本 |
| `calc [expr]` | 直接计算表达式或进入交互计算器 |
| `notes` | 进入内存记事本 |
| `clear` | 清屏 |
| `exit` | 退出 Shell 并关闭系统 |

### 计算器

支持：

- 整数加减乘除
- 取模运算
- 括号和运算优先级
- 一元正负号
- 除零和整数溢出检查

示例：

```text
mini> calc (2 + 3) * 4
20
mini> calc 10 % 3
1
mini> calc
Calculator: + - * / % and parentheses are supported.
Type 'back' to return to Mini Shell.
calc> (7 - 2) * 3
15
calc> back
mini>
```

### 内存记事本

记事本内容保存在用户程序栈中的固定数组中，不需要文件系统，也不依赖动态内存分配。

| 命令 | 功能 |
|---|---|
| `append <text>` | 追加一行文本 |
| `show` | 显示当前内容 |
| `status` | 查看缓冲区使用量 |
| `clear` | 清空内容 |
| `back` | 返回 Mini Shell |

示例：

```text
mini> notes
note> append RISC-V mini kernel
note> append second line
note> status
31/2048 bytes used
note> show
RISC-V mini kernel
second line
note> back
mini>
```

记事本内容在本次系统启动期间有效，关机或重启后会丢失。

## 运行环境

建议在 Ubuntu、WSL 或其他 Linux 环境中运行。

需要安装：

- Rust stable 工具链
- `riscv64gc-unknown-none-elf` 编译目标
- `cargo-binutils`
- `rust-src`
- `llvm-tools-preview`
- `qemu-system-riscv64` 6.x 或更高版本

仓库中的 `rust-toolchain.toml` 已声明主要 Rust 组件。首次构建时，`os/Makefile`
会检查目标并安装缺失的 Rust 组件。

## 构建和运行

```bash
cd os
make run
```

该命令会依次：

1. 编译用户态 crate；
2. 将用户程序 ELF 转换为裸二进制；
3. 生成嵌入用户程序的 `link_app.S`；
4. 编译并链接内核；
5. 使用 RustSBI 和 QEMU 启动系统。

默认只加载 Mini Shell：

```make
KERNEL_APPS = 00shell
```

退出 QEMU 也可以使用：

```text
Ctrl+A，然后按 X
```

## 系统调用

| ID | 名称 | 参数 | 当前行为 |
|---:|---|---|---|
| 63 | `read` | `fd, buf, len` | 从标准输入读取最多一个字节 |
| 64 | `write` | `fd, buf, len` | 向标准输出写出缓冲区 |
| 93 | `exit` | `code` | 退出当前批处理程序 |

寄存器约定：

```text
a7 / x17    系统调用号
a0-a2       系统调用参数
a0          返回值
```

当前支持的文件描述符：

```text
fd = 0      stdin
fd = 1      stdout
```

`read` 和 `write` 会检查：

- 文件描述符是否合法
- 缓冲区是否为空指针
- 长度是否过大
- 地址加法是否溢出
- 缓冲区是否位于当前允许的用户代码区或用户栈

非法参数返回 `-1`，不会直接触发内核 panic。

## 系统架构

```text
┌───────────────────────────────────────────┐
│              M 模式：RustSBI               │
│ 控制台、关机、启动 Supervisor              │
└────────────────────┬──────────────────────┘
                     │
┌────────────────────▼──────────────────────┐
│              S 模式：内核                  │
│ 批处理加载、Trap、syscall、用户缓冲区检查  │
└────────────────────┬──────────────────────┘
                     │ sret / ecall
┌────────────────────▼──────────────────────┐
│             U 模式：Mini Shell             │
│ 命令解析 → calc / notes / help / echo      │
└───────────────────────────────────────────┘
```

内核启动与进入用户态的流程：

```text
RustSBI
  → _start
  → rust_main
  → trap::init
  → batch::init
  → run_next_app
  → 复制 Shell 到 0x80400000
  → __restore
  → sret
  → Mini Shell
```

用户态执行系统调用时：

```text
Mini Shell
  → ecall
  → __alltraps
  → 保存 TrapContext
  → trap_handler
  → syscall
  → __restore
  → sret
  → Mini Shell 继续运行
```

## 项目结构

```text
.
├── bootloader/
│   └── rustsbi-qemu.bin       # QEMU 使用的 RustSBI 固件
├── os/
│   ├── build.rs               # 将用户程序嵌入内核
│   ├── Makefile               # 内核构建和 QEMU 启动
│   └── src/
│       ├── main.rs            # 内核入口
│       ├── entry.asm          # 内核启动栈和汇编入口
│       ├── batch.rs           # 应用程序加载和批处理调度
│       ├── trap/              # TrapContext、寄存器和特权级切换
│       ├── syscall/           # syscall 分发及实现
│       ├── console.rs         # 内核输出
│       ├── sbi.rs             # RustSBI 调用封装
│       ├── sync/              # 单处理器内部可变性
│       └── linker-qemu.ld     # 内核链接脚本
├── user/
│   ├── src/
│   │   ├── lib.rs             # 用户程序入口和 read/write/exit
│   │   ├── syscall.rs         # ecall 封装
│   │   ├── linker.ld          # 用户程序固定链接地址
│   │   ├── bin/
│   │   │   ├── 00shell.rs     # Mini Shell
│   │   │   └── ...            # 原始测试程序
│   │   └── shell/
│   │       ├── input.rs       # 行输入和退格处理
│   │       ├── calc.rs        # 表达式解析和计算器
│   │       └── notes.rs       # 内存记事本
│   └── Makefile
├── rust-toolchain.toml
└── README.md
```

## 内存布局

当前版本没有页表，内核和用户程序使用同一物理地址空间。

| 地址或范围 | 内容 |
|---|---|
| `0x80200000` | 内核 `.text` |
| `0x80203000` | 内核 `.rodata` |
| `0x80204000..0x80206000` | `USER_STACK`，8 KiB |
| `0x80206000..0x80208000` | `KERNEL_STACK`，8 KiB |
| `0x80209000` | 内核 `.data`，包含嵌入的用户程序镜像 |
| `0x8020f000` | 启动栈和内核 `.bss` |
| `0x80400000` | 运行时用户程序 `.text/.rodata` |

Shell 的初始用户栈顶为：

```text
0x80204000 + 0x2000 = 0x80206000
```

函数局部变量由编译器通过 `sp` 和栈帧偏移访问。例如，`Notes.data` 的 2048 字节数组
不是全局变量，也不来自堆，而是 Shell `main()` 栈帧的一部分。

当前限制：

- 没有页表或虚拟地址空间
- 没有页级读、写、执行权限
- 用户栈物理存储位于内核 ELF 的静态区域
- 系统调用地址检查仅是软件防护
- 函数栈溢出没有 guard page 或硬件检测

## 构建产物

构建过程主要产生：

```text
user/target/riscv64gc-unknown-none-elf/release/00shell
user/target/riscv64gc-unknown-none-elf/release/00shell.bin
os/src/link_app.S
os/target/riscv64gc-unknown-none-elf/release/os
os/target/riscv64gc-unknown-none-elf/release/os.bin
```

`link_app.S` 由 `os/build.rs` 自动生成，通过 `.incbin` 将用户程序嵌入内核 `.data`。

加载用户程序时，内核将其复制到：

```text
0x80400000
```

单个用户程序大小上限为：

```text
0x20000 = 128 KiB
```

## 运行原始测试程序

项目保留了 rCore-Tutorial 原有的五个测试程序：

- `00hello_world`
- `01store_fault`
- `02power`
- `03priv_inst`
- `04priv_csr`

使用以下命令构建和运行：

```bash
cd os
make run KERNEL_APPS=00hello_world,01store_fault,02power,03priv_inst,04priv_csr
```

这些程序分别验证：

- 正常系统调用和退出
- 用户态存储异常
- 较长用户态计算
- 特权指令异常
- 特权 CSR 访问异常

## 静态检查

```bash
cd user
cargo fmt --check
cargo clippy --release --target riscv64gc-unknown-none-elf -- -D warnings
```

```bash
cd os
cargo fmt --check
cargo clippy --release -- -D warnings
```

## 当前边界

本项目当前实现的是“同一用户程序中的内置应用模块调度”，不是独立进程调度。

计算器和记事本由 Shell 通过函数调用启动并返回，因此不需要：

- `fork`
- `exec`
- ELF 动态加载
- 多进程上下文保存
- 文件系统
- 时钟中断
- 抢占式调度

后续如果要支持 Shell 启动独立用户程序，需要进一步实现：

- 用户程序加载接口
- 每个程序独立的用户栈
- Shell 与子程序的 TrapContext 保存和恢复
- 父子程序返回关系
- 或更完整的进程管理和地址空间

## 已知限制

- 输入编辑当前仅接受 ASCII 可打印字符
- 记事本不会持久化到磁盘
- 同一时刻只有一个用户程序运行
- 批处理程序共用一个用户栈
- 没有动态内存分配器
- 用户代码和内核代码没有硬件内存隔离
- 不支持的 syscall 仍会触发内核 panic

## 项目来源

项目基于 [rCore-Tutorial-v3](https://github.com/rcore-os/rCore-Tutorial-v3)
的 `ch2` 分支，并添加 Mini Shell、计算器、记事本、`read` syscall 和输入输出检查。

原始教程文档：

- [rCore-Tutorial-Book-v3](https://rcore-os.github.io/rCore-Tutorial-Book-v3/)

## License

本项目的许可证与仓库中的 [LICENSE](LICENSE) 文件保持一致。
