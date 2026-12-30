# 📌 sqlite_store_fixture.dbの生成（Python sqlite3、実DBは使わない）
import json, sqlite3, os
path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "sqlite_store_fixture.db")
if os.path.exists(path): os.remove(path)
c = sqlite3.connect(path)
c.execute("PRAGMA page_size=512")
c.execute("PRAGMA journal_mode=DELETE")
c.executescript("""
CREATE TABLE sabalang_store (scope TEXT NOT NULL, scope_id TEXT NOT NULL,
 field TEXT NOT NULL, value TEXT NOT NULL,
 updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
 PRIMARY KEY (scope, scope_id, field));
CREATE TABLE sabalang_history (id INTEGER PRIMARY KEY AUTOINCREMENT,
 name TEXT NOT NULL, guild_id TEXT NOT NULL, member_id TEXT NOT NULL,
 data TEXT NOT NULL, created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE sabalang_reminders (id INTEGER PRIMARY KEY AUTOINCREMENT,
 name TEXT NOT NULL, due_at REAL NOT NULL, guild_id TEXT NOT NULL DEFAULT '',
 channel_id TEXT NOT NULL DEFAULT '', member_id TEXT NOT NULL DEFAULT '',
 guild_name TEXT NOT NULL DEFAULT '', channel_name TEXT NOT NULL DEFAULT '',
 member_name TEXT NOT NULL DEFAULT '', payload TEXT NOT NULL DEFAULT '{}',
 status TEXT NOT NULL DEFAULT 'pending',
 created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE sabalang_shared_schema (scope TEXT NOT NULL, field TEXT NOT NULL,
 type_name TEXT NOT NULL, default_value TEXT NOT NULL,
 PRIMARY KEY (scope, field));
CREATE INDEX sabalang_history_lookup ON sabalang_history (name, guild_id, member_id, id);
CREATE INDEX sabalang_reminders_due ON sabalang_reminders (status, due_at, id);
""")
rows = [
 ("global","global","announcement", json.dumps("月夜のお知らせ🌙", ensure_ascii=False)),
 ("global","global","counter", "42"),
 ("global","global","ratio", "3.5"),
 ("global","global","enabled", "true"),
 ("global","global","nothing", "null"),
 ("global","global","tags", json.dumps(["夜桜","月","凪"], ensure_ascii=False)),
 ("global","global","config", json.dumps({"nested":{"a":1},"list":[1,2,3]}, ensure_ascii=False)),
 ("global","global","big_text", json.dumps("あ"*3000, ensure_ascii=False)),
 ("guild","111111111111111111","welcome", json.dumps("ようこそ", ensure_ascii=False)),
 ("guild","222222222222222222","welcome", json.dumps("いらっしゃい", ensure_ascii=False)),
 ("member","333333333333333333","points", "128"),
 ("env_override","GREETING","state", json.dumps({"value":"やあ","enabled":True}, ensure_ascii=False)),
]
for i in range(200):
    rows.append(("member", str(100000000000000000+i), "points", str(i)))
c.executemany("INSERT INTO sabalang_store (scope,scope_id,field,value) VALUES (?,?,?,?)", rows)
c.execute("INSERT INTO sabalang_history (name,guild_id,member_id,data) VALUES ('greet','1','2','{}')")
c.execute("INSERT INTO sabalang_history (name,guild_id,member_id,data) VALUES ('greet','1','3','{}')")
c.execute("INSERT INTO sabalang_reminders (name,due_at) VALUES ('later', 1893456000.0)")
c.execute("INSERT INTO sabalang_shared_schema VALUES ('member','points','number','0')")
c.commit(); c.execute("VACUUM"); c.commit(); c.close()
print(path, os.path.getsize(path), "rows", len(rows))
