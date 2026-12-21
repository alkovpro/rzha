def controls():
    print((capwords("  sErVer  LOG\tresponse "), capwords("read::ONLY", ":")))
    for fmt in ("{", "}", "{a{b}", "{bad", "{key!", "{key!s", "{key!sX}", "{:{{}}}", "{x[}]}", "a{{b}}"):
        try:
            print(list(_string.formatter_parser(fmt)))
        except ValueError as error:
            print(str(error))
    for field in ("١.x[１０]", "x[3]q.z", "x..q", "x[", ".many", "x[]"):
        first, rest = _string.formatter_field_name_split(field)
        print(first)
        for step in range(4):
            try:
                print(next(rest, None))
            except ValueError as error:
                print(str(error))


controls()
