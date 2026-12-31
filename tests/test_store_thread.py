# 📌 store専用スレッドと計測のテスト
"""SQLiteの競合待ちでイベントループを止めないことの検証。"""

import asyncio
import sqlite3
import tempfile
import threading
import unittest
from pathlib import Path

from sabalang.store import MemoryStore, SqliteStore


class StoreThreadTest(unittest.IsolatedAsyncioTestCase):
    async def test_sqlite_run_async_uses_dedicated_thread(self):
        with tempfile.TemporaryDirectory() as tmp:
            store = SqliteStore(Path(tmp) / "s.db")
            try:
                main_thread = threading.get_ident()
                worker = await store.run_async(threading.get_ident)
                self.assertNotEqual(worker, main_thread)
                await store.run_async(
                    store.set, "member", "1", "points", 42)
                value = await store.run_async(
                    store.get, "member", "1", "points")
                self.assertEqual(value, 42)
                stats = store.timing_stats()
                self.assertGreaterEqual(stats["write_count"], 1)
                self.assertGreaterEqual(stats["read_count"], 1)
                self.assertIn("slow_count", stats)
            finally:
                store.close()

    async def test_memory_run_async_is_direct(self):
        store = MemoryStore()
        worker = await store.run_async(threading.get_ident)
        self.assertEqual(worker, threading.get_ident())

    async def test_contention_does_not_block_event_loop(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "s.db"
            store = SqliteStore(path)
            other = sqlite3.connect(str(path), isolation_level=None)
            try:
                await store.run_async(
                    store.set, "member", "1", "points", 1)
                # 💡 他プロセス相当の書き込みロックを保持する
                other.execute("BEGIN IMMEDIATE")
                other.execute(
                    "UPDATE sabalang_store SET value='2' "
                    "WHERE scope='member'")
                write = asyncio.create_task(store.run_async(
                    store.set, "member", "1", "points", 3))
                ticks = 0
                for _ in range(10):
                    await asyncio.sleep(0.02)
                    ticks += 1
                # 💡 書き込みが待っている間もループは進む
                self.assertEqual(ticks, 10)
                self.assertFalse(write.done())
                other.execute("ROLLBACK")
                await asyncio.wait_for(write, timeout=10)
                value = await store.run_async(
                    store.get, "member", "1", "points")
                self.assertEqual(value, 3)
            finally:
                other.close()
                store.close()


if __name__ == "__main__":
    unittest.main()
