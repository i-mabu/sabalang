//go:build windows

// 📌 モックUDPの接続済み化（Windowsテスト用）
package main

import "net"

// 💡 Windowsでは未接続送信のまま使う
func connectMockUDP(conn *net.UDPConn,
	remote *net.UDPAddr) error {
	return nil
}
