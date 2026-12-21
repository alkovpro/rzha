import gc
import sys
from _weakref import ref
from dispatcher_slice import Signal


class Receiver:
    pass


def wire(signal, edges, roots):
    nodes = [Receiver() for i in range(5)]
    held = []
    rows = []
    for i in range(5):
        node = nodes[i]
        if edges[i] != "-":
            node.peer = nodes[int(edges[i])]
        if roots[i] == "1":
            held.append(node)
        rows.append((i, ref(node, signal._remove_receiver)))
    signal.receivers = rows
    return held


def snapshot(edges, roots, collect):
    signal = Signal()
    signal._dead_receivers = False
    held = wire(signal, edges, roots)
    if collect == "1":
        gc.collect(0)
    dirty = signal._dead_receivers
    signal._clear_dead_receivers()
    result = ([row[0] for row in signal.receivers], dirty, signal._dead_receivers)
    # Release surviving edges explicitly so each row starts with a fresh graph.
    for key, wr in signal.receivers:
        obj = wr()
        if obj is not None:
            obj.peer = None
    signal.receivers = []
    return result


def run(text):
    gc.disable()
    for row in text.splitlines():
        edges, roots, collect = row.split("\t")
        print(snapshot(edges, roots, collect))


run(sys.stdin.read())
