package main

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"syscall"
	"unsafe"
)

// All UI and audio state is owned by the Win32 message loop.
var user = syscall.NewLazyDLL("user32.dll")
var gdi = syscall.NewLazyDLL("gdi32.dll")
var shell = syscall.NewLazyDLL("shell32.dll")
var mciSend = syscall.NewLazyDLL("winmm.dll").NewProc("mciSendStringW")
var hwnd uintptr
var tracks []string
var current, theme int
var playing, paused bool
var info = "Abra ou arraste arquivos MP3 e WAV"
var length, pos int
var colors = [][4]uintptr{{0x171010, 0x2c201f, 0xffacc9, 0xfff8fa}, {0x1b1709, 0x2e2813, 0xcce772, 0xffffff}, {0xecf5fb, 0xd8e7f4, 0x204293, 0x181f30}}
var labels = []string{"Violeta", "Mar", "Sol"}

type rect struct{ L, T, R, B int32 }
type winClass struct {
	Style                              uint32
	Proc                               uintptr
	ClassExtra, WindowExtra            int32
	Instance, Icon, Cursor, Background uintptr
	Menu, Name                         *uint16
}
type openFile struct {
	Size                           uint32
	Owner, Instance                uintptr
	Filter, Custom                 *uint16
	CustomLen, Index               uint32
	File                           *uint16
	Max                            uint32
	TitleFile                      *uint16
	TitleMax                       uint32
	Dir, Title                     *uint16
	Flags                          uint32
	Offset, Ext                    uint16
	Default                        *uint16
	Data, Hook, Template, Reserved uintptr
	Reserved2, FlagsEx             uint32
}

//go:uintptrescapes
func call(d *syscall.LazyDLL, n string, a ...uintptr) uintptr {
	v, _, _ := d.NewProc(n).Call(a...)
	return v
}

//go:uintptrescapes
func u(n string, a ...uintptr) uintptr { return call(user, n, a...) }

//go:uintptrescapes
func g(n string, a ...uintptr) uintptr { return call(gdi, n, a...) }
func redraw()                          { u("InvalidateRect", hwnd, 0, 0) }
func command(s string) (string, bool) {
	var buf [256]uint16
	err, _, _ := mciSend.Call(uintptr(unsafe.Pointer(wide(s))), uintptr(unsafe.Pointer(&buf[0])), 256, 0)
	return syscall.UTF16ToString(buf[:]), err == 0
}
func number(s string) int {
	str, _ := command("status fast " + s)
	var v int
	fmt.Sscan(str, &v)
	return v
}
func stop() {
	u("KillTimer", hwnd, 1)
	command("close fast")
	playing = false
	paused = false
	length = 0
	pos = 0
}
func start(i int) {
	if len(tracks) == 0 {
		return
	}
	stop()
	current = (i + len(tracks)) % len(tracks)
	path := tracks[current]
	kind := "mpegvideo"
	if strings.EqualFold(filepath.Ext(path), ".wav") {
		kind = "waveaudio"
	}
	_, ok := command(`open "` + path + `" type ` + kind + " alias fast")
	if ok {
		command("set fast time format milliseconds")
		length = number("length")
		_, ok = command("play fast")
	}
	if !ok {
		stop()
		info = "Falha ao tocar • confira o arquivo e o dispositivo de áudio"
	} else {
		playing = true
		info = "Reproduzindo"
		u("SetTimer", hwnd, 1, 500, 0)
	}
	redraw()
}
func toggle() {
	if len(tracks) == 0 {
		browse()
		return
	}
	if !playing {
		start(current)
		return
	}
	if paused {
		if _, ok := command("resume fast"); !ok {
			command("play fast")
		}
		paused = false
		info = "Reproduzindo"
		u("SetTimer", hwnd, 1, 500, 0)
	} else if _, ok := command("pause fast"); ok {
		paused = true
		info = "Em pausa"
		u("KillTimer", hwnd, 1)
	}
	redraw()
}
func add(paths []string) {
	first := len(tracks)
	for _, p := range paths {
		ext := strings.ToLower(filepath.Ext(p))
		if ext != ".mp3" && ext != ".wav" {
			continue
		}
		if a, e := filepath.Abs(p); e == nil && !strings.Contains(a, `"`) {
			tracks = append(tracks, a)
		}
	}
	if first < len(tracks) {
		start(first)
	} else {
		info = "Escolha MP3 ou WAV. Para outros formatos, use a biblioteca."
		redraw()
	}
}
func browse() {
	buf := make([]uint16, 65536)
	filter := []uint16{}
	for _, s := range []string{"Música (MP3, WAV)", "*.mp3;*.wav", ""} {
		filter = append(filter, syscall.StringToUTF16(s)...)
	}
	of := openFile{Owner: hwnd, File: &buf[0], Max: uint32(len(buf)), Filter: &filter[0], Flags: 0x80000 | 0x1000 | 0x200 | 8}
	of.Size = uint32(unsafe.Sizeof(of))
	if call(syscall.NewLazyDLL("comdlg32.dll"), "GetOpenFileNameW", uintptr(unsafe.Pointer(&of))) == 0 {
		return
	}
	var parts []string
	for i, v := 0, 0; i < len(buf); i++ {
		if buf[i] != 0 {
			continue
		}
		if v == i {
			break
		}
		parts = append(parts, syscall.UTF16ToString(buf[v:i]))
		v = i + 1
	}
	if len(parts) > 1 {
		for i := 1; i < len(parts); i++ {
			parts[i] = filepath.Join(parts[0], parts[i])
		}
		parts = parts[1:]
	}
	add(parts)
}
func library() {
	if playing && !paused {
		toggle()
	}
	path, err := os.Executable()
	if err != nil || exec.Command(path, "--library").Start() != nil {
		warn("Não foi possível abrir a biblioteca.")
	}
}
func stamp(t int) string { return fmt.Sprintf("%d:%02d", t/60000, t/1000%60) }
func paint(h uintptr) {
	var ps [128]byte
	dst := u("BeginPaint", h, uintptr(unsafe.Pointer(&ps)))
	draw(dst)
	u("EndPaint", h, uintptr(unsafe.Pointer(&ps)))
}
func draw(dst uintptr) {
	dc := g("CreateCompatibleDC", dst)
	bmp := g("CreateCompatibleBitmap", dst, 700, 410)
	prev := g("SelectObject", dc, bmp)
	c := colors[theme]
	fill := func(x, y, w, height int32, color uintptr) {
		b := g("CreateSolidBrush", color)
		r := rect{x, y, x + w, y + height}
		u("FillRect", dc, uintptr(unsafe.Pointer(&r)), b)
		g("DeleteObject", b)
	}
	text := func(s string, x, y, w, height int32, size, weight, color uintptr, center bool) {
		font := g("CreateFontW", size, 0, 0, 0, weight, 0, 0, 0, 1, 0, 0, 5, 0, uintptr(unsafe.Pointer(wide("Segoe UI"))))
		old := g("SelectObject", dc, font)
		g("SetBkMode", dc, 1)
		g("SetTextColor", dc, color)
		r := rect{x, y, x + w, y + height}
		flags := uintptr(0x20 | 4 | 0x8000 | 0x800)
		if center {
			flags++
		}
		u("DrawTextW", dc, uintptr(unsafe.Pointer(wide(s))), ^uintptr(0), uintptr(unsafe.Pointer(&r)), flags)
		g("SelectObject", dc, old)
		g("DeleteObject", font)
	}
	fill(0, 0, 700, 410, c[0])
	for i, v := range []int32{14, 30, 42, 24, 12} {
		fill(28+int32(i)*7, 43-v/2, 4, v, c[2])
	}
	text("Fastify", 74, 18, 215, 50, 33, 700, c[3], false)
	btn := func(s string, x, y, w int32, hot bool) {
		bg, fg := c[1], c[3]
		if hot {
			bg, fg = c[2], c[0]
		}
		fill(x, y, w, 44, bg)
		text(s, x, y, w, 44, 18, 600, fg, true)
	}
	btn(labels[theme], 338, 21, 110, false)
	btn("Spotify e biblioteca", 458, 21, 214, false)
	fill(28, 88, 644, 168, c[1])
	title := "Player local"
	count := "ÁUDIO LOCAL"
	if len(tracks) > 0 {
		title = filepath.Base(tracks[current])
		count = fmt.Sprintf("FILA LOCAL     %02d / %02d", current+1, len(tracks))
	}
	text(count, 52, 105, 596, 27, 16, 600, c[2], false)
	text(title, 52, 137, 596, 58, 37, 700, c[3], false)
	text(info, 52, 202, 596, 32, 19, 400, c[3], false)
	text(stamp(pos), 28, 265, 60, 36, 16, 400, c[3], false)
	text(stamp(length), 612, 265, 60, 36, 16, 400, c[3], true)
	fill(88, 280, 516, 6, c[1])
	if length > 0 {
		fill(88, 280, int32(516*pos/length), 6, c[2])
	}
	label := "Tocar"
	if playing && !paused {
		label = "Pausar"
	}
	btn("+ Abrir", 28, 316, 148, false)
	btn("Anterior", 186, 316, 148, false)
	btn(label, 344, 316, 170, true)
	btn("Próxima", 524, 316, 148, false)
	text("Ctrl+O   Abrir      •      Espaço   Tocar / pausar      •      ←  →   Faixas      •      T   Tema", 28, 365, 644, 38, 15, 400, c[3], true)
	g("BitBlt", dst, 0, 0, 700, 410, dc, 0, 0, 0xcc0020)
	g("SelectObject", dc, prev)
	g("DeleteObject", bmp)
	g("DeleteDC", dc)

}
func cycle() { theme = (theme + 1) % len(colors); redraw() }
func handle(h, m, w, l uintptr) uintptr {
	switch m {
	case 2:
		stop()
		u("PostQuitMessage", 0)
		return 0
	case 0x318:
		draw(w)
		return 0
	case 15:
		paint(h)
		return 0
	case 0x113:
		if playing && !paused {
			pos = number("position")
			mode, _ := command("status fast mode")
			if mode == "stopped" {
				if current+1 < len(tracks) {
					start(current + 1)
				} else {
					stop()
					info = "Fim da fila"
				}
			}
			redraw()
		}
	case 0x233:
		var paths []string
		n := call(shell, "DragQueryFileW", w, 0xffffffff, 0, 0)
		for i := uintptr(0); i < n; i++ {
			var buf [32768]uint16
			call(shell, "DragQueryFileW", w, i, uintptr(unsafe.Pointer(&buf[0])), 32768)
			paths = append(paths, syscall.UTF16ToString(buf[:]))
		}
		call(shell, "DragFinish", w)
		add(paths)
	case 0x100:
		switch w {
		case 32:
			toggle()
		case 37:
			start(current - 1)
		case 39:
			start(current + 1)
		case 'T':
			cycle()
		case 'O':
			if u("GetKeyState", 17)&0x8000 != 0 {
				browse()
			}
		case 'B':
			library()
		}
	case 0x202:
		x, y := int(l&65535), int(l>>16)
		switch {
		case y >= 21 && y <= 65 && x >= 338 && x < 448:
			cycle()
		case y >= 21 && y <= 65 && x >= 458 && x <= 672:
			library()
		case y >= 269 && y <= 297 && x >= 88 && x < 604 && playing:
			pos = length * (x - 88) / 516
			command(fmt.Sprintf("play fast from %d", pos))
			if paused {
				command("pause fast")
			}
			redraw()
		case y >= 316 && y <= 360:
			switch {
			case x >= 28 && x < 176:
				browse()
			case x >= 186 && x < 334:
				start(current - 1)
			case x >= 344 && x < 514:
				toggle()
			case x >= 524 && x < 672:
				start(current + 1)
			}
		}
	default:
		return u("DefWindowProcW", h, m, w, l)
	}
	return 0
}
func desktop() {
	instance := call(syscall.NewLazyDLL("kernel32.dll"), "GetModuleHandleW", 0)
	class := winClass{Proc: syscall.NewCallback(handle), Instance: instance, Name: wide("FastifyLocal"), Cursor: u("LoadCursorW", 0, 32512), Icon: u("LoadIconW", 0, 32512)}
	if u("RegisterClassW", uintptr(unsafe.Pointer(&class))) == 0 {
		warn("Erro ao registrar a janela.")
		return
	}
	r := rect{0, 0, 700, 410}
	const style = 0xca0000
	u("AdjustWindowRect", uintptr(unsafe.Pointer(&r)), style, 0)
	hwnd = u("CreateWindowExW", 0, uintptr(unsafe.Pointer(class.Name)), uintptr(unsafe.Pointer(wide("Fastify"))), style, 0x80000000, 0, uintptr(r.R-r.L), uintptr(r.B-r.T), 0, 0, instance, 0)
	if hwnd == 0 {
		warn("Erro ao criar a janela.")
		return
	}
	call(shell, "DragAcceptFiles", hwnd, 1)
	u("ShowWindow", hwnd, 1)
	u("UpdateWindow", hwnd)
	if len(os.Args) > 1 && os.Args[1] != "--local" {
		add(os.Args[1:])
	}
	var msg [64]byte
	for int32(u("GetMessageW", uintptr(unsafe.Pointer(&msg)), 0, 0, 0)) > 0 {
		u("TranslateMessage", uintptr(unsafe.Pointer(&msg)))
		u("DispatchMessageW", uintptr(unsafe.Pointer(&msg)))
	}
}
