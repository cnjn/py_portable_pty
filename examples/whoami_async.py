#!/usr/bin/env python3
"""
异步版本的 whoami 示例

演示如何使用 asyncio 与 portable_pty 配合使用
"""

import asyncio
from concurrent.futures import ThreadPoolExecutor

from portable_pty import PtySystem, PtySize, CommandBuilder


async def main():
    loop = asyncio.get_event_loop()
    executor = ThreadPoolExecutor(max_workers=4)

    pty_system = PtySystem()

    pair = pty_system.openpty(PtySize(rows=24, cols=80))

    cmd = CommandBuilder("whoami")

    # 在 spawn 之前先获取 reader
    reader = pair.master.try_clone_reader()

    # 将 slave 移到另一个线程来阻塞并生成命令
    # 注意，这会隐式释放 slave 并关闭文件句柄
    # 这对于避免等待子进程时的死锁很重要！
    slave = pair.slave

    def spawn_command():
        return slave.spawn_command(cmd)

    child = await loop.run_in_executor(executor, spawn_command)

    # 获取写入器
    # 当写入器被丢弃时，EOF 将被发送到生成的程序
    writer = pair.master.take_writer()

    # 显式生成 EOF
    del writer

    # 异步读取输出（边运行边读取）
    def read_all():
        chunks = []
        while True:
            try:
                data = reader.read(4096)
                if not data:
                    break
                chunks.append(data)
            except Exception:
                break
        return b''.join(chunks)

    # 并发执行读取和等待
    read_task = loop.run_in_executor(executor, read_all)
    
    def wait_child():
        return child.wait()
    
    wait_task = loop.run_in_executor(executor, wait_child)
    
    # 先等待读取完成（EOF 表示进程退出）
    output_bytes = await read_task
    status = await wait_task
    
    print(f"child status: {status}")

    output = output_bytes.decode('utf-8', errors='replace')

    # 按行打印输出，转义特殊字符
    for line in output.splitlines():
        print(f"output: len={len(line)} {repr(line)}")


if __name__ == "__main__":
    asyncio.run(main())
