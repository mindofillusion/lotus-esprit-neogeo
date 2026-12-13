import struct
import unittest
from tools.verifier_circuit import check, Invalid
W = lambda *x: struct.pack('>' + 'H' * len(x), *x)
def sample():
    m = {'segments': 1, 'samples': 16, 'c_tiles': 2}
    p = {'maps': W(*([0] * 64)), 'map_groups': W(0,0,0,0,0),
         'column_refs': W(0,0), 'column_top': W(0,0,0),
         'column_bottom': W(0,0,0,0), 'tile_pairs': W(1,0),
         'slopes': bytes(16), 'hazards': bytes(8), 'models': bytes(4), 'colors': bytes(32)}
    return m, p
class ValidatorTests(unittest.TestCase):
    def test_synthetic_valid(self):
        m,p = sample(); self.assertEqual(check(m,p)['reachable_pairs'], 1)
    def test_sample_ram_overrun(self):
        m,p = sample();m['samples']=4112;m['segments']=257
        with self.assertRaisesRegex(Invalid,'samples'):check(m,p)
    def test_partial_map(self):
        m,p=sample();p['maps']=p['maps'][:-2]
        with self.assertRaisesRegex(Invalid,'maps'):check(m,p)
    def test_out_of_bounds_group(self):
        m,p=sample();p['maps']=W(1)+p['maps'][2:]
        with self.assertRaisesRegex(Invalid,'map_groups'):check(m,p)
    def test_out_of_bounds_pair(self):
        m,p=sample();p['column_bottom']=W(0,0,0,1)
        with self.assertRaisesRegex(Invalid,'tile_pairs'):check(m,p)
    def test_missing_c_tile_and_palette(self):
        m,p=sample();p['tile_pairs']=W(2,0)
        with self.assertRaisesRegex(Invalid,'C tiles'):check(m,p)
        p['tile_pairs']=W(1,0x100)
        with self.assertRaisesRegex(Invalid,'palette'):check(m,p)
    def test_work_ram_overrun(self):
        m,p=sample();p['hazards']=bytes(0x801)
        with self.assertRaisesRegex(Invalid,'hazards exceeds'):check(m,p)
    def test_unreachable_garbage_is_ignored(self):
        m,p=sample();p['tile_pairs']+=W(65535,0xffff)
        self.assertEqual(check(m,p)['reachable_pairs'],1)
if __name__ == '__main__':unittest.main()


