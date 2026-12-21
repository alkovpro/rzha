# Run by the build-time target interpreter in isolated mode.
import json
import opcode
import _opcode

data = {
    name: value for name, value in vars(opcode).items()
    if (name == "__all__" or not name.startswith("__"))
    and isinstance(value, (list, tuple, dict, int, str))
}
effects = {}
for code in range(-10, 256):
    operand = 0 if code >= opcode.HAVE_ARGUMENT else None
    try:
        effects[code] = tuple(_opcode.stack_effect(code, operand, jump=j) for j in (None, False, True))
    except ValueError:
        pass
source = "".join(f"{key} = {value!r}\n" for key, value in data.items())
print(json.dumps(dict(source=source, exports=opcode.__all__, effects=effects,
                      names={v:k for k,v in opcode.opmap.items()}, have_argument=opcode.HAVE_ARGUMENT)))
