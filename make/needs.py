"""Which functions of Windows does a .dll need, and are they there? (comctl32 is looked up in its version 6)"""
import ctypes, glob, pefile, sys
k = ctypes.WinDLL('kernel32', use_last_error=True); k.LoadLibraryW.restype = k.GetProcAddress.restype = ctypes.c_void_p; k.LoadLibraryW.argtypes = [ctypes.c_wchar_p]; k.GetProcAddress.argtypes = [ctypes.c_void_p, ctypes.c_void_p]
p = pefile.PE(sys.argv[1], fast_load=True); p.parse_data_directories([1]); bad = n = 0
for d in p.DIRECTORY_ENTRY_IMPORT:
    name = d.dll.decode(); path = name
    if name.lower() == 'comctl32.dll': path = sorted(glob.glob(r'C:\Windows\WinSxS\amd64_microsoft.windows.common-controls_*_6.0.*\comctl32.dll'))[-1]
    h = k.LoadLibraryW(path)
    if not h: print('NOT THERE:', name, ctypes.get_last_error()); bad += 1; continue
    for i in d.imports:
        n += 1; b = i.name + b'\0' if i.name else None; q = ctypes.create_string_buffer(b) if b else None
        if not k.GetProcAddress(h, ctypes.addressof(q) if q else i.ordinal): print('NOT THERE:', name, i.name or i.ordinal); bad += 1
print(n, 'functions,', bad, 'missing'); sys.exit(bool(bad))
