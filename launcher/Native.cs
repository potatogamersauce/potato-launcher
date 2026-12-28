// Potato - the parts of Windows, the NVIDIA driver and controllers that Potato talks to.
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;

static class Native
{
    // ---- starting the engine -------------------------------------------------
    /// The engine gets the log file itself as its output, so the game never waits on Potato.
    public static IntPtr Start(string exe, string cmd, string cwd, Dictionary<string, string> env, string log, out int pid)
    {
        var sa = new SECURITY_ATTRIBUTES { nLength = Marshal.SizeOf(typeof(SECURITY_ATTRIBUTES)), bInheritHandle = 1 };
        IntPtr file = CreateFile(log, 0x40000000, 3, ref sa, 2, 0x80, IntPtr.Zero);
        if (file == new IntPtr(-1)) throw new Win32Exception();
        IntPtr nul = CreateFile("NUL", 0x80000000, 3, ref sa, 3, 0, IntPtr.Zero);
        var block = new StringBuilder();
        foreach (var k in env.Keys.OrderBy(k => k, StringComparer.OrdinalIgnoreCase)) block.Append(k).Append('=').Append(env[k]).Append('\0');
        block.Append('\0');
        IntPtr envp = Marshal.StringToHGlobalUni(block.ToString());
        var si = new STARTUPINFO { dwFlags = 0x100, hStdInput = nul, hStdOutput = file, hStdError = file };
        si.cb = Marshal.SizeOf(typeof(STARTUPINFO)); PROCESS_INFORMATION pi;
        bool ok = CreateProcess(exe, new StringBuilder(cmd), IntPtr.Zero, IntPtr.Zero, true, 0x08000400, envp, cwd, ref si, out pi);
        int err = Marshal.GetLastWin32Error();
        Marshal.FreeHGlobal(envp); CloseHandle(file); CloseHandle(nul);
        if (!ok) throw new Win32Exception(err);
        CloseHandle(pi.hThread); pid = pi.dwProcessId; return pi.hProcess;
    }
    public static uint Wait(IntPtr h) { WaitForSingleObject(h, 0xFFFFFFFF); uint c; GetExitCodeProcess(h, out c); CloseHandle(h); return c; }

    [StructLayout(LayoutKind.Sequential)] struct SECURITY_ATTRIBUTES { public int nLength; public IntPtr lpSecurityDescriptor; public int bInheritHandle; }
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct STARTUPINFO
    {
        public int cb; public string lpReserved, lpDesktop, lpTitle; public int dwX, dwY, dwXSize, dwYSize, dwXCountChars, dwYCountChars, dwFillAttribute, dwFlags;
        public short wShowWindow, cbReserved2; public IntPtr lpReserved2, hStdInput, hStdOutput, hStdError;
    }
    [StructLayout(LayoutKind.Sequential)] struct PROCESS_INFORMATION { public IntPtr hProcess, hThread; public int dwProcessId, dwThreadId; }
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    static extern bool CreateProcess(string app, StringBuilder cmd, IntPtr pa, IntPtr ta, bool inherit, uint flags, IntPtr env, string cwd, ref STARTUPINFO si, out PROCESS_INFORMATION pi);
    [DllImport("kernel32.dll", SetLastError = true, CharSet = CharSet.Unicode)]
    static extern IntPtr CreateFile(string name, uint access, uint share, ref SECURITY_ATTRIBUTES sa, uint disp, uint flags, IntPtr template);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern uint WaitForSingleObject(IntPtr h, uint ms);
    [DllImport("kernel32.dll")] static extern bool GetExitCodeProcess(IntPtr h, out uint code);

    // ---- windows and keys ----------------------------------------------------
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr h);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int how);
    [DllImport("user32.dll")] static extern IntPtr MonitorFromWindow(IntPtr h, uint nearest);
    [DllImport("user32.dll")] static extern bool GetMonitorInfo(IntPtr m, ref MONITOR i);
    [StructLayout(LayoutKind.Sequential)] struct MONITOR { public int Size; public RECT All, Work; public uint Flags; }
    /// A window without the system's frame would cover the taskbar when maximized: it gets the free area of its monitor.
    /// An answer to WM_GETMINMAXINFO, with the size of a maximized window at 8 and its place at 16.
    public static IntPtr KeepOffTaskbar(IntPtr h, int msg, IntPtr w, IntPtr l, ref bool handled)
    {
        if (msg != 0x24) return IntPtr.Zero;
        var m = new MONITOR { Size = Marshal.SizeOf(typeof(MONITOR)) }; if (!GetMonitorInfo(MonitorFromWindow(h, 2), ref m)) return IntPtr.Zero;
        int width = m.Work.Right - m.Work.Left, height = m.Work.Bottom - m.Work.Top;
        if (height == m.All.Bottom - m.All.Top && width == m.All.Right - m.All.Left) height--; // a taskbar that hides itself still comes up
        Marshal.WriteInt32(l, 16, m.Work.Left - m.All.Left); Marshal.WriteInt32(l, 20, m.Work.Top - m.All.Top);
        Marshal.WriteInt32(l, 8, width); Marshal.WriteInt32(l, 12, height); return IntPtr.Zero;
    }
    [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] public static extern bool RegisterHotKey(IntPtr h, int id, uint mods, uint vk);
    [DllImport("user32.dll")] public static extern bool UnregisterHotKey(IntPtr h, int id);
    [DllImport("user32.dll")] public static extern short GetAsyncKeyState(int vk);
    [DllImport("user32.dll")] public static extern int GetWindowLong(IntPtr h, int i);
    [DllImport("user32.dll")] public static extern int SetWindowLong(IntPtr h, int i, int v);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out int pid);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr h);
    [DllImport("user32.dll")] static extern bool EnumWindows(EnumProc f, IntPtr l);
    delegate bool EnumProc(IntPtr h, IntPtr l);
    [DllImport("user32.dll")] static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] static extern uint MapVirtualKey(uint code, uint type);
    [DllImport("user32.dll")] static extern void mouse_event(uint flags, int dx, int dy, uint data, UIntPtr extra);
    /// Puts a window in front. Windows only allows that to the program that had the last input, so a mouse move of nothing comes first.
    public static bool ToFront(IntPtr h) { if (GetForegroundWindow() == h) return true; mouse_event(1, 0, 0, 0, UIntPtr.Zero); SetForegroundWindow(h); return GetForegroundWindow() == h; }

    public static IntPtr MainWindow(int pid)
    {
        IntPtr best = IntPtr.Zero; long area = 0;
        EnumWindows((h, l) =>
        {
            int p; GetWindowThreadProcessId(h, out p); RECT r;
            if (p == pid && IsWindowVisible(h) && GetWindowRect(h, out r)) { long a = (long)(r.Right - r.Left) * (r.Bottom - r.Top); if (a > area || best == IntPtr.Zero) { area = a; best = h; } }
            return true;
        }, IntPtr.Zero);
        return best;
    }
    public static void Tap(byte vk)
    {
        byte scan = (byte)MapVirtualKey(vk, 0); keybd_event(vk, scan, 0, UIntPtr.Zero); System.Threading.Thread.Sleep(60); keybd_event(vk, scan, 2, UIntPtr.Zero);
    }

    // ---- controller ----------------------------------------------------------
    [StructLayout(LayoutKind.Sequential)] struct XSTATE { public uint packet; public ushort buttons; public byte lt, rt; public short lx, ly, rx, ry; }
    [DllImport("xinput1_4.dll")] static extern uint XInputGetState(uint i, out XSTATE s);
    static int pad = -1, skip;
    public const ushort Up = 1, Down = 2, View = 0x20, RB = 0x200, A = 0x1000, B = 0x2000;
    /// Buttons of the first connected controller. An empty port is slow to ask, so it is only asked now and then.
    public static ushort Pad()
    {
        XSTATE s;
        try
        {
            if (pad >= 0) { if (XInputGetState((uint)pad, out s) == 0) return (ushort)(s.buttons | (s.ly > 20000 ? Up : 0) | (s.ly < -20000 ? Down : 0)); pad = -1; }
            if (skip-- > 0) return 0; skip = 40;
            for (int i = 0; i < 4; i++) if (XInputGetState((uint)i, out s) == 0) { pad = i; break; }
        }
        catch (DllNotFoundException) { skip = int.MaxValue; }
        return 0;
    }

    // ---- NVIDIA card ---------------------------------------------------------
    [DllImport("nvml.dll")] static extern int nvmlInit_v2();
    [DllImport("nvml.dll")] static extern int nvmlDeviceGetHandleByIndex_v2(uint i, out IntPtr d);
    [DllImport("nvml.dll")] static extern int nvmlDeviceGetTemperature(IntPtr d, int sensor, out uint c);
    [DllImport("nvml.dll")] static extern int nvmlDeviceGetClockInfo(IntPtr d, int type, out uint mhz);
    [DllImport("nvml.dll")] static extern int nvmlDeviceGetMemoryInfo(IntPtr d, out MEM m);
    [DllImport("nvml.dll")] static extern int nvmlDeviceGetName(IntPtr d, StringBuilder name, uint len);
    [DllImport("nvml.dll")] static extern int nvmlDeviceGetCurrentClocksThrottleReasons(IntPtr d, out ulong why);
    [DllImport("nvml.dll")] static extern int nvmlSystemGetDriverVersion(StringBuilder v, uint len);
    [StructLayout(LayoutKind.Sequential)] struct MEM { public ulong total, free, used; }
    static IntPtr card; static bool tried;
    static bool Card() { if (!tried) { tried = true; try { if (nvmlInit_v2() == 0) nvmlDeviceGetHandleByIndex_v2(0, out card); } catch { } } return card != IntPtr.Zero; }
    public class CardState { public uint Heat, Clock; public double UsedGb, TotalGb; public bool Slowed; public string Name, Driver; }
    public static CardState ReadCard()
    {
        if (!Card()) return null; var s = new CardState(); MEM m; ulong why;
        nvmlDeviceGetTemperature(card, 0, out s.Heat); nvmlDeviceGetClockInfo(card, 0, out s.Clock);
        if (nvmlDeviceGetMemoryInfo(card, out m) == 0) { s.UsedGb = m.used / 1073741824.0; s.TotalGb = m.total / 1073741824.0; }
        if (nvmlDeviceGetCurrentClocksThrottleReasons(card, out why) == 0) s.Slowed = (why & 0x68) != 0; // hardware or software heat limit
        var n = new StringBuilder(96); if (nvmlDeviceGetName(card, n, 96) == 0) s.Name = n.ToString();
        var v = new StringBuilder(80); if (nvmlSystemGetDriverVersion(v, 80) == 0) s.Driver = v.ToString();
        return s;
    }

    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    class MEMORYSTATUSEX { public uint len = 64, load; public ulong totalPhys, availPhys, totalPage, availPage, totalVirt, availVirt, ext; }
    [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx([In, Out] MEMORYSTATUSEX m);
    public static double FreeRam() { var m = new MEMORYSTATUSEX(); GlobalMemoryStatusEx(m); return m.availPhys / 1073741824.0; }

    // ---- 60 Hz while playing ---------------------------------------------------
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct DEVMODE { [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string name; public ushort spec, driver, size, extra; public uint fields; public int x, y; public uint orient, fixedOut; public short color, duplex, yres, tt, collate; [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 32)] public string form; public ushort log; public uint bits, width, height, flags, hz, a, b, c, d, e, f, g, h; }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool EnumDisplaySettingsW(string dev, int mode, ref DEVMODE m);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int ChangeDisplaySettingsExW(string dev, ref DEVMODE m, IntPtr w, uint flags, IntPtr p);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "ChangeDisplaySettingsExW")] static extern int ResetDisplay(string dev, IntPtr m, IntPtr w, uint flags, IntPtr p);
    /// How many lines the main screen shows; 0 when Windows does not say. On an upright screen the shorter side.
    public static void ScreenSize(out int w, out int h) { var m = new DEVMODE(); m.size = (ushort)Marshal.SizeOf(typeof(DEVMODE)); w = h = 0; if (EnumDisplaySettingsW(null, -1, ref m)) { w = (int)Math.Max(m.width, m.height); h = (int)Math.Min(m.width, m.height); } }
    public static int ScreenRate() { var m = new DEVMODE(); m.size = (ushort)Marshal.SizeOf(typeof(DEVMODE)); return EnumDisplaySettingsW(null, -1, ref m) ? (int)m.hz : 60; }
    public static int ScreenHeight()
    {
        var m = new DEVMODE(); m.size = (ushort)Marshal.SizeOf(typeof(DEVMODE)); return EnumDisplaySettingsW(null, -1, ref m) ? (int)Math.Min(m.width, m.height) : 0;
    }
    /// A temporary change of the main screen: Windows also undoes it by itself when Potato ends. 0 goes back.
    public static bool Refresh(uint hz)
    {
        if (hz == 0) return ResetDisplay(null, IntPtr.Zero, IntPtr.Zero, 0, IntPtr.Zero) == 0;
        var m = new DEVMODE(); m.size = (ushort)Marshal.SizeOf(typeof(DEVMODE)); if (!EnumDisplaySettingsW(null, -1, ref m) || m.hz <= hz) return false;
        m.hz = hz; m.fields = 0x400000; return ChangeDisplaySettingsExW(null, ref m, IntPtr.Zero, 4, IntPtr.Zero) == 0;
    }
    public static void Memory(out double ramGb, out double pageGb) { var m = new MEMORYSTATUSEX(); GlobalMemoryStatusEx(m); ramGb = m.totalPhys / 1073741824.0; pageGb = (m.totalPage - (double)m.totalPhys) / 1073741824.0; }
}
