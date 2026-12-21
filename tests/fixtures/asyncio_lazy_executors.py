import sys
import executors


def run(data):
    for row in data.splitlines():
        n = int(row)
        if n % 3 == 0:
            cls = executors.ThreadPoolExecutor
            print((n, cls.__name__, cls is getattr(executors, "ThreadPoolExecutor")))
        elif n % 3 == 1:
            cls = executors.ProcessPoolExecutor
            print((n, cls.__name__, cls is getattr(executors, "ProcessPoolExecutor")))
        else:
            print(getattr(executors, "missing" + str(n), n))


print("ready")
run(sys.stdin.read())
