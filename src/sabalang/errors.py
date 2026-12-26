# 📌 エラー型
"""行番号付き日本語エラー。"""

import difflib
from collections.abc import Iterable


# 📌 名前の正規化
def _normalize(name: str) -> str:
    # 💡 大文字小文字とハイフン／アンダースコアの違いは
    # 💡 打ち間違いとして同じものとみなす
    return name.strip().lower().replace("-", "_").replace(" ", "_")


# 📌 単数形への寄せ
def _singular(name: str) -> str:
    # 💡 guild_messages のように区切りごとの複数形も寄せる
    parts = []
    for part in name.split("_"):
        if len(part) > 3 and part.endswith("ies"):
            part = part[:-3] + "y"
        elif len(part) > 3 and part.endswith(
                ("ses", "xes", "zes", "ches", "shes")):
            part = part[:-2]
        elif len(part) > 1 and part.endswith("s") \
                and not part.endswith("ss"):
            part = part[:-1]
        parts.append(part)
    return "_".join(parts)


# 📌 編集距離
def _edit_distance(left: str, right: str) -> int:
    # 💡 入れ替え（ab と ba）も1回の打ち間違いとして数える
    rows = len(left) + 1
    cols = len(right) + 1
    dist = [[0] * cols for _ in range(rows)]
    for i in range(rows):
        dist[i][0] = i
    for j in range(cols):
        dist[0][j] = j
    for i in range(1, rows):
        for j in range(1, cols):
            cost = 0 if left[i - 1] == right[j - 1] else 1
            dist[i][j] = min(
                dist[i - 1][j] + 1,
                dist[i][j - 1] + 1,
                dist[i - 1][j - 1] + cost,
            )
            if (i > 1 and j > 1
                    and left[i - 1] == right[j - 2]
                    and left[i - 2] == right[j - 1]):
                dist[i][j] = min(dist[i][j], dist[i - 2][j - 2] + 1)
    return dist[-1][-1]


# 📌 近さの点数
def _score(name: str, candidate: str) -> float:
    # 💡 1.0に近いほど確かで、基準未満は案内しない
    normalized = _normalize(name)
    target = _normalize(candidate)
    if not normalized or not target:
        return 0.0
    if normalized == target:
        return 1.0
    if _singular(normalized) == _singular(target):
        return 0.98
    score = difflib.SequenceMatcher(
        None, normalized, target).ratio()
    # 💡 接頭辞が一致していて、残りが短ければ途中まで
    # 💡 書いた打ち間違いとして扱う
    shorter, longer = sorted((normalized, target), key=len)
    if len(shorter) >= 3 and longer.startswith(shorter):
        coverage = len(shorter) / len(longer)
        if coverage >= 0.55:
            score = max(score, 0.75 + 0.2 * coverage)
    # 💡 編集距離が小さいものは、文字の並びの近さだけでは
    # 💡 拾えない入れ替えや1文字違いも拾う
    distance = _edit_distance(normalized, target)
    if distance == 1 and normalized[0] == target[0]:
        score = max(score, 0.92)
    elif distance == 2 and len(normalized) >= 6:
        score = max(score, 0.85)
    elif distance == 3 and len(normalized) >= 12:
        score = max(score, 0.80)
    # 💡 ja-JP のように短い接尾辞が付いただけの形も拾う
    if (len(target) >= 2 and normalized.startswith(target + "_")
            and len(normalized) - len(target) - 1 <= 3):
        score = max(score, 0.90)
    # 💡 区切りの数が違うものは、別の名前の可能性が高いため下げる
    # 💡 （例: guild_m に対して guilds を出さない）
    if normalized.count("_") != target.count("_"):
        score -= 0.15
    return score


# 📌 打ち間違いの候補
def suggestion_suffix(name: str, candidates: Iterable[str]) -> str:
    """近い名前があれば「もしかして」案内を返す。

    大文字小文字・ハイフン／アンダースコア・単数形／複数形の
    違い、接頭辞の一致、編集距離が小さいものを候補にする。
    近い候補が複数ある場合は最大3件まで並べ、遠い場合は
    空文字列を返して誤った案内を出さない。
    """
    # 💡 短い名前は似ていない候補を出しやすいため、基準を上げる
    cutoff = 0.75 if len(name) < 5 else 0.72
    scored = []
    for candidate in sorted(set(candidates)):
        if candidate == name:
            continue
        score = _score(name, candidate)
        if score >= cutoff:
            scored.append((score, candidate))
    if not scored:
        return ""
    scored.sort(key=lambda item: (-item[0], item[1]))
    best = scored[0][0]
    # 💡 最上位と点数が近いものだけを並べる。ほぼ確実な候補が
    # 💡 あるときは、それより弱い候補を混ぜない
    margin = 0.02 if best >= 0.98 else 0.07
    matches = [candidate for score, candidate in scored
               if score >= best - margin][:3]
    return f"もしかして {' / '.join(matches)} ですか。"


class SabaError(Exception):
    """利用者へそのまま見せられるエラー。"""

    def __init__(
        self,
        message: str,
        line: int | None = None,
        filename: str | None = None,
    ) -> None:
        super().__init__(message)
        self.message = message
        self.line = line
        self.filename = filename

    def format(self) -> str:
        # 💡 場所が分かる場合はファイル名と行番号を先頭へ付ける
        if self.filename and self.line is not None:
            return f"{self.filename}:{self.line}: {self.message}"
        if self.line is not None:
            return f"{self.line}行目: {self.message}"
        if self.filename:
            return f"{self.filename}: {self.message}"
        return self.message

    def __str__(self) -> str:
        return self.format()
