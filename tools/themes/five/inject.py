"""Runs one of our CPU picture programs and gives it another theme before its first frame:
the installed tokens, palette and egui visuals are overwritten in the program's memory."""
import ctypes as C, ctypes.wintypes as W, struct, sys, os, json, time, subprocess
from toks import *
k=C.WinDLL('kernel32',use_last_error=True); nt=C.WinDLL('ntdll')
class SI(C.Structure): _fields_=[('cb',W.DWORD),('a',W.LPWSTR),('b',W.LPWSTR),('c',W.LPWSTR)]+[(f'd{i}',W.DWORD) for i in range(8)]+[('w',W.WORD),('w2',W.WORD),('l',C.c_void_p),('i',W.HANDLE),('o',W.HANDLE),('e',W.HANDLE)]
class PI(C.Structure): _fields_=[('hp',W.HANDLE),('ht',W.HANDLE),('pid',W.DWORD),('tid',W.DWORD)]
class MBI(C.Structure): _fields_=[('base',C.c_ulonglong),('ab',C.c_ulonglong),('ap',W.DWORD),('pt',W.WORD),('size',C.c_ulonglong),('state',W.DWORD),('prot',W.DWORD),('type',W.DWORD)]
for f in ('ReadProcessMemory','WriteProcessMemory'): getattr(k,f).argtypes=[W.HANDLE,C.c_ulonglong,C.c_void_p,C.c_size_t,C.POINTER(C.c_size_t)]
k.VirtualQueryEx.argtypes=[W.HANDLE,C.c_ulonglong,C.POINTER(MBI),C.c_size_t]; k.VirtualQueryEx.restype=C.c_size_t
def rd(h,a,n):
    b=C.create_string_buffer(n); g=C.c_size_t()
    return b.raw[:g.value] if k.ReadProcessMemory(h,a,b,n,C.byref(g)) else b''
def wr(h,a,d):
    g=C.c_size_t(); old=W.DWORD()
    if not k.WriteProcessMemory(h,a,d,len(d),C.byref(g)):
        k.VirtualProtectEx.argtypes=[W.HANDLE,C.c_ulonglong,C.c_size_t,W.DWORD,C.POINTER(W.DWORD)]
        k.VirtualProtectEx(h,a,len(d),0x40,C.byref(old)); assert k.WriteProcessMemory(h,a,d,len(d),C.byref(g)),C.get_last_error()
def regions(h,writable=True):
    a=0; m=MBI()
    while k.VirtualQueryEx(h,a,C.byref(m),C.sizeof(m)):
        if m.state==0x1000 and (m.prot&0xff) in ((4,8,0x40,0x80) if writable else (2,4,8,0x20,0x40)) and not m.prot&0x100: yield m.base,m.size
        a=m.base+m.size
        if a>=0x7fffffff0000: break
def launch(exe,args,env,cwd):
    cmd=subprocess.list2cmdline([exe]+args); si=SI(); si.cb=C.sizeof(SI); pi=PI()
    e=C.create_unicode_buffer(''.join(f'{a}={b}\0' for a,b in sorted(env.items()))+'\0')
    assert k.CreateProcessW(exe,C.create_unicode_buffer(cmd),None,None,True,0x4|0x400|0x4000,e,cwd,C.byref(si),C.byref(pi)),C.get_last_error()
    class PBI(C.Structure): _fields_=[('x',C.c_void_p),('peb',C.c_ulonglong),('r',C.c_void_p*4)]
    p=PBI(); nt.NtQueryInformationProcess(W.HANDLE(pi.hp),0,C.byref(p),C.sizeof(p),None)
    return pi,struct.unpack('<Q',rd(pi.hp,p.peb+0x10,8))[0]
def raw(T): return b''.join(premul(T[f]) for f in FIELDS)
PAL=['ink','panel','panel_raised','grid','grid_strong','grid_bar','text','text_dim','brand','brand_bright','focus','shadow','selection','danger','led','key_black','key_white','row_black','row_white','meter_low','meter_high','meter_clip']
def pal(T): return b''.join(premul(T[f]) for f in PAL)
