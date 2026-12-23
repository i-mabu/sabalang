# 📌 第7段階（乱数・リスト・関数・集計・履歴）のテスト
import tempfile
import unittest
from pathlib import Path

from sabalang import FakeDiscord, FakeGuild, FakeMember, SabaError

ROOT = Path(__file__).resolve().parent.parent

BOT = '''
bot "phase7" {
  intents guilds, guild_messages, message_content
}

store member {
  points: number default 100
}

history game_logs {
  limit 3
}

fn double(value: number) {
  return value * 2
}

fn fact(value: number) {
  if value <= 1 {
    return 1
  }
  return value * fact(value - 1)
}

command roll {
  description "乱数"
  reply "{random_int(1, 6)} {choice([\\"a\\", \\"b\\"])} {chance(1)}"
}

command lists {
  description "リスト"
  let items = [3, 1, 2]
  append(items, 4)
  let total = 0
  for item in items {
    if item == 1 {
      continue
    }
    if item == 4 {
      break
    }
    total += item
  }
  reply "{count(items)} {items[0]} {first(items)} {last(items)} {sum(items)} {total} {join(items, \\"-\\")} {join(keys({a: 1, b: 2}))}"
}

command funcs {
  description "関数"
  reply "{double(21)} {fact(5)}"
}

command hyphen-name {
  description "ハイフン"
  reply "ok"
}

command earn {
  description "記録"
  guild_only
  member_store.points += 10
  append_record("game_logs", member, {game: "dice", delta: 10})
  reply "{member_store.points} {count_records(\\"game_logs\\", member)}"
}

command ranking {
  description "ランキング"
  guild_only
  let lines = []
  for row in top_members("points", 10) {
    append(lines, "{row.rank}:{row.name}:{row.value}")
  }
  reply "{join(lines)} {store_count(\\"member\\", \\"points\\")} {store_sum(\\"member\\", \\"points\\")}"
}

command logs {
  description "履歴"
  guild_only
  let lines = []
  for entry in recent_records("game_logs", 20, member) {
    append(lines, "{entry.game}:{entry.delta}")
  }
  reply "{join(lines)}"
}
'''


class Phase7Test(unittest.TestCase):
    # 📌 乱数は種で再現できる
    def test_random_seed_reproducible(self) -> None:
        first = FakeDiscord.from_source(BOT, seed=42)
        second = FakeDiscord.from_source(BOT, seed=42)
        self.assertEqual(
            first.run_command("roll").replies,
            second.run_command("roll").replies)
        self.assertTrue(first.run_command("roll").replies[0].endswith("true"))

    # 📌 リストと繰り返し
    def test_lists_and_for(self) -> None:
        fake = FakeDiscord.from_source(BOT, seed=1)
        self.assertEqual(
            fake.run_command("lists").replies,
            ["4 3 3 4 10 5 3-1-2-4 a、b"])

    # 📌 関数と再帰
    def test_functions(self) -> None:
        fake = FakeDiscord.from_source(BOT, seed=1)
        self.assertEqual(fake.run_command("funcs").replies, ["42 120"])

    # 📌 ハイフン付きコマンド名
    def test_hyphen_command(self) -> None:
        fake = FakeDiscord.from_source(BOT, seed=1)
        self.assertEqual(fake.run_command("hyphen-name").replies, ["ok"])

    # 📌 ランキングと履歴
    def test_ranking_and_history(self) -> None:
        fake = FakeDiscord.from_source(BOT, seed=1)
        guild = FakeGuild(members=[])
        alice = FakeMember(id="1", name="alice", display_name="アリス")
        bob = FakeMember(id="2", name="bob", display_name="ボブ")
        guild.members = [alice, bob]
        fake.run_command("earn", member=alice, guild=guild)
        fake.run_command("earn", member=alice, guild=guild)
        fake.run_command("earn", member=bob, guild=guild)
        self.assertEqual(
            fake.run_command("ranking", member=alice, guild=guild).replies,
            ["1:アリス:120、2:ボブ:110 2 230"])
        self.assertEqual(
            fake.run_command("logs", member=alice, guild=guild).replies,
            ["dice:10、dice:10"])

    # 📌 履歴の保持上限とSQLite永続化
    def test_history_limit_and_sqlite(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "store.db"
            fake = FakeDiscord.from_source(BOT, seed=1, store_path=path)
            for _ in range(5):
                fake.run_command("earn")
            self.assertEqual(fake.run_command("logs").replies,
                             ["dice:10、dice:10、dice:10"])
            fake.close()
            reopened = FakeDiscord.from_source(BOT, seed=1, store_path=path)
            self.assertEqual(reopened.run_command("logs").replies,
                             ["dice:10、dice:10、dice:10"])
            reopened.close()

    # 📌 検査エラー
    def test_check_errors(self) -> None:
        cases = [
            'command x { description "x" reply "{random_int(6, 1)}" }',
            'command x { description "x" reply "{chance(2)}" }',
            'command x { description "x" reply "{choice(1)}" }',
            'fn choice(items) { return 1 }',
            'command x { description "x" reply "{append_record(\\"nope\\", member, {})}" }',
        ]
        for body in cases:
            source = 'bot "x" { intents guilds }\n' + body
            with self.assertRaises(SabaError, msg=body):
                FakeDiscord.from_source(source)

    # 📌 サンプル
    def test_sample(self) -> None:
        fake = FakeDiscord.from_file(ROOT / "examples" / "games.saba", seed=1)
        self.assertIn("今日のおみくじ", fake.run_command("omikuji").replies[0])
        fake.run_command("dice")
        self.assertIn("ランキング", fake.run_command("ranking").replies[0])
        self.assertIn("履歴", fake.run_command("game-logs").replies[0])


if __name__ == "__main__":
    unittest.main()
