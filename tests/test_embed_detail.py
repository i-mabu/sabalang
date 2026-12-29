# 📌 受信した埋め込みの詳細取得のテスト
"""message.embeds の平らなレコード形を確かめる。

実Discordへは接続しない。フィールド・フッター・色・画像・
サムネイル・著者・タイムスタンプが、送信時と同じ名前で
読めること、無い項目が空文字・0・空リストになることを見る。
"""

import unittest
from datetime import datetime, timezone
from pathlib import Path
from types import SimpleNamespace

from sabalang import FakeDiscord
from sabalang.discord_adapter import _MessageView
from sabalang.runtime import embed_record

ROOT = Path(__file__).resolve().parent.parent

HEADER = (
    'bot "embedbot" {\n'
    "  intents guilds, guild_messages, message_content\n"
    "}\n"
)

# 💡 テスト用の埋め込み（平らな形式と入れ子形式の両方で使う）
FLAT = {
    "title": "題名",
    "description": "説明",
    "url": "https://example.com/page",
    "type": "rich",
    "color": 0x5865F2,
    "timestamp": "2026-12-27T01:00:00+00:00",
    "footer": "フッター",
    "footer_icon": "https://example.com/footer.png",
    "author": "著者",
    "author_url": "https://example.com/author",
    "author_icon": "https://example.com/author.png",
    "thumbnail": "https://example.com/thumb.png",
    "image": "https://example.com/image.png",
    "fields": [
        {"name": "項目1", "value": "値1", "inline": True},
        {"name": "項目2", "value": "値2"},
    ],
}


class EmbedRecordTest(unittest.TestCase):
    # 🧪 平らな形式がそのまま読め、色が #RRGGBB になる
    def test_flat_record(self):
        record = embed_record(FLAT)
        self.assertEqual(record["title"], "題名")
        self.assertEqual(record["color"], "#5865F2")
        self.assertEqual(record["footer"], "フッター")
        self.assertEqual(record["author"], "著者")
        self.assertEqual(record["thumbnail"],
                         "https://example.com/thumb.png")
        self.assertEqual(record["image"],
                         "https://example.com/image.png")
        self.assertEqual(record["timestamp"],
                         "2026-12-27T01:00:00+00:00")
        self.assertEqual(record["field_count"], 2)
        self.assertEqual(record["fields"][0],
                         {"name": "項目1", "value": "値1",
                          "inline": True})
        self.assertEqual(record["fields"][1]["inline"], False)

    # 🧪 入れ子形式（Discordの生JSON形）も同じレコードになる
    def test_nested_record(self):
        record = embed_record({
            "title": "題名",
            "color": "#00ff00",
            "footer": {"text": "フッター",
                       "icon_url": "https://example.com/f.png"},
            "author": {"name": "著者",
                       "url": "https://example.com/a",
                       "icon_url": "https://example.com/a.png"},
            "thumbnail": {"url": "https://example.com/t.png",
                          "width": 80, "height": 60},
            "image": {"url": "https://example.com/i.png",
                      "width": 640, "height": 480},
            "video": {"url": "https://example.com/v.mp4"},
            "provider": {"name": "提供元",
                         "url": "https://example.com"},
        })
        self.assertEqual(record["color"], "#00FF00")
        self.assertEqual(record["footer"], "フッター")
        self.assertEqual(record["footer_icon"],
                         "https://example.com/f.png")
        self.assertEqual(record["author"], "著者")
        self.assertEqual(record["thumbnail_width"], 80)
        self.assertEqual(record["image_height"], 480)
        self.assertEqual(record["video"],
                         "https://example.com/v.mp4")
        self.assertEqual(record["provider"], "提供元")

    # 🧪 無い項目は空文字・0・空リストで、存在確認が要らない
    def test_empty_record(self):
        record = embed_record({})
        self.assertEqual(record["title"], "")
        self.assertEqual(record["color"], "")
        self.assertEqual(record["footer"], "")
        self.assertEqual(record["fields"], [])
        self.assertEqual(record["field_count"], 0)
        self.assertEqual(record["image_width"], 0)
        self.assertEqual(embed_record(None)["title"], "")


class EmbedMessageViewTest(unittest.TestCase):
    # 🧪 discord.py形の埋め込みが詳細まで読める
    def test_message_view_embeds(self):
        raw_embed = SimpleNamespace(
            title="題名", description="説明",
            url="https://example.com/page", type="rich",
            color=SimpleNamespace(value=0x5865F2),
            timestamp=datetime(2026, 12, 27, 1, 0,
                               tzinfo=timezone.utc),
            footer=SimpleNamespace(
                text="フッター",
                icon_url="https://example.com/footer.png"),
            author=SimpleNamespace(
                name="著者", url="https://example.com/author",
                icon_url="https://example.com/author.png"),
            thumbnail=SimpleNamespace(
                url="https://example.com/thumb.png",
                width=80, height=60),
            image=SimpleNamespace(
                url="https://example.com/image.png",
                width=640, height=480),
            video=None, provider=None,
            fields=[SimpleNamespace(
                name="項目1", value="値1", inline=True)],
        )
        raw = SimpleNamespace(
            id=123, content="本文",
            author=SimpleNamespace(id=456, name="投稿者"),
            channel=SimpleNamespace(id=789, name="部屋"),
            guild=None, embeds=[raw_embed],
        )
        view = _MessageView(raw)
        self.assertEqual(view.embed_count, 1)
        record = view.embeds[0]
        self.assertEqual(record["color"], "#5865F2")
        self.assertEqual(record["footer"], "フッター")
        self.assertEqual(record["author"], "著者")
        self.assertEqual(record["image_width"], 640)
        self.assertEqual(record["thumbnail_height"], 60)
        self.assertEqual(record["fields"][0]["value"], "値1")
        self.assertTrue(
            record["timestamp"].startswith("2026-12-27T01:00:00"))


class EmbedHandlerTest(unittest.TestCase):
    # 🧪 .saba から dict_get で詳細が読める（削除イベント）
    def test_delete_handler_reads_embed_detail(self):
        fake = FakeDiscord.from_source(HEADER + """
on message_delete {
  for emb in message.embeds {
    let fields = dict_get(emb, "fields", [])
    log "{dict_get(emb, \\"title\\", \\"\\")} {dict_get(emb, \\"color\\", \\"\\")} {dict_get(emb, \\"footer\\", \\"\\")} {dict_get(emb, \\"author\\", \\"\\")} {dict_get(emb, \\"field_count\\", 0)}"
    for item in fields {
      log "{dict_get(item, \\"name\\", \\"\\")}={dict_get(item, \\"value\\", \\"\\")}"
    }
  }
}
""", "test.saba")
        result = fake.dispatch_message_delete("", embeds=[FLAT])
        self.assertEqual(
            result.logs,
            ["題名 #5865F2 フッター 著者 2", "項目1=値1",
             "項目2=値2"])

    # 🧪 他言語実行系にも同じ名前の埋め込みレコードがある
    def test_other_runtimes_have_embed_record(self):
        # 💡 埋め込みレコードとメッセージ文脈が別ファイルの実行系もある
        expected = [
            ["runtimes/node/saba-vm.mjs"],
            ["runtimes/typescript/src/vm.ts",
             "runtimes/typescript/src/discord.ts"],
            ["runtimes/go/discord.go"],
            ["runtimes/csharp/Discord.cs"],
            ["runtimes/java/SabaVm.java"],
            ["runtimes/rust/discord/src/main.rs",
             "runtimes/rust/discord/src/host.rs"],
        ]
        for relatives in expected:
            text = "".join(
                (ROOT / relative).read_text(encoding="utf-8")
                for relative in relatives)
            label = ", ".join(relatives)
            self.assertIn("field_count", text, label)
            self.assertIn("footer_icon", text, label)
            self.assertIn("embed_count", text, label)


if __name__ == "__main__":
    unittest.main()
