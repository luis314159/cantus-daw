# A black box for an audio interface that stops (2026-12-14, the owner's Behringer UMC404HD):
# every few seconds, opens the device through Windows' own API (winmm, which shares nothing
# with Cantus or cpal), records or plays a quarter of a second, and writes one line: the time,
# and whether the input and the output moved. Run it beside Cantus; when Cantus says *Not
# responding*, the line at that second says whether Windows lost the device too (the driver
# or USB) or still has it (Cantus's own way of opening it). Cantus's log has the same clock.
#
#   pwsh -NoProfile -File tools/audio/device_watch.ps1 -Match 'BEHRINGER' -Log watch.log
#   pwsh -NoProfile -File tools/audio/device_watch.ps1 -Match 'UMC' -Every 15 -Hours 3
param(
    [string]$Match = 'BEHRINGER',
    [int]$Every = 15,
    [double]$Hours = 3,
    [string]$Log = 'device_watch.log'
)
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Threading;
public static class DeviceWatch {
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Auto)]
  public struct ICAPS { public ushort mid, pid; public uint ver; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string name; public uint formats; public ushort ch, res; }
  [StructLayout(LayoutKind.Sequential, CharSet=CharSet.Auto)]
  public struct OCAPS { public ushort mid, pid; public uint ver; [MarshalAs(UnmanagedType.ByValTStr, SizeConst=32)] public string name; public uint formats; public ushort ch, res; public uint support; }
  [StructLayout(LayoutKind.Sequential)]
  public struct FMT { public ushort tag, ch; public uint rate, bytes; public ushort align, bits, size; }
  [StructLayout(LayoutKind.Sequential)]
  public struct HDR { public IntPtr data; public uint len, rec; public IntPtr user; public uint flags, loops; public IntPtr next, res; }
  [DllImport("winmm.dll")] public static extern uint waveInGetNumDevs();
  [DllImport("winmm.dll", CharSet=CharSet.Auto)] public static extern uint waveInGetDevCaps(UIntPtr id, ref ICAPS c, uint sz);
  [DllImport("winmm.dll")] public static extern uint waveOutGetNumDevs();
  [DllImport("winmm.dll", CharSet=CharSet.Auto)] public static extern uint waveOutGetDevCaps(UIntPtr id, ref OCAPS c, uint sz);
  [DllImport("winmm.dll")] static extern uint waveInOpen(out IntPtr h, uint id, ref FMT f, IntPtr cb, IntPtr inst, uint fl);
  [DllImport("winmm.dll")] static extern uint waveInPrepareHeader(IntPtr h, IntPtr hdr, uint sz);
  [DllImport("winmm.dll")] static extern uint waveInUnprepareHeader(IntPtr h, IntPtr hdr, uint sz);
  [DllImport("winmm.dll")] static extern uint waveInAddBuffer(IntPtr h, IntPtr hdr, uint sz);
  [DllImport("winmm.dll")] static extern uint waveInStart(IntPtr h);
  [DllImport("winmm.dll")] static extern uint waveInReset(IntPtr h);
  [DllImport("winmm.dll")] static extern uint waveInClose(IntPtr h);
  [DllImport("winmm.dll")] static extern uint waveOutOpen(out IntPtr h, uint id, ref FMT f, IntPtr cb, IntPtr inst, uint fl);
  [DllImport("winmm.dll")] static extern uint waveOutPrepareHeader(IntPtr h, IntPtr hdr, uint sz);
  [DllImport("winmm.dll")] static extern uint waveOutUnprepareHeader(IntPtr h, IntPtr hdr, uint sz);
  [DllImport("winmm.dll")] static extern uint waveOutWrite(IntPtr h, IntPtr hdr, uint sz);
  [DllImport("winmm.dll")] static extern uint waveOutReset(IntPtr h);
  [DllImport("winmm.dll")] static extern uint waveOutClose(IntPtr h);
  static FMT Fmt(ushort ch) { var f = new FMT(); f.tag=1; f.ch=ch; f.rate=48000; f.bits=16; f.align=(ushort)(ch*2); f.bytes=48000u*f.align; return f; }
  static IntPtr Hdr(int bytes) {
    var hp = Marshal.AllocHGlobal(Marshal.SizeOf(typeof(HDR)));
    var h = new HDR(); h.data = Marshal.AllocHGlobal(bytes); h.len=(uint)bytes;
    for (int i=0;i<bytes;i++) Marshal.WriteByte(h.data,i,0);
    Marshal.StructureToPtr(h, hp, false); return hp;
  }
  static void Free(IntPtr hp) { var h=(HDR)Marshal.PtrToStructure(hp, typeof(HDR)); Marshal.FreeHGlobal(h.data); Marshal.FreeHGlobal(hp); }
  static uint Flags(IntPtr hp) { return ((HDR)Marshal.PtrToStructure(hp, typeof(HDR))).flags; }
  // A quarter of a second in, waited for up to a second: "ok" when it filled, else why.
  public static string In(uint id) {
    IntPtr w; var f = Fmt(1); int sz = Marshal.SizeOf(typeof(HDR));
    uint r = waveInOpen(out w, id, ref f, IntPtr.Zero, IntPtr.Zero, 0);
    if (r != 0) return "open-error-" + r;
    var hp = Hdr(12000 * f.align);
    waveInPrepareHeader(w, hp, (uint)sz); waveInAddBuffer(w, hp, (uint)sz); waveInStart(w);
    var t0 = DateTime.UtcNow; while ((Flags(hp) & 1) == 0 && (DateTime.UtcNow - t0).TotalMilliseconds < 1000) Thread.Sleep(10);
    bool done = (Flags(hp) & 1) != 0; int ms = (int)(DateTime.UtcNow - t0).TotalMilliseconds;
    waveInReset(w); waveInUnprepareHeader(w, hp, (uint)sz); waveInClose(w); Free(hp);
    return done ? "ok-" + ms + "ms" : "STUCK";
  }
  public static string Out(uint id) {
    IntPtr w; var f = Fmt(2); int sz = Marshal.SizeOf(typeof(HDR));
    uint r = waveOutOpen(out w, id, ref f, IntPtr.Zero, IntPtr.Zero, 0);
    if (r != 0) return "open-error-" + r;
    var hp = Hdr(12000 * f.align); // silence
    waveOutPrepareHeader(w, hp, (uint)sz); waveOutWrite(w, hp, (uint)sz);
    var t0 = DateTime.UtcNow; while ((Flags(hp) & 1) == 0 && (DateTime.UtcNow - t0).TotalMilliseconds < 1000) Thread.Sleep(10);
    bool done = (Flags(hp) & 1) != 0; int ms = (int)(DateTime.UtcNow - t0).TotalMilliseconds;
    waveOutReset(w); waveOutUnprepareHeader(w, hp, (uint)sz); waveOutClose(w); Free(hp);
    return done ? "ok-" + ms + "ms" : "STUCK";
  }
}
"@
function Find-Device([bool]$isInput) {
    $n = if ($isInput) { [DeviceWatch]::waveInGetNumDevs() } else { [DeviceWatch]::waveOutGetNumDevs() }
    for ($i = 0; $i -lt $n; $i++) {
        if ($isInput) { $c = New-Object DeviceWatch+ICAPS; [void][DeviceWatch]::waveInGetDevCaps([UIntPtr][uint32]$i, [ref]$c, [Runtime.InteropServices.Marshal]::SizeOf($c)) }
        else { $c = New-Object DeviceWatch+OCAPS; [void][DeviceWatch]::waveOutGetDevCaps([UIntPtr][uint32]$i, [ref]$c, [Runtime.InteropServices.Marshal]::SizeOf($c)) }
        # The first match: on a multi-channel interface, its first pair.
        if ($c.name -match $Match) { return @{ id = [uint32]$i; name = $c.name } }
    }
    return $null
}
$end = (Get-Date).AddHours($Hours)
"# device_watch: '$Match' every $Every s until $($end.ToUniversalTime().ToString('s'))Z; times in UTC like Cantus's log" | Add-Content $Log
while ((Get-Date) -lt $end) {
    $t = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
    $i = Find-Device $true; $o = Find-Device $false
    $in = if ($i) { [DeviceWatch]::In($i.id) } else { 'ABSENT' }
    $out = if ($o) { [DeviceWatch]::Out($o.id) } else { 'ABSENT' }
    "$t in=$in out=$out" | Add-Content $Log
    Start-Sleep -Seconds $Every
}
