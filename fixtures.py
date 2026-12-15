"""Generate short tones in four formats for the decoder integration tests."""
from pathlib import Path
import subprocess
import imageio_ffmpeg

folder = Path("fixtures")
folder.mkdir(exist_ok=True)
for ext in ("mp3", "wav", "flac", "ogg"):
    subprocess.run([
        imageio_ffmpeg.get_ffmpeg_exe(), "-y", "-loglevel", "error",
        "-f", "lavfi", "-i", "sine=frequency=440:duration=4:sample_rate=44100",
        "-ac", "2", str(folder / f"Faixa.{ext}")
    ], check=True)
