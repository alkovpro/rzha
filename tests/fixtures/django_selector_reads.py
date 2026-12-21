import sys
import select
from fd import fdopen
from limited import LimitedStream
from poll_slice import PollSelector


def run(source, idle, mode):
    poll = PollSelector()
    poll.watch(idle, 1, "idle")
    for row in sys.stdin.read().splitlines():
        raw, bound, ask, mask = row.split("\t")
        offset = int(raw)
        source.seek(offset)
        events = int(mask)
        if mode == "poll":
            if events:
                poll.watch(source.fileno(), events, "body")
            ready = poll.select(0)
            flags = ready[0][1] if ready else 0
            if events:
                poll.forget(source.fileno())
        else:
            reads = [idle, source] if events & 1 else [idle]
            writes = [source] if events & 2 else []
            r, w, x = select.select(reads, writes, [], 0)
            flags = (1 if r else 0) + (2 if w else 0)
        stream = LimitedStream(source, int(bound))
        data = stream.read(int(ask)) if flags & 1 else None
        print((flags, data, stream._pos, source.tell()))


run(fdopen(int(sys.argv[1]), "r+b", closefd=False), int(sys.argv[2]), sys.argv[3])
