"""Emit normalization data for the target CPython Unicode version."""
import json
import sys
import unicodedata as u

canonical, compatibility, combining, pairs = [], [], [], []
for cp in range(sys.maxunicode + 1):
    c = chr(cp)
    if ccc := u.combining(c):
        combining.append((cp, ccc))
    raw = u.decomposition(c)
    if not raw:  # Hangul syllables have an algorithmic mapping.
        continue
    nfd = u.normalize("NFD", c)
    nfkd = u.normalize("NFKD", c)
    if nfd != c:
        canonical.append((cp, nfd))
    if nfkd != nfd:
        compatibility.append((cp, nfkd))
    if not raw.startswith("<"):
        parts = [int(n, 16) for n in raw.split()]
        if len(parts) == 2 and u.normalize("NFC", "".join(map(chr, parts))) == c:
            pairs.append((parts, cp))

print(json.dumps(dict(canonical=canonical, compatibility=compatibility,
                      combining=combining, pairs=sorted(pairs))))
