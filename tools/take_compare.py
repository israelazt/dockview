"""Compares two takes: the tracks of their toma.json, one by one.

For each track it looks at the kind, the file name, whether the file is there,
`offset_ms`, the duration (from toma.json and, when the folder has the file,
from the file itself: the boxes of an MP4 through mp4_times.py, the header of a
WAV), the resolution and the frames per second. Durations may differ by 50 ms:
two takes never last exactly the same.

Usage: python tools/take_compare.py BEFORE_FOLDER AFTER_FOLDER
Exit code 0 when they match, 1 when something differs (it says what), 2 when
a folder cannot be read.
"""
import json
import os
import sys
import wave

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import mp4_times  # noqa: E402

MARGIN_MS = 50
FIELDS = ("file", "offset_ms", "width", "height", "fps", "sample_rate", "channels")


def file_duration_ms(path):
    """How long the file says it lasts, in ms; None when it cannot be told."""
    try:
        if path.lower().endswith(".wav"):
            with wave.open(path, "rb") as w:
                return w.getnframes() * 1000 / w.getframerate()
        if path.lower().endswith(".mp4"):
            movie = mp4_times.Movie()
            with open(path, "rb") as f:
                f.seek(0, 2)
                mp4_times.walk(f, 0, f.tell(), movie)
            video = next((t for t in movie.tracks if t.handler == b"vide"), None)
            if video is None or not video.timescale:
                return None
            ticks = sum(c * d for c, d in video.stts if c)
            for parts in movie.fragments:
                ticks += sum(d for track, ds in parts if track == video.id for d in ds)
            return ticks * 1000 / video.timescale
    except (OSError, mp4_times.BadBox, wave.Error, EOFError):
        return None
    return None


def load(folder):
    with open(os.path.join(folder, "toma.json"), encoding="utf-8") as f:
        take = json.load(f)
    tracks = {}
    for track in take.get("tracks", []):
        path = os.path.join(folder, track.get("file", ""))
        track = dict(track)
        track["present"] = os.path.exists(path)
        track["real_ms"] = file_duration_ms(path) if track["present"] else None
        tracks[track["kind"]] = track
    return tracks


def close(a, b):
    return a is None or b is None or abs(a - b) <= MARGIN_MS


def compare(before, after):
    """The list of differences between two loaded takes."""
    problems = []
    for kind in sorted(set(before) | set(after)):
        a, b = before.get(kind), after.get(kind)
        if a is None or b is None:
            problems.append(f"{kind}: only in the {'before' if b is None else 'after'} take")
            continue
        for field in FIELDS:
            if a.get(field) != b.get(field):
                problems.append(f"{kind}: {field} {a.get(field)!r} -> {b.get(field)!r}")
        if not close(a.get("duration_ms"), b.get("duration_ms")):
            problems.append(f"{kind}: duration_ms {a.get('duration_ms')} -> {b.get('duration_ms')}")
        if not close(a["real_ms"], b["real_ms"]):
            problems.append(f"{kind}: file duration {a['real_ms']:.0f} ms -> {b['real_ms']:.0f} ms")
        if a["present"] != b["present"]:
            problems.append(f"{kind}: file present {a['present']} -> {b['present']}")
    return problems


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    try:
        before, after = load(sys.argv[1]), load(sys.argv[2])
    except (OSError, ValueError) as error:
        print(f"error: {error}")
        return 2
    problems = compare(before, after)
    for problem in problems:
        print(problem)
    print("the takes match" if not problems else f"{len(problems)} difference(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
