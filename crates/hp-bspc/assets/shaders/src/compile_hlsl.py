import ctypes, sys
from ctypes import c_void_p, c_char_p, c_size_t, c_uint, POINTER, byref
d = ctypes.WinDLL('d3dcompiler_47.dll')
class Blob(ctypes.Structure): pass
src = open(sys.argv[1], 'rb').read()
code = c_void_p(); err = c_void_p()
D3DCompile = d.D3DCompile
D3DCompile.argtypes = [c_char_p, c_size_t, c_char_p, c_void_p, c_void_p, c_char_p, c_char_p, c_uint, c_uint, POINTER(c_void_p), POINTER(c_void_p)]
hr = D3DCompile(src, len(src), sys.argv[1].encode(), None, None, b'main', sys.argv[2].encode(), 1 << 15, 0, byref(code), byref(err))
def blob(p):
    vt = ctypes.cast(ctypes.cast(p, POINTER(c_void_p))[0], POINTER(c_void_p))
    ptr = ctypes.WINFUNCTYPE(c_void_p, c_void_p)(vt[3])(p)
    n = ctypes.WINFUNCTYPE(c_size_t, c_void_p)(vt[4])(p)
    return ctypes.string_at(ptr, n)
if err.value: print(blob(err).decode(errors='replace'))
if hr != 0: print('hr', hex(hr & 0xffffffff)); sys.exit(1)
out = blob(code)
open(sys.argv[3], 'wb').write(out)
dis = c_void_p()
d.D3DDisassemble.argtypes = [c_void_p, c_size_t, c_uint, c_char_p, POINTER(c_void_p)]
d.D3DDisassemble(out, len(out), 0, None, byref(dis))
t = blob(dis).decode(errors='replace')
print('\n'.join(l for l in t.splitlines() if 'approximately' in l or l.strip().startswith('ps_') or 'texld' in l))
