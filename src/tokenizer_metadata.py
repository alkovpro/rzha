import itertools
import json
import token
import tokenize

print("const NUMBER_PATTERN: &str =", json.dumps(tokenize.Number), ";")
print("const OPERATORS: &[(&str,u8)] = &[")
for op, number in sorted(token.EXACT_TOKEN_TYPES.items(), key=lambda item: -len(item[0])):
    print(f"({json.dumps(op)}, {number}),")
print("];")
for name, predicate in (("ID_START", str.isidentifier), ("ID_CONTINUE", lambda c: ("A" + c).isidentifier())):
    print(f"const {name}: &[(u32,u32)] = &[")
    for allowed, values in itertools.groupby(range(128, 0x110000), lambda n: predicate(chr(n))):
        if allowed:
            values = list(values)
            print(f"({values[0]},{values[-1]}),")
    print("];")
