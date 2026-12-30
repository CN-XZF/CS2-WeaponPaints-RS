"""Build compact Simplified Chinese catalogs. Only needed when updating data."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import gzip
import hashlib
import json
import re
from pathlib import Path
import tempfile
from urllib.request import urlopen

SOURCE = 'https://raw.githubusercontent.com/ByMykel/CSGO-API/main/public/api/zh-CN/'
TARGET = Path(__file__).resolve().parents[1] / 'data' / 'zh-CN'
FILES = ['skins', 'agents', 'music_kits', 'collectibles', 'stickers', 'keychains']


def fetch(url):
    with urlopen(url, timeout=45) as response:
        return response.read()


def compact(name, row):
    item = {k: row[k] for k in ('id', 'name', 'image')}
    if not all(isinstance(v, str) and v for v in item.values()):
        raise ValueError(f'Incomplete item in {name}')
    if item['image'].startswith('https://community.akamai.steamstatic.com/economy/image/'):
        item['image'] += '/256x198'
    if name in ('skins', 'stickers', 'keychains'):
        item['rarity'] = {'color': row['rarity']['color']}
    if name == 'skins':
        item['weapon'] = {'id': row['weapon']['id']}
        item['category'] = {'id': row['category']['id']}
        item['paint_index'] = row['paint_index']
    elif name == 'agents':
        item['team'] = {'id': row['team']['id']}
        item['model_player'] = row['model_player']
    elif name == 'collectibles':
        item['type'] = row['type']
    return item


def localize(item):
    url = item['image']
    if not url.startswith('https://raw.githubusercontent.com/ByMykel/'):
        return
    filename = hashlib.sha256(url.encode()).hexdigest() + '.png'
    dest = TARGET / 'images' / filename
    if not dest.exists():
        image = fetch(url)
        if not image.startswith(b'\x89PNG\r\n\x1a\n'):
            raise ValueError('Invalid image: ' + url)
        with tempfile.NamedTemporaryFile(dir=dest.parent, delete=False) as tmp:
            tmp.write(image)
        Path(tmp.name).chmod(0o644)
        Path(tmp.name).replace(dest)
    item['image'] = './data/zh-CN/images/' + filename


def route_thumbnail(item, shards):
    url = item['image']
    if url.startswith('./data/zh-CN/images/'):
        return
    if not re.fullmatch(r'https://(?:community[.]akamai[.]steamstatic[.]com/economy/image/[A-Za-z0-9_-]+/256x198'
                        r'|cdn[.]steamstatic[.]com/apps/730/icons/econ/[A-Za-z0-9_/.-]+[.]png)', url):
        raise ValueError('Unknown image source: ' + url)
    key = hashlib.sha256(url.encode()).hexdigest()
    shards[key[0]][key] = url
    item['image'] = './image.php?k=' + key


def stage(directory, filename, data):
    payload = json.dumps(data, ensure_ascii=False, separators=(',', ':')).encode()
    compressed = gzip.compress(payload, compresslevel=6, mtime=0)
    output = Path(directory) / filename
    output.write_bytes(compressed)
    output.chmod(0o644)
    return len(compressed)


def build(source):
    (TARGET / 'images').mkdir(parents=True, exist_ok=True)
    # Stage and verify all catalogs before replacing any live file.
    with tempfile.TemporaryDirectory(dir=TARGET) as temp, ThreadPoolExecutor(5) as pool:
        shards = {c: {} for c in '0123456789abcdef'}
        for name in FILES:
            path = name + '.json'
            raw = (source / path).read_bytes() if source else fetch(SOURCE + path)
            rows = json.loads(raw)
            if not isinstance(rows, list) or not rows:
                raise ValueError('Empty or invalid catalog: ' + name)
            items = [compact(name, row) for row in rows]
            list(pool.map(localize, items))
            for item in items:
                route_thumbnail(item, shards)
            size = stage(temp, path + '.gz', items)
            print(f'{name}: {len(items)} items, {len(raw)} -> {size} bytes', flush=True)
        for prefix, urls in shards.items():
            stage(temp, f'sources-{prefix}.json.gz', urls)
        # Publish source maps before catalogs that refer to new image keys.
        for output in sorted(Path(temp).iterdir(), key=lambda path: not path.name.startswith('sources-')):
            output.replace(TARGET / output.name)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source', type=Path, help='Directory with downloaded zh-CN JSON files')
    build(parser.parse_args().source)
