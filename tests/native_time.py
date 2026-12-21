"""Compare the supported struct_time sequence operations with the host CPython."""
import os
import subprocess
import sys
import tempfile
from pathlib import Path

compiler = Path(__file__).resolve().parents[1] / "target/debug/rzha"
with tempfile.TemporaryDirectory() as directory:
    work = Path(directory)
    entry = work / "main.py"
    out = work / "out"
    lines = ["import time as clock", "from time import gmtime as utc"]
    for ts in (-62135596800, -2203891200, -1, 0, 951782400, 4107542400, 253402300799):
        lines.extend([f"print(clock.gmtime({ts})[:])", f"print(utc({ts})[-2])"])
    for ts in (-1.25, 0, 951782400, 1593561600):
        lines.extend([f"print(clock.localtime({ts})[:])", f"print(clock.localtime({ts}).tm_gmtoff)", f"print(clock.ctime({ts}))"])
    for fields in [(1969,12,31,23,59,59,0,1,-1), (2024,3,10,2,30,0,0,1,-1),
                   (2024,11,3,1,30,0,0,1,0), (2024,11,3,1,30,0,0,1,1),
                   (2024,13,0,26,0,60,0,1,-1)]:
        lines.append(f"print(clock.mktime({fields!r}))")
    lines.append("print(clock.mktime(clock.localtime(-1)))")
    lines.append("print(clock.time() > 0)")
    entry.write_text("\n".join(lines))
    command = [compiler, entry, out, "--python", sys.executable]
    subprocess.run(command, check=True)
    binary = work / "time"
    subprocess.run(["rustc", out / "main.rs", "-o", binary], check=True)
    for zone in ("UTC0", "EST5EDT,M3.2.0,M11.1.0"):
        env = dict(os.environ, TZ=zone)
        assert subprocess.check_output([binary], env=env) == subprocess.check_output([sys.executable, entry], env=env)
    for expr in ("clock.gmtime(0, 1)", "clock.gmtime()[:6]"):
        entry.write_text(f"import time as clock\nprint({expr})\n")
        assert subprocess.run(command).returncode == 2
        assert not (out / "main.rs").exists()
print("UTC and local time fields match CPython")
