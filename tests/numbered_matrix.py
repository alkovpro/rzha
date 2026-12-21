"""Replay numbered fixture inputs against the target CPython and a native binary."""
import shutil
import subprocess
import sys


def compare_numbered(binary, oracle, save, *, isolated=False):
    replay = ['set -eu', 'cd "$(dirname "$0")"', 'out=$(mktemp)', """trap 'rm -f "$out"' EXIT"""]
    cwd = binary.parent if isolated else None
    if isolated:
        replay += ['cases=$PWD', 'work=$(mktemp -d)', """trap 'rm -f "$out" "$work/stack_source.py"; rmdir "$work"' EXIT""", 'cd "$work"']
    prefix = '"$cases"/' if isolated else "./"
    if save:
        save.mkdir(parents=True, exist_ok=True)
        shutil.copy2(binary, save / binary.name)
    for group in range(10):
        data = "".join(f"{n}\n" for n in range(group*30000, (group+1)*30000)).encode()
        expected = subprocess.check_output([sys.executable, oracle], input=data, cwd=cwd)
        actual = subprocess.check_output([binary], input=data, cwd=cwd)
        assert actual == expected, (group, actual[:500], expected[:500])
        if save:
            (save / f"{group}.in").write_bytes(data)
            (save / f"{group}.out").write_bytes(expected)
            replay.extend([f'{prefix}{binary.name} < {prefix}{group}.in > "$out"', f'cmp {prefix}{group}.out "$out"'])
    if save:
        (save / "replay.sh").write_text("\n".join(replay)+"\n")
