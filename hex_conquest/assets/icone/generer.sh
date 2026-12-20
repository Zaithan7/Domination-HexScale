#!/bin/bash
# Regenere l'icone du jeu a partir de icone.svg (il faut ffmpeg et python3).
# - icone.ico        : l'icone de l'exe Windows (16 a 256 px), integree par build.rs
# - icone_NN.rgba    : l'icone de la fenetre (16, 32, 64 px), integree par main.rs
# - icone_256.png    : apercu
set -euo pipefail
cd "$(dirname "$0")"
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
ffmpeg -loglevel error -y -i icone.svg -vf scale=1024:1024 "$T/1024.png"
for s in 16 24 32 48 64 128 256; do
    ffmpeg -loglevel error -y -i "$T/1024.png" -vf "scale=$s:$s:flags=lanczos" "$T/$s.png"
done
for s in 16 32 64; do
    ffmpeg -loglevel error -y -i "$T/$s.png" -pix_fmt rgba -f rawvideo "icone_$s.rgba"
done
cp "$T/256.png" icone_256.png
python3 -I - "$T" <<'PY'
import struct, sys
d = sys.argv[1]
tailles = [16, 24, 32, 48, 64, 128, 256]
images = [open(f"{d}/{s}.png", "rb").read() for s in tailles]
sortie = struct.pack("<HHH", 0, 1, len(images))
decalage = 6 + 16 * len(images)
for s, img in zip(tailles, images):
    sortie += struct.pack("<BBBBHHII", s % 256, s % 256, 0, 0, 1, 32, len(img), decalage)
    decalage += len(img)
open("icone.ico", "wb").write(sortie + b"".join(images))
PY
echo "icone regeneree"
