# 📌 SabaLang単体バイナリのビルド（SQLite対応の2形態）
# 💡 既定はcgo無効の静的バイナリ。SQLite storeは純Go
# 💡 読み取り専用パーサ＋migrate-storeでJSONへ移行する。
# 💡 build-sqliteはLinux・gcc・実行時のlibsqlite3.so.0が
# 💡 必要（dlopenで読むため開発パッケージは不要）で、
# 💡 SQLite storeへの書き込みまで使える。

GO ?= go

.PHONY: build build-sqlite vet test test-sqlite

build:
	CGO_ENABLED=0 $(GO) build -trimpath -ldflags='-s -w' -o saba .

build-sqlite:
	CGO_ENABLED=1 $(GO) build -trimpath -ldflags='-s -w' -o saba-sqlite .

vet:
	CGO_ENABLED=0 $(GO) vet ./...
	CGO_ENABLED=1 $(GO) vet ./...

test:
	CGO_ENABLED=0 $(GO) test ./...

# 🧪 cgo有効時はlibsqlite3経由の読み書きも含めて確認する
test-sqlite:
	CGO_ENABLED=1 $(GO) test ./...
