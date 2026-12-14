"""Minimal Lua 5.1 bytecode loader + straight-line VM for data-only chunks (tables of constants).
Usage: python luadata.py FILE.lua  -> prints the resulting globals as JSON."""
import json
import struct
import sys
from pathlib import Path


class R:
    def __init__(self, b):
        self.b, self.p = b, 0

    def u8(self):
        v = self.b[self.p]
        self.p += 1
        return v

    def i32(self):
        v = struct.unpack_from("<i", self.b, self.p)[0]
        self.p += 4
        return v

    def count(self):
        n = self.i32()
        if n < 0 or n > len(self.b) - self.p:
            raise ValueError("Invalid section length")
        return n

    def num(self):
        v = struct.unpack_from("<d", self.b, self.p)[0]
        self.p += 8
        return v

    def s(self):
        n = self.count()
        if n == 0:
            return None
        raw = self.b[self.p:self.p + n - 1]
        self.p += n
        for enc in ("utf-8", "cp936"):
            try:
                return raw.decode(enc)
            except UnicodeDecodeError:
                pass
        return raw.decode("latin-1")


def func(r, depth=0):
    if depth > 64:
        raise ValueError("Too many nested prototypes")
    f = {}
    f["src"] = r.s()
    r.i32(); r.i32()
    f["nups"], f["np"], f["va"], f["ms"] = r.u8(), r.u8(), r.u8(), r.u8()
    f["code"] = [r.i32() & 0xFFFFFFFF for _ in range(r.count())]
    ks = []
    for _ in range(r.count()):
        t = r.u8()
        if t not in (0, 1, 3, 4):
            raise ValueError("Invalid constant type")
        ks.append(None if t == 0 else bool(r.u8()) if t == 1 else r.num() if t == 3 else r.s())
    f["k"] = ks
    f["p"] = [func(r, depth + 1) for _ in range(r.count())]
    for _ in range(r.count()):
        r.i32()
    for _ in range(r.count()):
        r.s(); r.i32(); r.i32()
    for _ in range(r.count()):
        r.s()
    return f


def norm(v):
    if isinstance(v, float) and v.is_integer():
        return int(v)
    return v


def run(f, G):
    reg = [None] * 256
    K = f["k"]

    def rk(x):
        return K[x - 256] if x >= 256 else reg[x]

    pc = 0
    code = f["code"]
    while pc < len(code):
        i = code[pc]
        pc += 1
        op = i & 0x3F
        a = (i >> 6) & 0xFF
        c = (i >> 14) & 0x1FF
        b = (i >> 23) & 0x1FF
        bx = (i >> 14)
        if op == 0:
            reg[a] = reg[b]
        elif op == 1:
            reg[a] = K[bx]
        elif op == 2:
            reg[a] = bool(b)
            if c:
                pc += 1
        elif op == 3:
            for x in range(a, b + 1):
                reg[x] = None
        elif op == 5:
            reg[a] = G.get(K[bx], 'G:' + str(K[bx]))
        elif op == 7:
            G[K[bx]] = reg[a]
        elif op == 6:
            t = reg[b]
            reg[a] = t.get(norm(rk(c))) if isinstance(t, dict) else None
        elif op == 9:
            reg[a][norm(rk(b))] = rk(c)
        elif op == 10:
            reg[a] = {}
        elif op == 18:
            v = reg[b]
            reg[a] = -v if isinstance(v, (int, float)) else None
        elif op == 11:
            reg[a + 1] = reg[b]
            reg[a] = ("method", str(reg[b])[:40] if not isinstance(reg[b], dict) else "tbl", rk(c))
        elif op == 4:
            reg[a] = None
        elif op == 21:
            reg[a] = "".join(str(reg[x]) for x in range(b, c + 1))
        elif op == 22:
            offset = bx - 131071
            if offset < 0 or pc + offset > len(code):
                raise ValueError("Only forward jumps in data chunks are supported")
            pc += offset
        elif op in (12, 13, 14, 15):
            x, y = rk(b), rk(c)
            try:
                reg[a] = {12: lambda: x + y, 13: lambda: x - y, 14: lambda: x * y, 15: lambda: x / y}[op]()
            except (TypeError, ArithmeticError):
                reg[a] = None
        elif op == 34:
            n = b if b else 0
            cc = c if c else code[pc]
            if not c:
                pc += 1
            base = (cc - 1) * 50
            for j in range(1, n + 1):
                reg[a][base + j] = reg[a + j]
        elif op == 30:
            return
        elif op == 36:
            reg[a] = "<closure>"
        elif op == 28:
            fn = reg[a]
            n = (b - 1) if b else 0
            args = [reg[a + 1 + j] for j in range(n)]
            G.setdefault("__calls", []).append([str(fn), args])
            reg[a] = None
        else:
            raise RuntimeError(f"op {op} at {pc}")


def clean(v):
    if isinstance(v, dict):
        return {str(norm(k)): clean(x) for k, x in v.items()}
    if isinstance(v, (list, tuple)):
        return [clean(x) for x in v]
    return norm(v)


HEADER = bytes.fromhex("1b4c75615100010404040800")


def loads(data):
    """Read trusted data-only Lua 5.1 chunks. Calls are recorded, never executed."""
    if not data.startswith(HEADER):
        raise ValueError("Expected Lua 5.1 LE, 32-bit sizes and 64-bit floating numbers")
    reader = R(data)
    reader.p = len(HEADER)
    values = {}
    try:
        proto = func(reader)
        if reader.p != len(data):
            raise ValueError("Trailing bytes after chunk")
        run(proto, values)
        return clean(values)
    except (IndexError, struct.error, TypeError, RecursionError) as error:
        raise ValueError("Malformed or unsupported data chunk") from error


def calls(path):
    return loads(Path(path).read_bytes()).get("__calls", [])


if __name__ == "__main__":
    json.dump(loads(Path(sys.argv[1]).read_bytes()), sys.stdout, ensure_ascii=False)
