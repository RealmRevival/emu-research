import struct
import unittest
from emu_research.luadata import HEADER, loads


class ReaderTests(unittest.TestCase):
    def test_header_and_sections(self):
        for bad in (b"", HEADER, HEADER + bytes(8), HEADER + b"bad"):
            with self.assertRaises(ValueError):
                loads(bad)

    def test_data_only(self):
        def word(n):
            return struct.pack("<I", n)
        head = HEADER + bytes(15) + bytes([2])
        code = word(3) + word(1) + word(7 | 1 << 14) + word(30)
        constants = word(2) + bytes([3]) + struct.pack("<d", 42) + bytes([4]) + word(2) + b"x\0"
        self.assertEqual(loads(head + code + constants + bytes(16)), {"x": 42})
