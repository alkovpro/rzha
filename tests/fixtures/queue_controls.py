from _queue import Empty, SimpleQueue


if SimpleQueue is None:
    SimpleQueue = None


def check():
    q = SimpleQueue()
    print(q.empty(), q.qsize(), q.put(1, False), q.put_nowait(None))
    print(q.get_nowait(), q.get(), q.empty())
    for block, timeout in [(False, -1), (True, 0), (True, 0.001)]:
        try:
            q.get(block, timeout)
        except Empty:
            print("empty")
    try:
        q.get(True, -1)
    except ValueError:
        print("negative")


check()
