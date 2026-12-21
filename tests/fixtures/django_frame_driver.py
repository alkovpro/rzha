def run(rows):
    values = (1, 2, 3, 4, 5, 6, 7, 8)
    for row in rows.splitlines():
        index, mode, marked = row.split("\t")
        func = probes[int(index)]
        settings.DEBUG = mode == "debug"
        if mode == "plain":
            print(func(*values))
        else:
            names = marked.split(",") if marked else []
            print(wrap(names, func, values))


run(sys.stdin.read())
