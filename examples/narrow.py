#!/usr/bin/env python3
"""
固定终端宽度运行命令

以固定的终端大小运行命令，用于保持 --help 输出在合理的宽度内
用法: python narrow.py <command> [args...]
"""

import sys
import time
import threading
from queue import Queue

from portable_pty import PtySystem, PtySize, CommandBuilder


def main():
    if len(sys.argv) < 2:
        print("Usage: python narrow.py <command> [args...]", file=sys.stderr)
        sys.exit(1)

    pty_system = PtySystem()

    pair = pty_system.openpty(PtySize(rows=24, cols=80))

    # 从命令行参数构建命令
    cmd = CommandBuilder(sys.argv[1])
    if len(sys.argv) > 2:
        cmd.args(sys.argv[2:])

    child = pair.slave.spawn_command(cmd)

    # 在另一个线程中读取输出
    # 这很重要，因为很容易遇到读/写缓冲区填满
    # 并阻塞你的进程或生成的进程的情况
    output_queue: Queue[str] = Queue()
    reader = pair.master.try_clone_reader()

    def read_output():
        """读取子进程输出"""
        chunks = []
        while True:
            try:
                data = reader.read(4096)
                if not data:
                    break
                chunks.append(data.decode('utf-8', errors='replace'))
            except Exception:
                break
        output_queue.put(''.join(chunks))

    reader_thread = threading.Thread(target=read_output, daemon=True)
    reader_thread.start()

    # 获取写入器
    writer = pair.master.take_writer()

    if sys.platform == 'darwin':
        # macOS 特性：在允许写入器被丢弃之前，
        # 必须启动子进程和读取器并允许短暂的宽限期运行
        time.sleep(0.02)

    # 此示例不需要写入任何内容，但如果需要可以这样做：
    to_write = ""
    if to_write:
        # 为避免读取和等待时的死锁，
        # 我们在不同的线程中向子进程的 stdin 发送数据
        def write_input():
            writer.write_all(to_write.encode())
        threading.Thread(target=write_input).start()

    # 释放写入器以发送 EOF
    del writer

    # 等待子进程完成
    status = child.wait()
    print(f"child status: {status}", file=sys.stderr)

    # 现在等待读取器线程读取输出
    reader_thread.join(timeout=5)
    output = output_queue.get()

    # 将 \r\n 替换为 \n
    output = output.replace("\r\n", "\n")

    print(output, end='')


if __name__ == "__main__":
    main()
