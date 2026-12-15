"""Run on a clean Windows runner with the verified Fastify 0.5.0 release."""
import json
import os
from pathlib import Path
import statistics
import subprocess
import time
import urllib.request

import imageio_ffmpeg
import psutil
from playwright.sync_api import sync_playwright

track = Path("benchmark.mp3").resolve()
subprocess.run([imageio_ffmpeg.get_ffmpeg_exe(), "-loglevel", "error", "-y",
                "-f", "lavfi", "-i", "aevalsrc=0.05*sin(440*2*PI*t)|0.05*sin(550*2*PI*t):s=44100:d=150",
                "-codec:a", "libmp3lame", "-b:a", "320k", str(track)], check=True)
cores = psutil.cpu_count()
print("CPU count", cores, "MP3 bytes", track.stat().st_size)
samples = []
clock = time.perf_counter

def measure(label, n):
    start = clock()
    rows = []
    last = {}
    for i in range(n + 1):
        time.sleep(max(0, start + i - clock()))
        mem = private = cpu = 0
        processes = [root] + root.children(recursive=True)
        for proc in processes:
            try:
                info = proc.memory_info()
                ticks = proc.cpu_times()
            except psutil.NoSuchProcess:
                continue
            mem += info.rss
            private += info.private
            total = ticks.user + ticks.system
            cpu += max(0, total - last.get(proc.pid, total))
            last[proc.pid] = total
        state = page.evaluate("""() => ({position:audio.currentTime,paused:audio.paused,
        decoded:audio.webkitAudioDecodedByteCount||0,stalls:window.stalls||0})""")
        rows.append(dict(t=clock()-start, rss=mem/1048576, private=private/1048576,
                         cpu=cpu, processes=len(processes), **state))
    samples.append({label:rows})
    Path("results.json").write_text(json.dumps(samples, indent=2))
    elapsed = rows[-1]['t']-rows[0]['t']
    moved = rows[-1]['position']-rows[0]['position']
    print("RESULT", label, "seconds", round(elapsed,2), "advanced", round(moved,2),
          "cpu_pct", round(sum(r['cpu'] for r in rows[1:])*100/cores/elapsed,2),
          "stalls", rows[-1]['stalls']-rows[0]['stalls'], "decoded", rows[-1]['decoded'],
          "processes", len(processes))
    for key in ['rss','private']:
        values = [r[key] for r in rows]
        print("MEM", label, key, "avg", round(statistics.mean(values),1),
              "peak",round(max(values),1))
    if label.startswith("play"):
        assert moved > elapsed*0.95 and not any(r['paused'] for r in rows)

import sys
if '--instrumented' in sys.argv:
    import ctypes

    def read_title():
        titles=[]
        win=ctypes.windll.user32
        @ctypes.WINFUNCTYPE(ctypes.c_bool, ctypes.c_void_p, ctypes.c_void_p)
        def callback(h, _):
            buf=ctypes.create_unicode_buffer(1024)
            win.GetWindowTextW(ctypes.c_void_p(h),buf,1024)
            if buf.value.startswith('Bench '):
                titles.append(json.loads(buf.value[6:]))
            return True
        win.EnumWindows(callback,0)
        return titles[0] if titles else None

    class Stats:
        def evaluate(self, _):
            return read_title()

    app=subprocess.Popen([str(Path('Instrumented.exe').resolve())])
    root=psutil.Process(app.pid)
    page=Stats()
    try:
        for _ in range(80):
            if read_title(): break
            time.sleep(.2)
        print("Instrumented ready",read_title())
        measure("idle",10)
        # Send a key only to the test application's own WebView window.
        win=ctypes.windll.user32
        @ctypes.WINFUNCTYPE(ctypes.c_bool,ctypes.c_void_p,ctypes.c_void_p)
        def send_key(handle,unused):
            h=ctypes.c_void_p(handle)
            buf=ctypes.create_unicode_buffer(256)
            win.GetClassNameW(h,buf,256)
            print('WebView child',buf.value)
            if 'Chrome_RenderWidgetHostHWND' in buf.value:
                win.PostMessageW(h,256,65,0x001e0001)
                win.PostMessageW(h,257,65,0xc01e0001)
            return True
        @ctypes.WINFUNCTYPE(ctypes.c_bool,ctypes.c_void_p,ctypes.c_void_p)
        def find_window(handle,unused):
            h=ctypes.c_void_p(handle)
            pid=ctypes.c_ulong()
            win.GetWindowThreadProcessId(h,ctypes.byref(pid))
            if pid.value==app.pid:
                win.EnumChildWindows(h,send_key,0)
            return True
        win.EnumWindows(find_window,0)
        for _ in range(55):
            if read_title()['position']>.1:break
            time.sleep(.2)
        print("Playback started",read_title())
        for i in range(3):measure("play"+str(i+1),20)
        for _ in range(40):
            if read_title()['paused']:break
            time.sleep(.2)
        measure("paused",10)
    finally:
        if app.poll() is None:app.terminate()
else:
    with sync_playwright() as pw:
        started = clock()
        app = subprocess.Popen([str(Path('Fastify.exe').resolve())],
            env=dict(os.environ, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222 --remote-debugging-address=127.0.0.1"))
        try:
            root = psutil.Process(app.pid)
            for _ in range(15):
                time.sleep(.15)
                try:
                    with urllib.request.urlopen('http://127.0.0.1:9222/json/list',timeout=.4) as response:
                        if any(t['url'].startswith('http://127.0.0.1:43821') for t in json.load(response)):
                            break
                except OSError:
                    pass
            browser = pw.chromium.connect_over_cdp("http://127.0.0.1:9222", timeout=15000)
            page = next(p for c in browser.contexts for p in c.pages if p.url.startswith('http://127.0.0.1:43821'))
            page.set_default_timeout(12000)
            page.wait_for_selector('#offline')
            print("Observed ready seconds including instrumentation",round(clock()-started,2))
            page.click('#offline')
            page.set_input_files('#files',str(track))
            page.wait_for_selector('.row')
            time.sleep(3)
            measure('idle',10)
            page.evaluate("() => {window.stalls=0;audio.addEventListener('waiting',()=>window.stalls++)}")
            t = clock()
            page.click('.row')
            page.wait_for_function('audio.currentTime>0 && !audio.paused')
            print("Click to progress seconds",round(clock()-t,3))
            for i in range(3):
                measure("play"+str(i+1),20)
            page.click('#play')
            page.wait_for_function('audio.paused')
            measure('paused',10)
        finally:
            if app.poll() is None:
                app.terminate()
