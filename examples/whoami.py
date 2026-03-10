#!/usr/bin/env python3
"""
运行 whoami 命令的示例

这是一个概念上简单的示例，但由于涉及多个管道，
如果不注意这些管道，很容易被阻塞/死锁！
"""

import sys
import time
import threading
from queue import Queue

from portable_pty import PtySystem, PtySize, CommandBuilder


def main():
    pty_system = PtySystem()

    pair = pty_system.openpty(PtySize(rows=24, cols=80))

    cmd = CommandBuilder("whoami")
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
    # 当写入器被丢弃时，EOF 将被发送到生成的程序
    # 即使你不向其 stdin 发送任何内容，也必须获取写入器
    # 以便生成 EOF，否则你可能会死锁
    writer = pair.master.take_writer()

    if sys.platform == 'darwin':
        # macOS 特性：在允许写入器被丢弃之前，
        # 必须启动子进程和读取器并允许短暂的宽限期运行
        # 否则，我们发送到内核以触发 EOF 的数据
        # 会与读取器读取的数据交错！
        time.sleep(0.02)

    # 此示例不需要写入任何内容，但如果你想向子进程发送数据，
    # 可以这样做：
    to_write = ""
    if to_write:
        writer.write_all(to_write.encode())

    # 释放写入器以发送 EOF
    del writer

    # 等待子进程完成
    status = child.wait()
    print(f"child status: {status}")

    # 现在等待读取器线程读取输出
    reader_thread.join(timeout=5)
    output = output_queue.get()

    # 打印输出，转义特殊字符
    # 因为 windows conpty 实现会在输出流中合成标题更改转义序列
    # 在另一个终端中原始打印这些会令人困惑
    print("output: ", repr(output))


if __name__ == "__main__":
    main()
