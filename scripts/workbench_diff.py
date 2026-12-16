"""Compare native and official client areas with zero RGB tolerance, without resizing."""
import argparse
import json
from pathlib import Path

from PIL import Image, ImageChops


def compare(reference, candidate, output):
    if output.resolve() in (reference.resolve(), candidate.resolve()):
        raise ValueError('The difference image must not replace either input')
    with Image.open(reference) as a, Image.open(candidate) as b:
        if a.size != b.size:
            raise ValueError(f'Client size mismatch: {a.size} != {b.size}')
        delta = ImageChops.difference(a.convert('RGB'), b.convert('RGB'))
    red, green, blue = delta.split()
    peak = ImageChops.lighter(ImageChops.lighter(red, green), blue)
    pixels = peak.width * peak.height
    changed = pixels - peak.histogram()[0]
    peak.point(lambda n: 255 if n else 0).save(output, 'PNG')
    return dict(size=peak.size, total=pixels, different=changed,
                matchingPercent=100 * (pixels - changed) / pixels,
                maxChannelError=peak.getextrema()[1], bounds=peak.getbbox())


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ('reference', 'candidate', 'output'):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    report = compare(args.reference, args.candidate, args.output)
    print(json.dumps(report))
    raise SystemExit(int(report['different'] != 0))
