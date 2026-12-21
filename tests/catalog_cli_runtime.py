"""Replay the Linux CPython transcript in the single-file scratch image."""
import argparse
import json
from pathlib import Path
import subprocess
import tarfile
import tempfile


def verify_image(image):
    with tempfile.TemporaryFile() as archive:
        subprocess.run(["docker", "image", "save", image], stdout=archive, check=True)
        archive.seek(0)
        with tarfile.open(fileobj=archive) as image_tar:
            manifest, = json.load(image_tar.extractfile("manifest.json"))
            layer, = manifest["Layers"]
            with tarfile.open(fileobj=image_tar.extractfile(layer), mode="r|*") as files:
                payload = [entry.name.removeprefix("./") for entry in files if not entry.isdir()]
    if payload != ["catalog-validate"]:
        raise AssertionError(f"Unexpected image contents: {payload}")


def replay(image, cases):
    verify_image(image)
    records = json.loads((cases / "expected.json").read_text())
    for record in records:
        result = subprocess.run(
            ["docker", "run", "--rm", "--read-only", "--network", "none", "--mount",
             f"type=bind,source={cases},target=/cases,readonly", "-w", "/cases", image, *record["args"]],
            capture_output=True, timeout=30,
        )
        actual = (result.stdout, result.stderr, result.returncode)
        expected = (bytes.fromhex(record["stdout"]), bytes.fromhex(record["stderr"]), record["code"])
        if actual != expected:
            raise AssertionError((record["name"], expected, actual))
    print(f"{len(records)} CPython transcripts matched in the scratch image containing only /catalog-validate.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image")
    parser.add_argument("cases", type=Path)
    args = parser.parse_args()
    replay(args.image, args.cases.resolve())
