import io
import struct
import unittest
import sys
from pathlib import Path
sys.path.insert(0,str(Path(__file__).parent))
from types import SimpleNamespace
from verifier_neo import check, HEADER, MIB

class FakeFile:
    def __init__(self, sizes=(1,1,1,1,0,1), magic=b'NEO', length=None):
        h=bytearray(HEADER);h[:3]=magic;h[3]=1;struct.pack_into('<6I',h,4,*sizes);h[44:49]=b'test\0'
        self.header=bytes(h);self.length=HEADER+sum(sizes) if length is None else length
    def stat(self): return SimpleNamespace(st_size=self.length)
    def open(self,mode): assert mode=='rb';return io.BytesIO(self.header)
    def __str__(self):return 'fake.neo'

class Checks(unittest.TestCase):
    def test_valid(self):self.assertEqual(check(FakeFile())['generic_layout_errors'],[])
    def test_oversized_program(self):self.assertTrue(any(x.startswith('P size') for x in check(FakeFile((9*MIB+1,1,1,1,0,1)))['generic_layout_errors']))
    def test_separate_v2(self):self.assertTrue(any('V2 is nonzero' in x for x in check(FakeFile((1,1,1,1,1,1)))['generic_layout_errors']))
    def test_truncated_payload(self):self.assertTrue(any('length' in x for x in check(FakeFile(length=HEADER))['generic_layout_errors']))
    def test_bad_magic(self):
        with self.assertRaises(ValueError):check(FakeFile(magic=b'BAD'))
    def test_partial_warning(self):self.assertTrue(any('zero-size' in x for x in check(FakeFile((1,0,1,1,0,1)))['warnings']))
if __name__=='__main__':unittest.main()
