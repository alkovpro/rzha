from enum import IntFlag

class Modes(IntFlag):
    NONE = 0
    READ = 1
    WRITE = 2
    BOTH = 3
    EXEC = 8

def show(x):
    print((x.name, x.value, repr(x), isinstance(x, IntFlag), isinstance(x, int)))

for v in [0, 1, 2, 3, 4, 5, 7, 10, 14, 29, -1, -2, -8, -16, -17]:
    show(Modes(v))
show(Modes.WRITE | Modes.EXEC)
show(32 | Modes.EXEC)
show(~Modes.READ)
print(list(Modes))
