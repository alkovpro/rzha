import sys
from deque_export import deque
from query_log import LogReader, read_log


def run(data, limit):
    reader = LogReader()
    for operations in data.splitlines():
        queue = deque(maxlen=limit)
        reader.queries_log = queue
        popped = []
        for op in operations:
            if op == "0":
                queue.append("SELECT")
            elif op == "1":
                queue.appendleft("UPDATE")
            elif op == "2":
                queue.extend(["BEGIN", "COMMIT"])
            elif op == "3":
                queue.extendleft(["SAVE", "RELEASE"])
            elif op == "4":
                if queue:
                    popped.append(queue.pop())
            elif op == "5":
                if queue:
                    popped.append(queue.popleft())
            elif op == "6":
                queue.rotate()
            elif op == "7":
                queue.rotate(-1)
            elif op == "8":
                queue.reverse()
            else:
                queue.clear()
        print((popped, read_log(reader)))


run(sys.stdin.read(), None if sys.argv[1] == "None" else int(sys.argv[1]))
