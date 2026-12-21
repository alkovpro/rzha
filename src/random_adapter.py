class Random:
    def __init__(self, seed=None, /):
        operation(self, "seed", seed)

    def seed(self, n=None, /):
        operation(self, "seed", n)

    def random(self, /):
        return operation(self, "random")

    def getrandbits(self, k, /):
        return operation(self, "bits", k)

    def getstate(self, /):
        return operation(self, "getstate")

    def setstate(self, state, /):
        operation(self, "setstate", state)
