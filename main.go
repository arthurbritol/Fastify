package main

import (
	_ "embed"
	"fmt"
	"net"
	"net/http"
	"os"
	"os/exec"
	"runtime"
	"time"
)

//go:embed index.html
var page []byte

func main() {
	const host = "127.0.0.1:43821"
	l, e := net.Listen("tcp", host)
	if e != nil {
		fmt.Println("Porta ocupada. Feche outra instancia do Fastify e tente novamente.")
		time.Sleep(6 * time.Second)
		return
	}
	fmt.Println("Fastify em http://" + host + "\nFeche esta janela para encerrar o servidor local.")
	if runtime.GOOS == "windows" {
		for _, p := range []string{"ProgramFiles(x86)", "ProgramFiles", "LOCALAPPDATA"} {
			path := os.Getenv(p) + "\\Microsoft\\Edge\\Application\\msedge.exe"
			if os.Getenv(p) != "" && exec.Command(path, "--new-window", "http://"+host).Start() == nil {
				break
			}
		}
	}
	s := http.Server{ReadHeaderTimeout: 5 * time.Second, IdleTimeout: 30 * time.Second, Handler: http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Host != host || r.Method != "GET" || (r.URL.Path != "/" && r.URL.Path != "/callback") {
			http.NotFound(w, r)
			return
		}
		w.Header().Set("Content-Type", "text/html; charset=utf-8")
		w.Header().Set("Cache-Control", "no-store")
		w.Header().Set("Referrer-Policy", "no-referrer")
		w.Header().Set("X-Frame-Options", "DENY")
		w.Write(page)
	})}
	s.Serve(l)
}
