# py_portable_pty

[English](README.md) | 中文

> **声明**：由 Qoder 基于"极致模型"生成，可能有未知 bug，请谨慎识别。

Python 绑定 for [portable-pty](https://crates.org.cn/crates/portable-pty) - 跨平台伪终端 (PTY) 库。

基于 Rust 和 PyO3 构建，提供高性能的跨平台 PTY 操作接口。

## 功能特性

- **跨平台支持**：支持 Windows、macOS 和 Linux
- **高性能**：基于 Rust 实现，使用 PyO3 绑定
- **完整 API**：提供 PTY 创建、进程管理、I/O 操作等完整功能
- **类型安全**：包含完整的类型注解 (.pyi)
- **线程安全**：支持多线程环境下的并发操作

## 安装

### 从源码构建

需要 Rust 工具链和 maturin：

```bash
# 安装 maturin
pip install maturin

# 构建并安装
maturin develop

# 或构建 wheel
maturin build --release
```

### 依赖要求

- Python >= 3.8
- Rust >= 1.70
- 支持 CPython 和 PyPy

## 快速开始

```python
from portable_pty import PtySystem, PtySize, CommandBuilder

# 创建 PTY 系统
pty_system = PtySystem()

# 创建 PTY 对
size = PtySize(rows=24, cols=80)
pair = pty_system.openpty(size)

# 在 PTY 中运行命令
cmd = CommandBuilder("whoami")
child = pair.slave.spawn_command(cmd)

# 获取读取器和写入器
reader = pair.master.try_clone_reader()
writer = pair.master.take_writer()

# 读取输出
output = reader.read(4096)
print(output.decode())

# 等待进程完成
status = child.wait()
print(f"Exit code: {status.exit_code}")
```

## API 概览

### 核心类

| 类 | 描述 |
|---|---|
| `PtySystem` | PTY 系统接口，用于创建 PTY 对 |
| `PtyPair` | 包含 master 和 slave 的 PTY 对 |
| `MasterPty` | PTY 主端，用于读写和控制 |
| `SlavePty` | PTY 从端，用于生成子进程 |
| `PtySize` | 终端尺寸配置 |
| `CommandBuilder` | 命令构建器 |
| `Child` | 子进程句柄 |
| `PtyReader` | PTY 读取器 |
| `PtyWriter` | PTY 写入器 |
| `ExitStatus` | 进程退出状态 |

### 完整示例

#### 交互式 Bash Shell

```python
import sys
import tty
import termios
import threading
from portable_pty import PtySystem, PtySize, CommandBuilder

pty_system = PtySystem()
pair = pty_system.openpty(PtySize(rows=24, cols=80))

# 启动 bash
cmd = CommandBuilder("bash")
child = pair.slave.spawn_command(cmd)

reader = pair.master.try_clone_reader()
writer = pair.master.take_writer()

# 读取线程
def read_from_pty():
    while True:
        data = reader.read(1024)
        if not data:
            break
        print(data.decode('utf-8', errors='replace'), end='', flush=True)

threading.Thread(target=read_from_pty, daemon=True).start()

# 设置 raw 模式
stdin_fd = sys.stdin.fileno()
old_settings = termios.tcgetattr(stdin_fd)
tty.setraw(stdin_fd)

try:
    while True:
        ch = sys.stdin.read(1)
        if ch == '\x04':  # Ctrl+D
            break
        writer.write_all(ch.encode())
        writer.flush()
finally:
    termios.tcsetattr(stdin_fd, termios.TCSADRAIN, old_settings)

status = child.wait()
```

更多示例请查看 [`examples/`](examples/) 目录。

## 项目结构

```
.
├── src/lib.rs              # Rust 源码 (PyO3 绑定)
├── python_src/portable_pty/ # Python 包
│   ├── __init__.py
│   └── portable_pty.pyi    # 类型注解
├── examples/               # 使用示例
├── Cargo.toml             # Rust 配置
└── pyproject.toml         # Python 配置
```

## 技术栈

- **Rust**: 核心逻辑实现
- **PyO3**: Python-Rust 绑定
- **maturin**: Python 包构建工具
- **portable-pty**: 底层 PTY 库

## 注意事项

1. **写入器必须获取**: 即使不需要写入数据，也必须调用 `take_writer()`，否则可能导致死锁
2. **macOS 特殊处理**: 在 macOS 上，获取写入器后建议短暂延迟 (~20ms) 再释放，避免数据交错
3. **多线程读取**: 建议在单独线程中读取 PTY 输出，避免阻塞

## License

MIT License
