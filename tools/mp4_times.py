"""How long the video of an MP4 lasts according to its boxes.

Reads only the box headers (never the pictures), of a plain MP4 (`stts`) or a
fragmented one (`moof`/`traf`/`tfhd`/`trun`, with the default duration of
`tfhd` and, without it, of `trex`).

Usage: python tools/mp4_times.py <file.mp4>
"""

import struct
import sys

# Boxes whose content is other boxes, on the way to the ones read here.
CONTAINERS = {b"moov", b"trak", b"mdia", b"minf", b"stbl", b"mvex", b"moof", b"traf"}


class BadBox(Exception):
    """A box that does not add up."""


def boxes(file, start, end):
    """The (type, content start, content end) of the boxes between two offsets."""
    at = start
    while at < end:
        file.seek(at)
        head = file.read(8)
        if len(head) < 8 or at + 8 > end:
            raise BadBox(f"a box header is cut short at byte {at}")
        size, kind = struct.unpack(">I4s", head)
        content = at + 8
        if size == 1:
            large = file.read(8)
            if len(large) < 8:
                raise BadBox(f"a large size is cut short at byte {at}")
            size = struct.unpack(">Q", large)[0]
            content += 8
        elif size == 0:
            size = end - at
        if at + size < content or at + size > end:
            raise BadBox(f"box {kind!r} at byte {at} says {size} bytes, which do not fit")
        yield kind, content, at + size
        at += size


class Reader:
    """The payload of one box, read field by field."""

    def __init__(self, file, kind, start, end):
        file.seek(start)
        self.data = file.read(end - start)
        self.kind = kind
        self.at = 0

    def skip(self, count):
        self.take(count)

    def take(self, count):
        if self.at + count > len(self.data):
            raise BadBox(f"box {self.kind!r} is shorter than its fields")
        piece = self.data[self.at : self.at + count]
        self.at += count
        return piece

    def u32(self):
        return struct.unpack(">I", self.take(4))[0]

    def version_and_flags(self):
        word = self.u32()
        return word >> 24, word & 0xFFFFFF


class Track:
    def __init__(self):
        self.id = 0
        self.timescale = 0
        self.handler = b""
        self.stts = []  # (count, duration)


class Movie:
    def __init__(self):
        self.tracks = []
        self.trex = {}  # track id -> default duration
        self.fragments = []  # one list of (track id, [durations]) per moof


def read_track_header(reader, track):
    version, _ = reader.version_and_flags()
    reader.skip(16 if version == 1 else 8)
    track.id = reader.u32()


def read_media_header(reader, track):
    version, _ = reader.version_and_flags()
    reader.skip(16 if version == 1 else 8)
    track.timescale = reader.u32()


def read_stts(reader, track):
    reader.version_and_flags()
    for _ in range(reader.u32()):
        count = reader.u32()
        track.stts.append((count, reader.u32()))


def read_fragment_header(reader):
    """(track id, default sample duration or None) from a `tfhd`."""
    _, flags = reader.version_and_flags()
    track = reader.u32()
    if flags & 0x01:
        reader.skip(8)
    if flags & 0x02:
        reader.skip(4)
    return track, reader.u32() if flags & 0x08 else None


def read_run(reader, default):
    """The duration of every sample of a `trun`."""
    _, flags = reader.version_and_flags()
    count = reader.u32()
    if flags & 0x001:
        reader.skip(4)
    if flags & 0x004:
        reader.skip(4)
    durations = []
    for _ in range(count):
        duration = reader.u32() if flags & 0x100 else default
        if duration is None:
            raise BadBox("a sample has no duration, and neither tfhd nor trex gives one")
        reader.skip(sum(4 for bit in (0x200, 0x400, 0x800) if flags & bit))
        durations.append(duration)
    return durations


def read_traf(file, start, end, movie):
    track, default, durations = None, None, []
    for kind, a, b in boxes(file, start, end):
        if kind == b"tfhd":
            track, default = read_fragment_header(Reader(file, kind, a, b))
            if default is None:
                default = movie.trex.get(track)
        elif kind == b"trun":
            if track is None:
                raise BadBox("a trun comes before its tfhd")
            durations += read_run(Reader(file, kind, a, b), default)
    if track is None:
        raise BadBox("a traf has no tfhd")
    movie.fragments[-1].append((track, durations))


def walk(file, start, end, movie):
    for kind, a, b in boxes(file, start, end):
        if kind == b"trak":
            movie.tracks.append(Track())
        if kind == b"moof":
            movie.fragments.append([])
        if kind == b"traf":
            read_traf(file, a, b, movie)
        elif kind in CONTAINERS:
            walk(file, a, b, movie)
        elif kind == b"tkhd":
            read_track_header(Reader(file, kind, a, b), movie.tracks[-1])
        elif kind == b"mdhd":
            read_media_header(Reader(file, kind, a, b), movie.tracks[-1])
        elif kind == b"hdlr" and movie.tracks:
            reader = Reader(file, kind, a, b)
            reader.skip(8)
            handler = reader.take(4)
            # The first one of a track is its media's.
            movie.tracks[-1].handler = movie.tracks[-1].handler or handler
        elif kind == b"stts":
            read_stts(Reader(file, kind, a, b), movie.tracks[-1])
        elif kind == b"trex":
            reader = Reader(file, kind, a, b)
            reader.version_and_flags()
            track = reader.u32()
            reader.skip(4)
            movie.trex[track] = reader.u32()


def report(movie):
    video = next((t for t in movie.tracks if t.handler == b"vide"), None)
    if video is None or video.timescale == 0:
        raise BadBox("there is no video track with a timescale")
    fragments = []  # the durations of the video in each fragment that has it
    for parts in movie.fragments:
        durations = [d for track, ds in parts if track == video.id for d in ds]
        if durations:
            fragments.append(durations)
    plain = [(count, duration) for count, duration in video.stts if count]
    samples = sum(c for c, _ in plain) + sum(len(f) for f in fragments)
    total = sum(c * d for c, d in plain) + sum(sum(f) for f in fragments)
    longest, where = max(((d, "moov") for _, d in plain), default=(0, "-"))
    for number, durations in enumerate(fragments, 1):
        if max(durations) > longest:
            longest, where = max(durations), f"fragment {number}"
    seconds = lambda ticks: ticks / video.timescale
    print(f"samples: {samples}")
    print(f"sum of durations: {seconds(total):.3f} s")
    print(f"fragments: {len(fragments)}")
    print(f"longest duration: {seconds(longest) * 1000:.3f} ms, in {where}")
    numbered = list(enumerate(fragments, 1))
    for title, chosen in (("first", numbered[:5]), ("last", numbered[-5:])):
        lasts = ", ".join(f"{n}: {seconds(f[-1]) * 1000:.3f} ms" for n, f in chosen)
        print(f"last duration of the {title} fragments: {lasts or 'none'}")


def main():
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    movie = Movie()
    try:
        with open(sys.argv[1], "rb") as file:
            file.seek(0, 2)
            walk(file, 0, file.tell(), movie)
        report(movie)
    except (OSError, BadBox) as error:
        print(f"error: {error}")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
