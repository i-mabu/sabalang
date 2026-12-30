//go:build !windows

// 📌 モックUDPの接続済み化（Unix系テスト用）
package main

import (
	"net"
	"syscall"
)

// 💡 受信ソケットを相手へ接続する
// 💡 未接続UDP送信（sendto）が環境で塞がれる場合でも、
// 💡 接続済み送信なら通ることがあるため
func connectMockUDP(conn *net.UDPConn,
	remote *net.UDPAddr) error {
	raw, err := conn.SyscallConn()
	if err != nil {
		return err
	}
	var connectErr error
	err = raw.Control(func(fd uintptr) {
		address := &syscall.SockaddrInet4{Port: remote.Port}
		copy(address.Addr[:], remote.IP.To4())
		connectErr = syscall.Connect(int(fd), address)
	})
	if err != nil {
		return err
	}
	return connectErr
}
