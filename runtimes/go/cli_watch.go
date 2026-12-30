// 📌 ホットリロード（--watch、loader.py ProgramReloader の移植）
// 💡 実接続中に .saba（import先含む）の変更を1秒ごとに確かめ、
// 💡 検査を通った版だけを採用する。壊れた版では前の版で動き続ける
// 🔐 intents・sharding・voice_recording・guild_leave の変更は
// 🔐 接続の前提が変わるため採用せず、再起動を案内する
package main

import (
	"os"
	"path/filepath"
	"strings"
	"time"
)

// 💡 ファイルの変更判定用（更新時刻と大きさ）
type fileStamp struct {
	mtimeNano int64
	size      int64
}

// 📌 ソースの変更を見張り、検査を通った版だけを渡す
type programReloader struct {
	entry   string
	program *pyNode
	stamps  map[string]fileStamp
}

// 💡 入口ファイルと現在のプログラムから見張りを作る
func newProgramReloader(entry string,
	program *pyNode) *programReloader {
	reloader := &programReloader{entry: entry, program: program}
	reloader.stamps = programStamps(program)
	return reloader
}

// 💡 プログラムが読んだ全ファイルの現在状態
func programStamps(program *pyNode) map[string]fileStamp {
	stamps := map[string]fileStamp{}
	names := pyStringList(program.fields["source_files"])
	if len(names) == 0 {
		if entry := nodeStr(program, "entry_file"); entry != "" {
			names = []string{entry}
		} else if filename := nodeStr(program, "filename"); filename != "" {
			names = []string{filename}
		}
	}
	for _, name := range names {
		if info, err := os.Stat(name); err == nil {
			stamps[name] = fileStamp{
				mtimeNano: info.ModTime().UnixNano(),
				size:      info.Size()}
		} else {
			stamps[name] = fileStamp{}
		}
	}
	return stamps
}

// 💡 変更判定が同じかどうか
func sameStamps(left, right map[string]fileStamp) bool {
	if len(left) != len(right) {
		return false
	}
	for name, stamp := range left {
		if right[name] != stamp {
			return false
		}
	}
	return true
}

// 💡 bot宣言の値が同じかどうか（リスト・数値・真偽値）
func sameBotField(left, right *pyNode, field string) bool {
	return pyRepr(left.fields[field]) == pyRepr(right.fields[field])
}

// 💡 変わっていて検査を通れば新プログラム、変わりなければ nil
// 💡 検査に落ちた場合はエラーを返し、前の版を保持する
func (reloader *programReloader) checkChanged() (*pyNode, error) {
	if sameStamps(programStamps(reloader.program), reloader.stamps) {
		return nil, nil
	}
	candidate, err := loadProgram(reloader.entry)
	if err != nil {
		return nil, err
	}
	if _, err := checkProgramSilent(candidate); err != nil {
		return nil, err
	}
	oldBot, _ := reloader.program.fields["bot"].(*pyNode)
	newBot, _ := candidate.fields["bot"].(*pyNode)
	if oldBot != nil && newBot != nil {
		for _, field := range []string{
			"intents", "shard_mode", "shard_count", "shard_ids",
			"voice_recording", "guild_leave"} {
			if !sameBotField(oldBot, newBot, field) {
				return nil, &pySabaError{message: "intents・" +
					"sharding・voice_recording・guild_leave の" +
					"変更はホットリロードできません。" +
					"Botを再起動してください。" +
					"前の版で動き続けます。"}
			}
		}
	}
	reloader.program = candidate
	reloader.stamps = programStamps(candidate)
	return candidate, nil
}

// 💡 現在のファイル状態を既読にする（失敗時の再試行抑制用）
func (reloader *programReloader) markSeen() {
	reloader.stamps = programStamps(reloader.program)
}

// 📌 watch の設定（入口ファイルと現在のプログラム）
type watchConfig struct {
	entry            string
	program          *pyNode
	defaultStorePath string
}

// 💡 watch の監視を始める（READY後に1回だけ呼ぶ）
func (c *discordClient) startWatch() {
	if c.watch == nil || c.watchStarted {
		return
	}
	c.watchStarted = true
	reloader := newProgramReloader(c.watch.entry, c.watch.program)
	c.logf("ホットリロードの監視を始めました。")
	go func() {
		ticker := time.NewTicker(time.Second)
		defer ticker.Stop()
		for {
			select {
			case <-c.done:
				return
			case <-ticker.C:
				c.watchOnce(reloader)
			}
		}
	}()
}

// 💡 変更を1回確かめ、通れば採用する（壊れた版は採用しない）
func (c *discordClient) watchOnce(reloader *programReloader) {
	candidate, err := reloader.checkChanged()
	if err != nil {
		c.logf("ホットリロードできませんでした"+
			"（前の版で動き続けます）: %v", err)
		reloader.markSeen()
		return
	}
	if candidate == nil {
		return
	}
	if err := c.adoptReloaded(candidate); err != nil {
		c.logf("ホットリロードできませんでした"+
			"（前の版で動き続けます）: %v", err)
	}
}

// 💡 検査を通った新版へ切り替える（失敗したら旧版のまま）
func (c *discordClient) adoptReloaded(candidate *pyNode) error {
	text, err := compileToIR(candidate)
	if err != nil {
		return err
	}
	ir, err := parseIR([]byte(text))
	if err != nil {
		return err
	}
	// 💡 保存先の用意が通るまでは旧版で動き続ける
	if hasSharedStore(candidate) &&
		os.Getenv("SABA_SHARED_STORE_PATH") == "" {
		return &pySabaError{message: "共有store（shared の項目・" +
			"共有履歴・env override）の保存先が指定されて" +
			"いません。--shared-store か環境変数 " +
			"SABA_SHARED_STORE_PATH で指定してください。"}
	}
	if needsPrivateStore(candidate) &&
		os.Getenv("SABA_IR_STORE_PATH") == "" &&
		c.watch != nil && c.watch.defaultStorePath != "" {
		_ = os.Setenv("SABA_IR_STORE_PATH",
			c.watch.defaultStorePath)
	}
	vm, err := newVM(ir)
	if err != nil {
		return err
	}
	c.mu.Lock()
	defer c.mu.Unlock()
	// 💡 store・履歴・reminder・音声状態は旧VMから引き継ぐ
	vm.storeData = c.vm.storeData
	vm.sharedData = c.vm.sharedData
	vm.storeOrder = c.vm.storeOrder
	vm.sharedOrder = c.vm.sharedOrder
	vm.voiceStatuses = c.vm.voiceStatuses
	vm.voiceQueues = c.vm.voiceQueues
	vm.host = c
	c.ir = ir
	c.vm = vm
	c.voiceUsed = nil
	c.cooldowns = cooldownTracker{}
	if c.watch != nil {
		c.watch.program = candidate
	}
	// 💡 コマンドを登録し直し、scheduleとreminderを張り直す
	c.registerCommands()
	c.restartSchedules()
	c.armReminders(nil)
	c.startVoiceEventPolling()
	c.applyDeclaredPresence()
	c.logf("ソースの変更を読み直しました（%d ファイル）。",
		len(pyIter(candidate.fields["source_files"])))
	return nil
}

// 💡 bot宣言のプレゼンスをGatewayへ送る（宣言がある場合だけ）
func (c *discordClient) applyDeclaredPresence() {
	status := str(c.ir.Bot, "presence_status")
	if status == "" || c.presenceSender == nil {
		return
	}
	activity := str(c.ir.Bot, "presence_activity")
	text := str(c.ir.Bot, "presence_text")
	activities := []interface{}{}
	if text != "" && activity != "none" {
		types := map[string]int{
			"playing": 0, "streaming": 1, "listening": 2,
			"watching": 3, "competing": 5, "custom": 4}
		item := map[string]interface{}{
			"name": text, "type": types[activity]}
		if activity == "custom" {
			item["name"] = "Custom Status"
			item["state"] = text
		}
		if url := str(c.ir.Bot, "presence_url"); url != "" {
			item["url"] = url
		}
		activities = append(activities, item)
	}
	if err := c.presenceSender(map[string]interface{}{
		"op": 3,
		"d": map[string]interface{}{
			"since": nil, "status": status,
			"activities": activities, "afk": false}}); err != nil {
		c.logf("presenceの更新に失敗しました: %v", err)
	}
}

// 💡 watch用の既定store保存先（.saba の隣）
func watchDefaultStorePath(file string) string {
	return strings.TrimSuffix(file,
		filepath.Ext(file)) + ".store.db"
}
