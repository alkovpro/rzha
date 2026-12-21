import sys
from _weakref import ref
from dispatcher_slice import Signal


class Receiver:
    pass


def run(text):
    signal = Signal()
    strong = Receiver()
    live = ref(strong)
    dead = ref(Receiver())
    choices = {"s": strong, "w": live, "d": dead}
    for row in text.splitlines():
        flag, states = row.split("\t")
        signal._dead_receivers = flag == "1"
        signal.receivers = [(i, choices[states[i]]) for i in range(len(states))]
        signal._clear_dead_receivers()
        print(([r[0] for r in signal.receivers], signal._dead_receivers))


run(sys.stdin.read())
