#!/usr/bin/env python3
"""
交互式 Bash Shell 示例

演示如何使用 portable_pty 生成一个 Bash shell
并进行交互式输入输出
"""

import sys
import tty
import termios
import threading

from portable_pty import PtySystem, PtySize, CommandBuilder


def main():
    pty_system = PtySystem()

    # 打开指定大小的 PTY
    pair = pty_system.openpty(PtySize(rows=24, cols=80))

    # 设置启动 Bash 的命令
    cmd = CommandBuilder("zsh")
    child = pair.slave.spawn_command(cmd)
    # spawn_command 会自动释放 slave

    # 获取读写器
    reader = pair.master.try_clone_reader()
    writer = pair.master.take_writer()

    # 读取线程：从 PTY 读取数据并打印到标准输出
    def read_from_pty():
        while True:
            try:
                data = reader.read(1024)
                if not data:
                    break
                output = data.decode('utf-8', errors='replace')
                print(output, end='', flush=True)
            except Exception:
                break

    reader_thread = threading.Thread(target=read_from_pty, daemon=True)
    reader_thread.start()

    # 保存原始终端设置
    stdin_fd = sys.stdin.fileno()
    old_settings = termios.tcgetattr(stdin_fd)

    try:
        # 设置终端为 raw 模式（禁用本地回显，逐字符读取）
        tty.setraw(stdin_fd)

        while True:
            # 逐字符读取
            ch = sys.stdin.read(1)
            if not ch:  # EOF
                writer.write_all(b"\x04")
                writer.flush()
                break

            # 发送给 PTY
            writer.write_all(ch.encode())
            writer.flush()

            # Ctrl+D 退出
            if ch == '\x04':
                break

    except KeyboardInterrupt:
        writer.write_all(b"\x03")
        writer.flush()
    finally:
        # 恢复终端设置
        termios.tcsetattr(stdin_fd, termios.TCSADRAIN, old_settings)

    print("\nWaiting for shell to exit...")
    status = child.wait()
    print(f"Shell exited with status: {status}")


if __name__ == "__main__":
    main()
