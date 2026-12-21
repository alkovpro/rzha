def check():
    seq = [2, 3, 4]
    it = iter(seq)
    step = it.__next__
    print((step(), next(it), step(), step.__self__ is it, iter(it) is it))
    try:
        step()
    except StopIteration:
        print("exhausted")
    seq.append(5)
    print(next(it, None))
    for inner in map(iter, ("aé", (4,), [5])):
        print(inner.__next__())
check()
