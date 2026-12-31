"""Re-read raw big-endian PUAE measurements and verify the reference CSVs."""
import numpy as np
for turn in (0,23,-16):
    raw = np.fromfile(f'bench/a{turn}', '>i2').reshape(-1,204).astype('int64')[30:687]
    traffic = raw[:,90:].reshape(-1,19,6)[:,::-1,:]
    z = raw[:,2]*65536 + (raw[:,3]&65535)
    rivals = traffic[:,:,0]*65536 + (traffic[:,:,1]&65535)
    rows = np.empty((657,20,3), dtype='int64')
    rows[:,0] = np.stack((z-z[0],raw[:,0],raw[:,8]),axis=1)
    rows[:,1:,0] = rivals-z[0]
    rows[:,1:,1:] = traffic[:,:,2:4]
    expected = np.loadtxt(f'mesures/italie-{turn}.csv',dtype='int64',delimiter=',')
    np.testing.assert_array_equal(np.c_[np.arange(657),rows.reshape(657,-1)],expected)
    print(turn, 'PUAE OK')
