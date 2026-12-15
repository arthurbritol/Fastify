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

with sync_playwright() as pw:
    started = clock()
    app = subprocess.Popen([str(Path('Fastify.exe').resolve())],
        env=dict(os.environ, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"))
    try:
        root = psutil.Process(app.pid)
        for _ in range(180):
            time.sleep(.15)
            try:
                with urllib.request.urlopen('http://127.0.0.1:9222/json/list',timeout=1) as response:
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
