# 📌 リファレンス案内
"""組み込み・宣言・文・CLIの名前を引ける目録。

エディタの補完・ホバーと `saba reference` で同じ目録を使う。
秘密値は扱わず、名前と短い説明だけを返す。
"""

from dataclasses import dataclass

from .checker import BUILTIN_NAMES, EVENT_INTENTS, KNOWN_INTENTS
from .checker import OPTION_TYPES, PERMISSIONS
from .errors import suggestion_suffix
from .parser import RESERVED


# 📌 目録の1件
@dataclass(frozen=True)
class ReferenceEntry:
    """名前・分類・短い説明・使い方の例。"""

    name: str
    kind: str
    summary: str
    example: str = ""


# 📌 宣言と文の説明
_DECLARATIONS = (
    ("bot", "Botの名前とintentなどを宣言します。",
     'bot "pingbot" {\n  intents guilds\n}'),
    ("command", "スラッシュコマンドを宣言します。",
     'command ping {\n  description "応答速度を確認します"\n'
     '  reply "pong"\n}'),
    ("command_group", "サブコマンドをまとめるグループを宣言します。",
     "command_group config {\n  command set {\n"
     '    description "設定します"\n  }\n}'),
    ("context_menu", "ユーザー／メッセージ用コンテキストメニューを"
     "宣言します。", 'context_menu user "プロフィール" {\n'
     '  reply "こんにちは"\n}'),
    ("prefix_command", "プレフィックスコマンドを宣言します。",
     'prefix_command echo {\n  description "そのまま返します"\n}'),
    ("on", "イベントハンドラを宣言します（例: on ready、on message）。",
     'on message {\n  reply "こんにちは"\n}'),
    ("store", "保存する項目を宣言します（guild / member / global）。",
     "store member {\n  points: number default 0\n}"),
    ("schedule", "定時実行を宣言します。",
     "schedule morning daily at \"09:00\" {\n"
     '  log "おはようございます"\n}'),
    ("reminder", "あとで実行する処理を宣言します。",
     "reminder greet(name: string) {\n"
     '  log "こんにちは"\n}'),
    ("history", "履歴を残す項目を宣言します。",
     "history games {\n  limit 100\n}"),
    ("modal", "モーダル（入力フォーム）を宣言します。",
     'modal application {\n  title "申請"\n}'),
    ("fn", "関数を宣言します。引数は10個までです。",
     "fn double(value: number) -> number {\n"
     "  return value * 2\n}"),
    ("import", "同じフォルダ配下の .saba ファイルを取り込みます。",
     'import "parts/commands.saba"'),
    ("extension", "拡張機能の利用を宣言します。",
     "extension voice"),
)

_STATEMENTS = (
    ("let", "変数を宣言します。", "let total = 1 + 2"),
    ("if", "条件で分岐します。else も使えます。",
     'if message.content contains "おはよう" {\n'
     '  reply "おはようございます"\n}'),
    ("else", "if の条件に合わない場合の処理を書きます。", ""),
    ("for", "リストなどを繰り返します。",
     "for item in items {\n  log item\n}"),
    ("while", "条件が成り立つ間、繰り返します（上限あり）。", ""),
    ("break", "繰り返しを抜けます。", ""),
    ("continue", "次の繰り返しへ進みます。", ""),
    ("return", "関数から値を返します。", "return value"),
    ("reply", "コマンドやメッセージへ返信します。",
     'reply "pong"'),
    ("send", "チャンネルへメッセージを送ります。",
     'send channel "お知らせ"'),
    ("log", "ログへ出力します。", 'log "起動しました"'),
    ("stop", "現在の処理を止めます。", "stop"),
    ("defer", "応答を遅らせることをDiscordへ伝えます。", "defer"),
    ("followup", "defer のあとに追加の応答を送ります。", ""),
    ("edit_message", "送信済みメッセージを編集します。", ""),
    ("show_modal", "モーダルを表示します。", ""),
    ("try", "エラーを受け止める処理を書きます。catch と組み合わせます。",
     "try {\n  reply \"ok\"\n} catch error {\n"
     "  log error\n}"),
    ("catch", "try で起きたエラーを受け止めます。", ""),
    ("finally", "成功・失敗にかかわらず最後に実行します。", ""),
    ("throw", "エラーを発生させます。", 'throw "失敗しました"'),
    ("remind", "reminder の実行を予約します。", ""),
    ("description", "コマンドの説明を書きます。",
     'description "応答速度を確認します"'),
    ("option", "コマンドのオプションを宣言します。",
     "option fruit: string required"),
    ("permission", "実行者に必要な権限を宣言します。",
     "permission manage_guild"),
    ("bot_permission", "Botに必要な権限を宣言します。",
     "bot_permission send_messages"),
    ("guild_only", "サーバー内だけで使えるようにします。", "guild_only"),
    ("owner_only", "Botオーナーだけが使えるようにします。", "owner_only"),
    ("ephemeral", "本人だけに見える返信にします。",
     'reply ephemeral "本人だけに見えます"'),
    ("silent", "通知なしで送信します（メンションしても通知されません）。"
     "単文送信の後ろか、返信ブロックの中に書きます。",
     'send channel "お知らせ" silent'),
    ("embed", "Embed（埋め込みメッセージ）を作ります。", ""),
    ("buttons", "ボタンの並びを作ります。", ""),
    ("button", "ボタンを1つ作ります。", ""),
    ("select", "選択メニューを作ります。", ""),
    ("pages", "ページ送りのメッセージを作ります。", ""),
    ("components", "Components V2 のレイアウトを作ります。", ""),
)

# 📌 CLIコマンドの説明
_CLI = (
    ("check", "接続せずに構文と定義を検査します。",
     "saba check bot.saba"),
    ("new", "新しいBotプロジェクトを作ります。", "saba new mybot"),
    ("test", "偽Discordで動作確認します（接続しません）。", "saba test ."),
    ("doctor", "接続せずに環境と設定を診断します（トークンは出しません）。",
     "saba doctor bot.saba"),
    ("run", "Botを実行します。--dry-run は接続しません。",
     "saba run --dry-run bot.saba --command ping"),
    ("sync", "コマンド登録だけを同期します。", "saba sync bot.saba"),
    ("compile", "中間表現（IR）へコンパイルします。",
     "saba compile bot.saba --out bot.ir.json"),
    ("recompile", "主要言語のプロジェクトへ再コンパイルします。",
     "saba recompile bot.saba --to go --out mybot-go"),
    ("import-store", "既存JSON / CSV / SQLiteからstoreへ取り込みます。",
     "saba import-store bot.saba --from data.json"),
    ("reference", "組み込み・宣言・文の名前を検索します。",
     "saba reference reply"),
    ("format", ".saba ファイルを整形します（--check / --write）。",
     "saba format bot.saba --check"),
    ("lsp", "エディタ向け言語サーバーを起動します（stdio）。",
     "saba lsp"),
    ("voice-sidecar",
     "音声サイドカーを起動します（localhost限定）。"
     "各言語の実行系は音声操作をここへ委譲します。",
     "saba voice-sidecar"),
    ("self-update",
     "新しいリリースを確認し、更新します（--check で確認のみ）。"
     "Python版では更新コマンドを案内します。",
     "saba self-update --check"),
)


# 📌 目録の組み立て
def reference_entries() -> tuple[ReferenceEntry, ...]:
    """全分類の目録を返す。"""
    entries: list[ReferenceEntry] = []
    for name, summary, example in _DECLARATIONS:
        entries.append(ReferenceEntry(name, "宣言", summary, example))
    for name, summary, example in _STATEMENTS:
        entries.append(ReferenceEntry(name, "文", summary, example))
    for name, summary, example in _CLI:
        entries.append(ReferenceEntry(name, "CLI", summary, example))
    for name in sorted(BUILTIN_NAMES):
        entries.append(ReferenceEntry(
            name, "組み込み",
            "組み込み関数です。詳しい引数は日本語マニュアルと"
            "サンプル索引を見てください。",
            f"{name}(...)"))
    for name in sorted(EVENT_INTENTS):
        entries.append(ReferenceEntry(
            name, "イベント",
            f"on {name} で受け取るイベントです。"
            f"必要なintentは {EVENT_INTENTS[name]} です。",
            f"on {name} {{\n}}"))
    entries.append(ReferenceEntry(
        "ready", "イベント", "Botが起動して接続できたときに呼ばれます。",
        'on ready {\n  log "ログインしました"\n}'))
    for name in sorted(KNOWN_INTENTS):
        note = "（特権intent。開発者ポータル側の有効化も必要です）" \
            if name in {"message_content", "guild_members",
                        "guild_presences"} else ""
        entries.append(ReferenceEntry(
            name, "intent", f"bot宣言の intents に書く名前です{note}。",
            f"intents {name}"))
    for name in sorted(OPTION_TYPES):
        entries.append(ReferenceEntry(
            name, "オプション型",
            "コマンドオプションの型です。",
            f"option value: {name}"))
    for name in sorted(PERMISSIONS):
        entries.append(ReferenceEntry(
            name, "権限",
            "permission / bot_permission に書く権限名です。"
            "必要なものだけを付けてください。",
            f"permission {name}"))
    known = {entry.name for entry in entries}
    for name in sorted(RESERVED - known):
        entries.append(ReferenceEntry(
            name, "予約語", "SabaLangの予約語です。名前には使えません。"))
    return tuple(entries)


# 📌 検索
def search_reference(
        query: str = "",
        kind: str | None = None) -> tuple[ReferenceEntry, ...]:
    """名前・分類・説明に含まれる語で目録を絞る。"""
    needle = query.strip().lower()
    result = []
    for entry in reference_entries():
        if kind and entry.kind != kind:
            continue
        if needle and needle not in entry.name.lower() \
                and needle not in entry.kind.lower() \
                and needle not in entry.summary.lower():
            continue
        result.append(entry)
    # 💡 完全一致を先頭へ寄せる
    result.sort(key=lambda entry: (
        entry.name.lower() != needle, entry.kind, entry.name))
    return tuple(result)


# 📌 1件の表示
def format_entry(entry: ReferenceEntry) -> str:
    """CLIとホバーで使う表示文を返す。"""
    lines = [f"{entry.name}（{entry.kind}）", entry.summary]
    if entry.example:
        lines.append("例:")
        lines.extend(f"  {line}" for line in entry.example.splitlines())
    return "\n".join(lines)


# 📌 見つからない場合の案内
def not_found_message(query: str) -> str:
    """近い名前があれば添えて、見つからない理由を返す。"""
    names = [entry.name for entry in reference_entries()]
    suffix = suggestion_suffix(query, names)
    base = f"「{query}」に合う項目が見つかりませんでした。"
    hint = "saba reference だけを実行すると分類の一覧が出ます。"
    return f"{base}{suffix}{hint}" if suffix else f"{base}{hint}"


# 📌 分類の一覧
def reference_kinds() -> tuple[tuple[str, int], ...]:
    """分類と件数を返す。"""
    counts: dict[str, int] = {}
    for entry in reference_entries():
        counts[entry.kind] = counts.get(entry.kind, 0) + 1
    return tuple(sorted(counts.items()))
