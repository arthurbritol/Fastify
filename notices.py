import json
from pathlib import Path
import subprocess
packages = json.loads(subprocess.check_output([
    'cargo', 'metadata', '--format-version', '1', '--locked',
    '--filter-platform', 'x86_64-pc-windows-msvc'
]))['packages']
with open('THIRD_PARTY.txt','w',encoding='utf8') as out:
    for pkg in packages:
        if not pkg['source']:
            continue
        print(pkg['name'], pkg['version'], pkg['license'], pkg['repository'],file=out)
        root = Path(pkg['manifest_path']).parent
        files = [f for f in root.iterdir() if f.is_file() and f.name.upper().startswith(('LICENSE','LICENCE','NOTICE','COPYING'))]
        if pkg.get('license_file'):
            files.append(root / pkg['license_file'])
        for f in sorted(set(files)):
            if f.is_file():
                print(f.read_text(encoding='utf8',errors='replace'), file=out)
