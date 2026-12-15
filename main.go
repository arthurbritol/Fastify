package main

import (
	_ "embed"
	"net"
	"net/http"
	"net/url"
	"os"
	"path/filepath"
	"runtime"
	"sync"
	"syscall"
	"time"
	"unsafe"

	webview "github.com/jchv/go-webview2"
)

//go:embed index.html
var page []byte

const host = "127.0.0.1:43821"
const origin = "http://" + host

func wide(s string) *uint16 { return syscall.StringToUTF16Ptr(s) }
func warn(msg string) {
	syscall.NewLazyDLL("user32.dll").NewProc("MessageBoxW").Call(0, uintptr(unsafe.Pointer(wide(msg))), uintptr(unsafe.Pointer(wide("Fastify"))), 0x10)
}

func main() {
	runtime.LockOSThread()
	if len(os.Args) >= 2 && (os.Args[1] != "--library" && os.Args[1] != "--smoke") {
		desktop()
		return
	}
	l, e := net.Listen("tcp", host)
	if e != nil {
		warn("A porta 43821 está ocupada. Verifique se o Fastify já está aberto.")
		return
	}
	defer l.Close()
	w := webview.NewWithOptions(webview.WebViewOptions{DataPath: filepath.Join(os.Getenv("LOCALAPPDATA"), "Fastify", "WebView2"), AutoFocus: true, WindowOptions: webview.WindowOptions{Title: "Fastify", Width: 1120, Height: 820, Center: true}})
	if w == nil {
		warn("Instale ou atualize o Microsoft Edge WebView2 Runtime.")
		return
	}
	defer w.Destroy()
	smoke := len(os.Args) == 2 && os.Args[1] == "--smoke"
	var mu sync.Mutex
	var nonce string
	// Only launch approved HTTPS destinations. No command shell.
	launch := syscall.NewLazyDLL("shell32.dll").NewProc("ShellExecuteW")
	s := http.Server{ReadHeaderTimeout: 5 * time.Second, IdleTimeout: 30 * time.Second, Handler: http.HandlerFunc(func(out http.ResponseWriter, r *http.Request) {
		if r.Host != host {
			http.NotFound(out, r)
			return
		}
		out.Header().Set("Content-Type", "text/html; charset=utf-8")
		out.Header().Set("Cache-Control", "no-store")
		out.Header().Set("Referrer-Policy", "no-referrer")
		out.Header().Set("X-Frame-Options", "DENY")
		switch {
		case smoke && r.Method == "POST" && r.URL.Path == "/ready" && r.Header.Get("Origin") == origin && r.Header.Get("X-Fastify") == "1":
			out.WriteHeader(204)
			w.Dispatch(func() { w.SetTitle("Fastify - OK") })
		case r.Method == "POST" && r.URL.Path == "/open" && r.Header.Get("Origin") == origin && r.Header.Get("X-Fastify") == "1":
			r.Body = http.MaxBytesReader(out, r.Body, 16384)
			u, err := url.Parse(r.PostFormValue("url"))
			if err != nil || u.Scheme != "https" || u.User != nil {
				http.Error(out, "URL inválida", 400)
				return
			}
			switch u.Host {
			case "accounts.spotify.com":
				if u.Path != "/authorize" || u.Query().Get("redirect_uri") != origin+"/callback" || u.Query().Get("state") == "" {
					http.Error(out, "OAuth inválido", 400)
					return
				}
				mu.Lock()
				nonce = u.Query().Get("state")
				mu.Unlock()
			case "developer.spotify.com", "open.spotify.com", "www.youtube.com", "youtube.com", "m.youtube.com", "music.youtube.com", "youtu.be", "soundcloud.com", "www.soundcloud.com", "m.soundcloud.com", "on.soundcloud.com":
			default:
				http.Error(out, "Destino inválido", 400)
				return
			}
			result, _, _ := launch.Call(0, uintptr(unsafe.Pointer(wide("open"))), uintptr(unsafe.Pointer(wide(u.String()))), 0, 0, 1)
			if result <= 32 {
				http.Error(out, "Falha ao abrir", 500)
				return
			}
			out.WriteHeader(204)
		case r.Method == "GET" && r.URL.Path == "/callback":
			q := r.URL.Query()
			mu.Lock()
			if nonce == "" || q.Get("state") != nonce {
				mu.Unlock()
				http.Error(out, "Sessão expirada", 400)
				return
			}
			nonce = ""
			mu.Unlock()
			w.Dispatch(func() { w.Navigate(origin + "/?" + q.Encode()) })
			out.Write([]byte("Volte ao Fastify. Você pode fechar esta aba."))
		case r.Method == "GET" && r.URL.Path == "/":
			out.Write(page)
		default:
			http.NotFound(out, r)
		}
	})}
	go s.Serve(l)
	defer s.Close()
	if smoke {
		w.Navigate(origin + "/#smoke")
	} else {
		w.Navigate(origin)
	}
	w.Run()
}
