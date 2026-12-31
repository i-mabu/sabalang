# 📌 外部HTTP通信
"""許可先を絞った安全なHTTPクライアント。

安全側の既定値:
- bot 宣言の http { allow "ホスト" } に書いたホストだけへ送る
- https だけ（http は allow_http の明示opt-inが必要）
- 接続先IPがプライベート・ループバック等なら送らない（SSRF対策）。
  名前解決したIPへ直接つなぎ、TLSのホスト名検証は元の名前で行う
  ため、解決後の差し替え（DNSリバインディング）も防ぐ
- 例外は http { allow_local "127.0.0.1:11434" } の明示opt-inだけ。
  ループバックのホスト:ポート完全一致（ワイルドカード不可）で、
  その宛先に限って平文httpも使える。プライベートLANやクラウド
  メタデータ等の危険先は opt-in しても送らない
- タイムアウト・応答サイズ・リダイレクト回数に上限がある
- URLへの認証情報埋め込みと、危険なヘッダーは受け付けない
"""

import ipaddress
import os
import re
import socket
import time
from typing import Any, Callable
from urllib.parse import urlsplit

from . import __version__
from .errors import SabaError
from .numfmt import (
    canonical_json_dumps, canonical_json_loads,
    canonical_number_text, normalize_number)

# 📌 上限
DEFAULT_TIMEOUT = 5.0
MAX_TIMEOUT = 30.0
DEFAULT_MAX_BYTES = 262144
MAX_MAX_BYTES = 1048576
MAX_REQUEST_BYTES = 65536
MAX_REDIRECTS = 3
METHODS = {"GET", "POST", "PUT", "PATCH", "DELETE", "HEAD"}
_FORBIDDEN_HEADERS = {
    "host", "content-length", "connection", "transfer-encoding",
    "proxy-authorization", "proxy-connection", "te", "trailer",
    "upgrade", "expect",
}
_ENV_NAME = re.compile(r"^[A-Z][A-Z0-9_]{0,63}$")
_HOST_NAME = re.compile(
    r"^(?=.{1,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)"
    r"(\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)+$")


def valid_allow_host(pattern: str) -> bool:
    """allow に書けるホスト指定かどうか（*.example.com も可）。"""
    text = pattern.strip().lower()
    if text.startswith("*."):
        text = text[2:]
    return bool(_HOST_NAME.match(text))


def host_allowed(host: str, patterns: list[str]) -> bool:
    """ホストが許可一覧に合うかどうか。"""
    lowered = host.strip().lower().rstrip(".")
    for pattern in patterns:
        entry = pattern.strip().lower()
        if entry.startswith("*."):
            suffix = entry[1:]
            if lowered.endswith(suffix) and lowered != entry[2:]:
                return True
        elif lowered == entry:
            return True
    return False


def _is_public_ip(text: str) -> bool:
    try:
        address = ipaddress.ip_address(text)
    except ValueError:
        return False
    return bool(address.is_global)


# 📌 ローカル許可（allow_local）
def parse_allow_local(entry: str) -> tuple[str, int] | None:
    """allow_local の1件を (ホスト, ポート) にする。不正なら None。

    書けるのはループバックだけ: "127.0.0.1:11434"、
    "localhost:8080"、"[::1]:9000"。ポート必須、ワイルドカードや
    プライベートLAN・メタデータ宛先は書けない。
    """
    text = str(entry).strip().lower()
    if not text or "*" in text or "/" in text or "@" in text:
        return None
    if text.startswith("["):
        closing = text.find("]")
        if closing < 0 or text[closing + 1:closing + 2] != ":":
            return None
        host = text[1:closing]
        port_text = text[closing + 2:]
    else:
        host, separator, port_text = text.rpartition(":")
        if not separator:
            return None
    if not port_text.isdigit():
        return None
    port = int(port_text)
    if not 1 <= port <= 65535:
        return None
    host = host.rstrip(".")
    if host == "localhost":
        return (host, port)
    try:
        address = ipaddress.ip_address(host)
    except ValueError:
        return None
    if not address.is_loopback:
        return None
    return (address.compressed, port)


def valid_allow_local(entry: str) -> bool:
    """allow_local に書ける指定かどうか。"""
    return parse_allow_local(entry) is not None


def local_allowed(host: str, port: int,
                  entries: list[str]) -> bool:
    """ホスト:ポートが allow_local に完全一致するかどうか。"""
    lowered = host.strip().lower().rstrip(".")
    try:
        lowered = ipaddress.ip_address(lowered).compressed
    except ValueError:
        pass
    for entry in entries or []:
        parsed = parse_allow_local(entry)
        if parsed is not None and parsed == (lowered, port):
            return True
    return False


def _is_local_host(host: str) -> bool:
    """localhost かループバックIPかどうか。"""
    if host == "localhost" or host.endswith(".localhost"):
        return True
    try:
        return bool(ipaddress.ip_address(host).is_loopback)
    except ValueError:
        return False


def validate_url(url: str, allow_hosts: list[str],
                 allow_http: bool = False,
                 line: int | None = None,
                 filename: str | None = None,
                 allow_local: list[str] | None = None) -> Any:
    """URLの形と送信先を検査し、分解結果を返す。"""
    def fail(message: str) -> SabaError:
        return SabaError(message, line, filename)

    if not isinstance(url, str) or not url.strip() or len(url) > 2048:
        raise fail("http のURLは2048文字以内の文字列にしてください。")
    if any(ord(ch) < 0x20 for ch in url):
        raise fail("http のURLに制御文字は使えません。")
    parts = urlsplit(url.strip())
    scheme = parts.scheme.lower()
    if scheme not in {"https", "http"}:
        raise fail("http のURLは https:// で始めてください。")
    if parts.username or parts.password:
        raise fail("http のURLに認証情報を埋め込めません。")
    host = (parts.hostname or "").lower().rstrip(".")
    if not host:
        raise fail("http のURLにホストがありません。")
    try:
        port = parts.port
    except ValueError:
        raise fail("http のURLのポートが正しくありません。") from None
    expected_port = 443 if scheme == "https" else 80
    effective_port = port if port is not None else expected_port
    # 💡 ローカル宛先は allow_local の完全一致だけが例外。
    # 💡 その宛先に限って平文httpも使える（allow_http 不要）
    if _is_local_host(host):
        if local_allowed(host, effective_port, allow_local or []):
            return parts
        raise fail(
            "http の送信先にローカルなホストは使えません。"
            "同一マシンのサービスへつなぐ場合は、bot 宣言の "
            "http に allow_local \"127.0.0.1:11434\" のように"
            "ホスト:ポートを明示してください"
            "（許可したポート以外へは送れません）。")
    if scheme == "http" and not allow_http:
        raise fail(
            "http:// は既定で使えません。bot 宣言の http に "
            "allow_http を書いた場合だけ使えます。")
    if host.endswith((".local", ".internal", ".home", ".lan")):
        raise fail("http の送信先にローカルなホストは使えません。")
    # 💡 IP直接指定は公開アドレスでも許可一覧の対象にしない。
    # 💡 プライベート・メタデータ宛先は allow_local でも開かない
    try:
        ipaddress.ip_address(host)
        raise fail(
            "http の送信先はIPアドレスではなく、許可した"
            "ホスト名で書いてください。同一マシンへは "
            "allow_local でループバックを指定してください。")
    except ValueError:
        pass
    if not _HOST_NAME.match(host):
        raise fail("http のホスト名が正しくありません。")
    if not allow_hosts:
        raise fail(
            "外部HTTPを使うには、bot 宣言に http { allow "
            "\"api.example.com\" } のように許可先が必要です。")
    if not host_allowed(host, allow_hosts):
        raise fail(
            f"http の送信先 {host} は許可されていません。"
            "bot 宣言の http allow へ追加してください。")
    if port is not None and port != expected_port:
        raise fail(
            f"http のポートは {expected_port} だけ使えます。")
    return parts


def _resolve_public(host: str, port: int,
                    resolver: Callable[..., Any] | None,
                    line: int | None,
                    filename: str | None) -> list[tuple[int, str]]:
    """ホストを解決し、公開IPだけを返す。1つでも私的IPなら止める。"""
    lookup = resolver or socket.getaddrinfo
    try:
        infos = lookup(host, port, type=socket.SOCK_STREAM)
    except (OSError, UnicodeError) as exc:
        raise SabaError(
            f"http の送信先 {host} を解決できませんでした。",
            line, filename) from exc
    found: list[tuple[int, str]] = []
    for info in infos or []:
        family = info[0]
        address = str(info[4][0])
        if not _is_public_ip(address):
            raise SabaError(
                "http の送信先がプライベート・ループバック等の"
                "アドレスのため送りませんでした（SSRF対策）。",
                line, filename)
        entry = (family, address)
        if entry not in found:
            found.append(entry)
    if not found:
        raise SabaError(
            f"http の送信先 {host} を解決できませんでした。",
            line, filename)
    return found


def _resolve_local(host: str, port: int,
                   resolver: Callable[..., Any] | None,
                   line: int | None,
                   filename: str | None) -> list[tuple[int, str]]:
    """ローカル宛先を解決し、ループバックIPだけを返す。

    localhost が外部アドレスへ解決されるような差し替えが
    あっても、ループバック以外へはつながない。
    """
    try:
        address = ipaddress.ip_address(host)
    except ValueError:
        address = None
    if address is not None:
        family = (socket.AF_INET6 if address.version == 6
                  else socket.AF_INET)
        return [(family, address.compressed)]
    lookup = resolver or socket.getaddrinfo
    try:
        infos = lookup(host, port, type=socket.SOCK_STREAM)
    except (OSError, UnicodeError) as exc:
        raise SabaError(
            f"http の送信先 {host} を解決できませんでした。",
            line, filename) from exc
    found: list[tuple[int, str]] = []
    for info in infos or []:
        family = info[0]
        text = str(info[4][0])
        try:
            resolved = ipaddress.ip_address(text)
        except ValueError:
            resolved = None
        if resolved is None or not resolved.is_loopback:
            raise SabaError(
                "http の送信先がループバック以外へ解決された"
                "ため送りませんでした（SSRF対策）。",
                line, filename)
        entry = (family, text)
        if entry not in found:
            found.append(entry)
    if not found:
        raise SabaError(
            f"http の送信先 {host} を解決できませんでした。",
            line, filename)
    return found


# 💡 ヘッダー・クエリの数値は正準表記にする（1.0は1）
def _value_text(value: Any) -> str:
    if isinstance(value, (int, float)) and not isinstance(
            value, bool):
        return canonical_number_text(normalize_number(value))
    return str(value)


def _clean_headers(raw: Any, line: int | None,
                   filename: str | None) -> dict[str, str]:
    headers: dict[str, str] = {}
    if raw is None:
        return headers
    if not isinstance(raw, dict):
        raise SabaError(
            "http の headers はレコードにしてください。",
            line, filename)
    if len(raw) > 20:
        raise SabaError(
            "http の headers は20件までです。", line, filename)
    for key, value in raw.items():
        name = str(key).strip()
        text = _value_text(value)
        if not re.fullmatch(r"[!#$%&'*+\-.^_`|~0-9A-Za-z]+", name):
            raise SabaError(
                f"http のヘッダー名 {name} が正しくありません。",
                line, filename)
        if name.lower() in _FORBIDDEN_HEADERS:
            raise SabaError(
                f"http のヘッダー {name} は指定できません。",
                line, filename)
        if len(text) > 4096 or any(ord(ch) < 0x20 for ch in text):
            raise SabaError(
                "http のヘッダー値が長すぎるか、制御文字を"
                "含んでいます。", line, filename)
        headers[name] = text
    return headers


def _env_headers(options: dict[str, Any], line: int | None,
                 filename: str | None) -> dict[str, str]:
    """環境変数から認証ヘッダーを作る。値は返り値へ出さない。"""
    headers: dict[str, str] = {}
    bearer_env = options.get("bearer_env")
    if bearer_env is not None:
        name = str(bearer_env)
        if not _ENV_NAME.match(name):
            raise SabaError(
                "bearer_env には環境変数名（大文字・数字・_）を"
                "書いてください。", line, filename)
        value = os.environ.get(name, "")
        if not value:
            raise SabaError(
                f"環境変数 {name} が設定されていません。",
                line, filename)
        headers["Authorization"] = f"Bearer {value}"
    header_env = options.get("header_env")
    if header_env is not None:
        if not isinstance(header_env, dict) or len(header_env) > 5:
            raise SabaError(
                "header_env は {\"X-Api-Key\": \"ENV_NAME\"} の"
                "レコードにしてください。", line, filename)
        for header_name, env_name in header_env.items():
            env_text = str(env_name)
            if not _ENV_NAME.match(env_text):
                raise SabaError(
                    "header_env の値には環境変数名を書いてください。",
                    line, filename)
            value = os.environ.get(env_text, "")
            if not value:
                raise SabaError(
                    f"環境変数 {env_text} が設定されていません。",
                    line, filename)
            headers.update(_clean_headers(
                {str(header_name): value}, line, filename))
    return headers


def prepare_request(method: str, url: str,
                    options: dict[str, Any] | None,
                    allow_hosts: list[str], allow_http: bool,
                    default_timeout: float = DEFAULT_TIMEOUT,
                    default_max_bytes: int = DEFAULT_MAX_BYTES,
                    line: int | None = None,
                    filename: str | None = None,
                    allow_local: list[str] | None = None,
                    ) -> dict[str, Any]:
    """送信前の検査を済ませたリクエスト記述を返す。"""
    opts = dict(options or {})
    allowed_keys = {
        "headers", "body", "json", "timeout", "max_bytes",
        "follow_redirects", "bearer_env", "header_env", "query",
    }
    for key in opts:
        if key not in allowed_keys:
            raise SabaError(
                f"http のオプションに {key} は書けません。使えるのは "
                + "、".join(sorted(allowed_keys)) + " です。",
                line, filename)
    verb = str(method).upper()
    if verb not in METHODS:
        raise SabaError(
            "http のメソッドは GET、POST、PUT、PATCH、DELETE、"
            "HEAD のどれかです。", line, filename)
    parts = validate_url(url, allow_hosts, allow_http, line, filename,
                         allow_local=allow_local)
    timeout = opts.get("timeout", default_timeout)
    if (not isinstance(timeout, (int, float))
            or isinstance(timeout, bool)
            or not 0.1 <= float(timeout) <= MAX_TIMEOUT):
        raise SabaError(
            f"http の timeout は0.1〜{int(MAX_TIMEOUT)}秒に"
            "してください。", line, filename)
    max_bytes = opts.get("max_bytes", default_max_bytes)
    if (not isinstance(max_bytes, (int, float))
            or isinstance(max_bytes, bool)
            or not float(max_bytes).is_integer()
            or not 1024 <= int(max_bytes) <= MAX_MAX_BYTES):
        raise SabaError(
            f"http の max_bytes は1024〜{MAX_MAX_BYTES}に"
            "してください。", line, filename)
    headers = _clean_headers(opts.get("headers"), line, filename)
    headers.update(_env_headers(opts, line, filename))
    headers.setdefault("User-Agent", f"SabaLang/{__version__}")
    headers.setdefault("Accept", "application/json, text/plain, */*")
    body: bytes | None = None
    if "json" in opts and "body" in opts:
        raise SabaError(
            "http の body と json はどちらか1つだけ書けます。",
            line, filename)
    if "json" in opts:
        try:
            body = canonical_json_dumps(
                opts["json"]).encode("utf-8")
        except (TypeError, ValueError):
            raise SabaError(
                "http の json には文字列・数値・真偽値・リスト・"
                "レコードだけ入れられます。", line, filename) from None
        headers.setdefault("Content-Type", "application/json")
    elif "body" in opts and opts["body"] is not None:
        if not isinstance(opts["body"], str):
            raise SabaError(
                "http の body は文字列にしてください。レコードは "
                "json に書いてください。", line, filename)
        body = opts["body"].encode("utf-8")
    if body is not None and len(body) > MAX_REQUEST_BYTES:
        raise SabaError(
            f"http の送信内容は{MAX_REQUEST_BYTES}バイトまでに"
            "してください。", line, filename)
    if verb in {"GET", "HEAD"} and body is not None:
        raise SabaError(
            f"http の {verb} には body / json を書けません。",
            line, filename)
    query = opts.get("query")
    target = parts.path or "/"
    query_text = parts.query
    if query is not None:
        if not isinstance(query, dict) or len(query) > 20:
            raise SabaError(
                "http の query はレコードにしてください。",
                line, filename)
        from urllib.parse import urlencode
        extra = urlencode({
            str(k): _value_text(v) for k, v in query.items()
            if v is not None})
        query_text = "&".join(
            part for part in (query_text, extra) if part)
    if query_text:
        target = f"{target}?{query_text}"
    return {
        "method": verb,
        "url": url.strip(),
        "scheme": parts.scheme.lower(),
        "host": (parts.hostname or "").lower().rstrip("."),
        "port": parts.port or (443 if parts.scheme == "https" else 80),
        "target": target,
        "headers": headers,
        "body": body,
        "timeout": float(timeout),
        "max_bytes": int(max_bytes),
        "follow_redirects": bool(opts.get("follow_redirects", False)),
        "local": _is_local_host(
            (parts.hostname or "").lower().rstrip(".")),
    }


def _response_record(status: int, headers: dict[str, str],
                     body: bytes, url: str) -> dict[str, Any]:
    text = body.decode("utf-8", errors="replace")
    parsed: Any = None
    content_type = headers.get("content-type", "")
    if "json" in content_type or text.lstrip()[:1] in {"{", "["}:
        try:
            parsed = (canonical_json_loads(text)
                      if text.strip() else None)
        except ValueError:
            parsed = None
    return {
        "status": status,
        "ok": 200 <= status < 300,
        "headers": headers,
        "text": text,
        "json": parsed,
        "url": url,
        "bytes": len(body),
    }


def _send_once(request: dict[str, Any], deadline: float,
               resolver: Callable[..., Any] | None,
               connector: Callable[..., Any] | None,
               line: int | None,
               filename: str | None) -> tuple[int, dict[str, str], bytes]:
    """解決済みIPへ直接つないで1回送る（公開／許可済みローカル）。"""
    # 💡 重い標準部品は実通信のときだけ読み込む（起動を軽くする）
    import http.client
    import ssl

    remaining = deadline - time.monotonic()
    if remaining <= 0:
        raise SabaError(
            "http の通信がタイムアウトしました。", line, filename)
    resolve = _resolve_local if request.get("local") else _resolve_public
    addresses = resolve(
        request["host"], request["port"], resolver, line, filename)
    last_error: Exception | None = None
    for family, address in addresses:
        sock: Any = None
        try:
            if connector is not None:
                sock = connector(
                    family, address, request["port"], remaining,
                    request["scheme"], request["host"])
            else:
                raw = socket.socket(family, socket.SOCK_STREAM)
                sock = raw
                raw.settimeout(remaining)
                raw.connect((address, request["port"]))
                if request["scheme"] == "https":
                    context = ssl.create_default_context()
                    sock = context.wrap_socket(
                        raw, server_hostname=request["host"])
                else:
                    sock = raw
            sock.settimeout(max(deadline - time.monotonic(), 0.1))
            connection = http.client.HTTPConnection(
                request["host"], request["port"],
                timeout=max(deadline - time.monotonic(), 0.1))
            connection.sock = sock
            headers = dict(request["headers"])
            # 💡 非標準ポート（ローカル等）は Host へポートも付ける
            host_header = request["host"]
            if ":" in host_header and not host_header.startswith("["):
                host_header = f"[{host_header}]"
            default_port = 443 if request["scheme"] == "https" else 80
            if request["port"] != default_port:
                host_header = f"{host_header}:{request['port']}"
            headers["Host"] = host_header
            headers["Connection"] = "close"
            if request["body"] is not None:
                headers["Content-Length"] = str(len(request["body"]))
            connection.request(
                request["method"], request["target"],
                body=request["body"], headers=headers)
            response = connection.getresponse()
            status = int(response.status)
            response_headers = {
                str(k).lower(): str(v)
                for k, v in response.getheaders()}
            limit = int(request["max_bytes"])
            chunks: list[bytes] = []
            total = 0
            while True:
                chunk = response.read(min(65536, limit + 1 - total))
                if not chunk:
                    break
                chunks.append(chunk)
                total += len(chunk)
                if total > limit:
                    raise SabaError(
                        f"http の応答が上限（{limit}バイト）を"
                        "超えました。max_bytes を上げるか、"
                        "取得範囲を絞ってください。",
                        line, filename)
                if time.monotonic() > deadline:
                    raise SabaError(
                        "http の通信がタイムアウトしました。",
                        line, filename)
            connection.close()
            return status, response_headers, b"".join(chunks)
        except SabaError:
            raise
        except (OSError, ssl.SSLError,
                http.client.HTTPException) as exc:
            last_error = exc
            if sock is not None:
                try:
                    sock.close()
                except OSError:
                    pass
            continue
    raise SabaError(
        "http の通信に失敗しました（"
        f"{type(last_error).__name__ if last_error else '不明'}）。"
        "送信先とネットワークを確認してください。",
        line, filename) from last_error


def perform_request(method: str, url: str,
                    options: dict[str, Any] | None,
                    allow_hosts: list[str], allow_http: bool,
                    default_timeout: float = DEFAULT_TIMEOUT,
                    default_max_bytes: int = DEFAULT_MAX_BYTES,
                    line: int | None = None,
                    filename: str | None = None,
                    resolver: Callable[..., Any] | None = None,
                    connector: Callable[..., Any] | None = None,
                    allow_local: list[str] | None = None,
                    ) -> dict[str, Any]:
    """検査して送信し、応答レコードを返す（同期。呼び出し側で逃がす）。"""
    request = prepare_request(
        method, url, options, allow_hosts, allow_http,
        default_timeout, default_max_bytes, line, filename,
        allow_local=allow_local)
    deadline = time.monotonic() + request["timeout"]
    current = request
    for redirect_count in range(MAX_REDIRECTS + 1):
        status, headers, body = _send_once(
            current, deadline, resolver, connector, line, filename)
        location = headers.get("location", "")
        if status not in {301, 302, 303, 307, 308} or not location:
            return _response_record(status, headers, body, current["url"])
        if not current["follow_redirects"]:
            return _response_record(status, headers, body, current["url"])
        if redirect_count >= MAX_REDIRECTS:
            raise SabaError(
                f"http のリダイレクトが{MAX_REDIRECTS}回を超えました。",
                line, filename)
        from urllib.parse import urljoin
        next_url = urljoin(current["url"], location)
        next_method = current["method"]
        next_options: dict[str, Any] = {
            "headers": {
                k: v for k, v in current["headers"].items()
                if k.lower() not in {"authorization", "cookie"}
            },
            "timeout": max(deadline - time.monotonic(), 0.1),
            "max_bytes": current["max_bytes"],
            "follow_redirects": True,
        }
        if status == 303 or (
                status in {301, 302}
                and next_method not in {"GET", "HEAD"}):
            next_method = "GET"
        elif current["body"] is not None:
            next_options["body"] = current["body"].decode(
                "utf-8", errors="replace")
        # 💡 リダイレクト先も許可・SSRF検査をやり直す
        current = prepare_request(
            next_method, next_url, next_options, allow_hosts,
            allow_http, default_timeout, default_max_bytes,
            line, filename, allow_local=allow_local)
    raise SabaError(  # pragma: no cover - 上の上限で止まる
        "http のリダイレクトが多すぎます。", line, filename)
