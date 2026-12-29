using System.Runtime.InteropServices;
// Potato - starting the game and preparing shaders.
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;

/// Starts the game in one mode with Potato's options and waits for it.
class Runner
{
    /// The game's own menu writes this file when Restart was chosen there.
    static string AgainFile { get { return Path.Combine(App.LogsDir, "restart.txt"); } }
    public bool Again;
    /// One start without mods, asked for after a crash; the setting stays as it is.
    public static bool NoMods;
    /// One session without extra frames, after a driver reset: less work and memory for the card. The settings stay as they are.
    public static bool Calm;
    public bool DriverReset;
    /// The crash may be a mod's doing: a start without them tells.
    public bool ModsSuspected;
    public string Mode, LogPath; public LogReader Live; public DateTime Began; public int ProcessId; public uint ExitCode;
    public event Action<Runner, string> Ended; // text is set when something went wrong

    /// Everything that has to be right before a start. Returns the problem, or null.
    public static string Problem(string mode)
    {
        if (!File.Exists(App.GameExe)) return "The game was not found in:\n" + App.Shown(App.GameDir) + "\n\nChoose the game folder in Setup.";
        var gone = GameFiles.Missing(true); if (gone.Count > 0) return "The game folder is not complete. Missing: " + GameFiles.List(gone) + ".\n\nCopy the game again in full.";
        var card = Hardware.Best(); if (card != null && card.Asked && !card.MeshShaders) return "The game cannot run on the " + card.Name + ": it lacks mesh shaders, or its driver is too old to offer them. It needs a GTX 16, RTX, RX 6000 or Arc card or newer. If yours is one of these, update its driver.";
        string home = App.RunDir(mode);
        foreach (var need in new[] { App.EngineExe(mode), Path.Combine(home, @"D3D12\D3D12Core.dll"), App.ShaderDir(mode) })
            if (!File.Exists(need) && !Directory.Exists(need)) return "A Potato file is missing:\n" + need;
        string busy = App.Busy(); if (busy == "game") return "The game is already running. Close it first.";
        if (busy == "shaders") return "Another launcher is compiling shaders. Wait until it is done, because both would slow each other down.";
        return null;
    }
    public static long FreeGb(string mode) { try { return new DriveInfo(Path.GetPathRoot(App.CacheDir(mode))).AvailableFreeSpace >> 30; } catch { return 999; } }

    public static string Command(string mode)
    {
        string budget = App.Get("fast", "stream_budget", ""); int mb;
        var cmd = new StringBuilder("\"" + App.EngineExe(mode) + "\" run \"" + App.GameExe + "\" --execute --console " + App.Console);
        if (int.TryParse(budget, out mb)) cmd.Append(" --stream-budget ").Append(mb);
        if (int.TryParse(App.Get("game", "card_limit", ""), out mb)) cmd.Append(" --card-budget ").Append(mb);
        if (App.Get("game", "skip_intro", "1") == "1") cmd.Append(" -- -skipToIIS");
        return cmd.ToString();
    }

    public static Dictionary<string, string> Options(string mode)
    {
        var env = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        foreach (DictionaryEntry e in Environment.GetEnvironmentVariables())
        {
            string k = (string)e.Key; // options left over from another program must not leak in
            if (!Regex.IsMatch(k, "^LARP_", RegexOptions.IgnoreCase)) env[k] = (string)e.Value;
        }
        string home = App.EngineDir(mode);
        env["LARP_GAME_DIR"] = App.GameDir; env["LARP_DATA_DIR"] = App.DataDir; env["LARP_CACHE_DIR"] = App.CacheDir(mode);
        env["LARP_SHADER_REPLACE"] = App.ShaderDir(mode);
        env["LARP_DLSS_PATH"] = Path.Combine(home, "dlss"); env["LARP_XESS_PATH"] = Path.Combine(home, "xess");
        if (Directory.Exists(Path.Combine(home, "fsr"))) env["LARP_FSR_PATH"] = Path.Combine(home, "fsr");
        if (Directory.Exists(Path.Combine(home, "streamline"))) env["LARP_STREAMLINE_DIR"] = Path.Combine(home, "streamline");
        if (File.Exists(Path.Combine(home, "SDL3.dll"))) env["LARP_SDL_PATH"] = home;

        string mods = App.Get("potato", "mods_folder", "");
        if (mods == "" || NoMods) env["LARP_NO_MODS"] = "1"; else env["LARP_MODS_DIR"] = App.Full(mods);
        var owned = App.AddOns.Where(a => App.Get("potato", a.Key, "1") == "1").Select(a => a.Value).ToArray(); if (owned.Length > 0) env["LARP_OWNED"] = string.Join(",", owned);
        string keys = App.KeysFile(mode); if (File.Exists(keys)) env["LARP_CONTROLS_INI"] = keys;
        if (Hardware.Chosen != "") env["LARP_CARD"] = Hardware.Chosen; // the card the player picked on the Play page
        if (App.NoRays(mode)) env["LARP_RT_OFF"] = "1"; // SoftwareRTMode
        // Below this many frames a second far and small things are thinned until the scene is light again.
        string floor = App.Get("game", "keep_fps", "auto"); env["LARP_FLOOR_FPS"] = floor != "auto" ? floor : mode == "high" ? "22" : mode == "ultra" ? "28" : mode == "fastest" ? "24" : mode == "performance" ? "20" : "18";
        string own = GameSettings.Own(); if (own != "") env["LARP_OWN_CHOICES"] = own; // the player's own values stay as they are
        if (Radeon.Safe) { env["LARP_NO_LIVE_QUADS"] = "1"; env["LARP_LOOP_REPORT"] = "0"; } // the second keeps these shaders apart from the others
        if (FaultRecorder.Left > 0) env["LARP_D3D12_DRED"] = "1";
        env["LARP_FAULT_ADDRESS"] = "1"; env["LARP_RESTART_FILE"] = AgainFile; env["LARP_ONLY_DRAWN"] = "1";

        // XeSS frame generation is chosen before the engine reads settings.ini. Off Intel's cards it makes only 2x: from 3x on the engine's own generator (MVFG) does it.
        var ini = IniFile.Load(GameSettings.FilePath, false); string fg = Calm ? "off" : ini.Get(null, "frame_generation") ?? "off"; if (Calm) env["LARP_XESS_FG"] = "off";
        if (ini.Get(null, "frame_generator") == "xess" && fg != "off") env["LARP_XESS_FG"] = fg == "2x" || (Hardware.Best() != null && Hardware.Best().Intel) ? fg.TrimEnd('x') : "off";
        // Without Reflex the driver's own low latency mode holds back each picture XeSS presents, and the card waits.
        env["LARP_REFLEX_WITH_XEFG"] = "1";
        foreach (var kv in App.Config.Items("fast").Concat(App.Config.Items(mode)))
            if (Regex.IsMatch(kv.Key, "^(LARP|MIMALLOC)_")) { if (kv.Value == "") env.Remove(kv.Key); else env[kv.Key] = kv.Value; }
        env.Remove("LARP_ANR");
        if (Parts.AnrOn && !Parts.AnrMissing && fg != "off") { env["LARP_OPTISCALER"] = "1"; env["LARP_OPTISCALER_PATH"] = Parts.AnrDir; env["LARP_FRAME_GENERATOR"] = "dlss"; env["LARP_ANR_ANSWERS"] = "1"; env["LARP_XESS_FG"] = "off"; env.Remove("LARP_STREAMLINE_DIR"); } // ANR answers the game's DLSS frame generation
        if (Calm) { env["LARP_FRAME_GENERATION"] = "off"; env["LARP_XESS_FG"] = "off"; }
        env.Remove("LARP_TWINS_LOW"); // a setting until 5.0.4: it halved the frame rate on 4 GB cards once the map had been open
        return env;
    }

    public void Start(string mode, bool backup)
    {
        Mode = mode; Directory.CreateDirectory(App.DataDir); Directory.CreateDirectory(App.CacheDir(mode)); Directory.CreateDirectory(App.LogsDir);
        Shaders.Seed(mode); if (backup) Saves.Backup(Saves.Keep);
        foreach (var f in Directory.GetFiles(App.LogsDir, "play-*.log").OrderByDescending(f => Path.GetFileName(f)).Skip(14).ToArray()) try { File.Delete(f); } catch { }
        LogPath = Path.Combine(App.LogsDir, "play-" + DateTime.Now.ToString("yyyyMMdd-HHmmss") + "-" + mode + ".log");
        Live = new LogReader(LogPath); Began = DateTime.UtcNow; File.Delete(AgainFile);
        App.Log("start mode=" + mode + " budget=" + App.Get("fast", "stream_budget", "auto"));
        bool slow = App.Get("game", "screen_60hz", "0") == "1" && Native.Refresh(60);
        IntPtr h = Native.Start(App.EngineExe(mode), Command(mode), App.RunDir(mode), Options(mode), LogPath, out ProcessId);
        new Thread(() =>
        {
            try { SmartBoost.Begin(ProcessId); } catch (Exception x) { App.Log("smart boost: " + x.Message); }
            ExitCode = Native.Wait(h); SmartBoost.End(); var ran = DateTime.UtcNow - Began; if (slow) Native.Refresh(0);
            App.Log("ended code=0x" + ExitCode.ToString("X8") + " after " + (int)ran.TotalSeconds + " s");
            Live.Update(); if (Live.Samples.Count(s => s.Playing) > 10 && Live.ShadersLeft < 20) Shaders.Mark(mode);
            try { if (File.Exists(AgainFile)) { Again = true; File.Delete(AgainFile); App.Log("restart asked in the game's menu"); } } catch (IOException) { }
            string known = null, wrong = ExitCode == 0 || Killed || Again ? null : ran.TotalSeconds < 120
                ? "The game closed while it was starting (code 0x" + ExitCode.ToString("X8") + ")." : "The game stopped by itself (code 0x" + ExitCode.ToString("X8") + "). Your last autosave is kept.";
            if (wrong != null && (ExitCode >= 0xC0000000 || ExitCode == Stopped) && ExitCode != uint.MaxValue)
            {
                bool mods = !NoMods && App.Get("potato", "mods_folder", "") != ""; string mod = null, where = FaultIn(ProcessId, Began), own = LastFault(LogPath, ExitCode, out mod); where = where ?? own; known = where;
                App.Log("stopped in " + (where ?? "an unknown file (no record)") + (mod == null ? "" : ", mod " + mod) + ", mods " + (mods ? "on" : "off"));
                if (where != null) wrong += " It happened in " + where + (where.StartsWith("nvwgf2um", StringComparison.OrdinalIgnoreCase) ? ", which is NVIDIA's driver." : ".");
                if (ExitCode == Stopped) wrong += " The game stopped itself because something in it was not as it expects.";
                bool shortOf = ExitCode == Stopped && mod == null && RefusedLately(LogPath);
                if (shortOf) wrong += " Shortly before, it had run out of its memory for streaming. A higher \"Memory for streaming\" in Settings can help.";
                ModsSuspected = mods && !shortOf && (mod != null || ExitCode == Stopped);
                if (ModsSuspected) wrong += mod != null ? " The mod " + mod + " was part of it." : " Mods that change the game while it runs can cause this.";
            }
            if (wrong != null) { string why = Reasons.Of(ExitCode, known, LogPath); if (why != null) { wrong += " " + why; ModsSuspected = false; App.Log("reason: " + why); } if (Radeon.Crashed(ExitCode)) wrong += " Potato has now turned on its safer shaders for Radeon cards. They are prepared once, before the next start."; }
            string recorder = FaultRecorder.Ended(ExitCode, FaultRecorder.Left > 0); if (wrong != null && recorder != null) wrong += recorder;
            NoMods = false; Calm = false; DriverReset = ExitCode >= 0x887A0005 && ExitCode <= 0x887A0007;
            var e = Ended; if (e != null) e(this, wrong);
        }) { IsBackground = true, Name = "game" }.Start();
    }
    /// The file a crash happened in, from the record Windows makes of it (Application log, event 1000), or null. The code alone
    /// does not tell a driver from a mod. The record comes a moment after the end.
    public static string FaultIn(int id, DateTime since)
    {
        string q = "*[System[Provider[@Name='Application Error'] and EventID=1000 and TimeCreated[@SystemTime>='" + since.ToString("yyyy-MM-ddTHH:mm:ss.000Z") + "']]]";
        for (int i = 0; i < 6; i++)
        {
            try
            {
                using (var r = new System.Diagnostics.Eventing.Reader.EventLogReader(new System.Diagnostics.Eventing.Reader.EventLogQuery("Application", System.Diagnostics.Eventing.Reader.PathType.LogName, q) { ReverseDirection = true }))
                    for (var x = r.ReadEvent(); x != null; x = r.ReadEvent()) using (x)
                    {
                        // 3 = the file, 7 = where in it, 8 = the process: a number, or hexadecimal text in older versions of Windows.
                        var v = x.Properties.Select(y => Convert.ToString(y.Value)).ToArray(); if (v.Length < 9) continue;
                        if (v[8] == id.ToString() && !(x.Properties[8].Value is string) || v[8].Equals("0x" + id.ToString("x"), StringComparison.OrdinalIgnoreCase)) return v[3] + " (" + v[7].TrimStart('0') + ")";
                    }
            }
            catch (Exception) { return null; }
            Thread.Sleep(500);
        }
        return null;
    }
    /// The code of a program that stopped itself at a check of its own.
    const uint Stopped = 0x80000003;
    /// Whether the title was refused streamed memory in the last minutes of a run: it can stop itself when it gets none.
    public static bool RefusedLately(string log)
    {
        DateTime last = DateTime.MinValue, refused = DateTime.MinValue;
        try
        {
            using (var f = new FileStream(log, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete)) using (var r = new StreamReader(f))
                for (string l = r.ReadLine(); l != null; l = r.ReadLine())
                {
                    DateTime at; var m = Regex.Match(l, @"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)\.\d+Z");
                    if (!m.Success || !DateTime.TryParse(m.Groups[1].Value, System.Globalization.CultureInfo.InvariantCulture, System.Globalization.DateTimeStyles.None, out at)) continue;
                    last = at; var n = Regex.Match(l, @"streamed memory: (\d+) refusals of"); if (n.Success && n.Groups[1].Value != "0") refused = at;
                }
        }
        catch (IOException) { } catch (UnauthorizedAccessException) { }
        return refused != DateTime.MinValue && (last - refused).TotalSeconds < 120;
    }
    /// The same from the engine's own lines in the play log, for a crash Windows kept no record of: the file, and the mod in the
    /// calls that led there, if any. Only the last report with the code the game ended with counts: others were dealt with.
    public static string LastFault(string log, uint code, out string mod)
    {
        mod = null; string at = null; int left = 0;
        try
        {
            using (var f = new FileStream(log, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete)) using (var r = new StreamReader(f))
                for (string l = r.ReadLine(); l != null; l = r.ReadLine())
                {
                    var m = Regex.Match(l, @"exception 0x([0-9a-fA-F]{8}) at ([^\s]+)");
                    if (m.Success) { left = 0; if (Convert.ToUInt32(m.Groups[1].Value, 16) != code) continue; at = m.Groups[2].Value; mod = null; left = 60; }
                    else if (left > 0) left--; else continue;
                    m = Regex.Match(l, @"([\w .-]+\.asi)\+0x", RegexOptions.IgnoreCase); if (mod == null && m.Success) mod = m.Groups[1].Value.Trim().Split(' ').Last();
                }
        }
        catch (IOException) { } catch (UnauthorizedAccessException) { }
        return at;
    }
    public bool Killed;
    public IntPtr Window { get { return Native.MainWindow(ProcessId); } }
    /// Asks the game to close the normal way, as if its window's close button was pressed. That is WM_SYSCOMMAND with SC_CLOSE:
    /// a bare WM_CLOSE only takes the window away, and the engine makes a new one and plays on.
    public bool Close() { var w = Window; return w != IntPtr.Zero && Native.PostMessage(w, 0x112, (IntPtr)0xF060, IntPtr.Zero); }
    public void Kill() { Killed = true; try { Process.GetProcessById(ProcessId).Kill(); } catch { } }
}

/// AMD's Radeon cards: a form of the game's shaders without a step their driver was found to be reset by when the world is
/// entered. New players start with it. Who has shaders already and no crash keeps them, and gets it after the first such crash.
static class Radeon
{
    public static bool Here { get { var c = Hardware.Best(); return c != null && c.Amd; } }
    public static bool Safe
    {
        get
        {
            if (!Here) return false; string v = App.Get("potato", "radeon_safe", "");
            if (v == "") { bool old = App.Modes.Any(m => Directory.Exists(App.CacheDir(m)) && Directory.GetFiles(App.CacheDir(m), "prepared*.txt").Length > 0); v = old ? "0" : "1"; App.Put("potato", "radeon_safe", v); App.Log("safer shaders for Radeon: " + v); }
            return v == "1";
        }
    }
    public static void Set(bool on) { App.Put("potato", "radeon_safe", on ? "1" : "0"); }
    /// After the game ended with `code`: turned on by a driver reset, once.
    public static bool Crashed(uint code) { if (code < 0x887A0005 || code > 0x887A0007 || !Here || Safe) return false; Set(true); App.Log("safer shaders for Radeon: on, after a driver reset"); return true; }
}

/// Smart boost: makes room on the PC while the game runs. "rest": well-known apps get less processor time and give idle memory
/// back. "close": web browsers are also asked to close, the way their X button does it, so they can still ask about unsaved
/// work. Nothing is ever forced to close, and only the apps named here are touched.
static class SmartBoost
{
    public static readonly string[] Browsers = { "chrome", "msedge", "firefox", "opera", "brave", "vivaldi" };
    public static readonly string[] Others = { "Discord", "Spotify", "steamwebhelper", "EpicGamesLauncher", "EpicWebHelper", "GalaxyClient", "EADesktop", "Battle.net", "upc", "ms-teams", "Teams", "OneDrive", "Telegram", "WhatsApp", "slack", "Dropbox", "GoogleDriveFS" };
    public static string Mode { get { string v = App.Get("game", "smart_boost", "off"); return v == "rest" || v == "close" ? v : "off"; } }
    class Rested { public int Id; public DateTime Began; public ProcessPriorityClass Was; }
    static readonly List<Rested> rested = new List<Rested>();
    [StructLayout(LayoutKind.Sequential)] struct Throttle { public uint Version, Mask, State; }
    [DllImport("kernel32.dll")] static extern bool SetProcessInformation(IntPtr process, int kind, ref Throttle data, int size);
    [DllImport("psapi.dll")] static extern bool EmptyWorkingSet(IntPtr process);
    /// on: slow cores and clocks are enough. off: Windows decides again.
    static void Quiet(IntPtr h, bool on) { var t = new Throttle { Version = 1, Mask = on ? 1u : 0, State = on ? 1u : 0 }; try { SetProcessInformation(h, 4, ref t, 12); } catch (EntryPointNotFoundException) { } }
    // Windows' power mode (Settings > Power): "Best performance" while the game runs on mains power. The power plan stays, so a
    // processor limit set by the player or the laptop's own program stays too.
    static readonly Guid Fastest = new Guid("ded574b5-45a0-4f42-8737-46345c09c238");
    [DllImport("powrprof.dll")] static extern uint PowerGetActualOverlayScheme(out Guid mode);
    [DllImport("powrprof.dll")] static extern uint PowerSetActiveOverlayScheme(Guid mode);
    public static Guid? PowerMode { get { Guid g; try { return PowerGetActualOverlayScheme(out g) == 0 ? g : (Guid?)null; } catch (EntryPointNotFoundException) { return null; } } }
    static bool PowerUp()
    {
        var was = PowerMode; if (was == null || was == Fastest || System.Windows.Forms.SystemInformation.PowerStatus.PowerLineStatus != System.Windows.Forms.PowerLineStatus.Online) return false;
        App.Put("potato", "power_mode_before", was.Value.ToString()); // kept in the file: put back at the next start if Potato is ended meanwhile
        return PowerSetActiveOverlayScheme(Fastest) == 0;
    }
    public static void PowerBack()
    {
        Guid was; string v = App.Get("potato", "power_mode_before", ""); if (v == "") return;
        if (Guid.TryParse(v, out was) && PowerMode == Fastest) try { PowerSetActiveOverlayScheme(was); } catch (EntryPointNotFoundException) { } // the player's own change meanwhile stays
        App.Put("potato", "power_mode_before", "");
    }
    /// The game: never on slow clocks to save power. A higher priority was measured and gave no more frames.
    static string Lift(int id)
    {
        if (id != 0) try { using (var p = Process.GetProcessById(id)) { var t = new Throttle { Version = 1, Mask = 1, State = 0 }; SetProcessInformation(p.Handle, 4, ref t, 12); } } catch (Exception) { }
        return PowerUp() ? ", power mode Best performance" : "";
    }
    static IEnumerable<Process> Named(IEnumerable<string> names)
    {
        int session = Process.GetCurrentProcess().SessionId;
        foreach (var n in names) foreach (var p in Process.GetProcessesByName(n)) { if (p.SessionId == session) yield return p; else p.Dispose(); }
    }
    public static void Begin(int game) { Begin(Mode, Browsers, Others, game); }
    public static void Begin(string mode, string[] browsers, string[] others, int game = 0)
    {
        if (mode == "off") return; End(); int asked = 0; long freed = 0; string lifted = Lift(game);
        if (mode == "close")
        {
            foreach (var p in Named(browsers)) using (p) try { if (p.CloseMainWindow()) asked++; } catch (Exception) { }
            for (int i = 0; asked > 0 && i < 20; i++) { int left = 0; foreach (var p in Named(browsers)) using (p) left++; if (left == 0) break; Thread.Sleep(200); }
        }
        foreach (var p in Named(browsers.Concat(others))) using (p) try
            {
                var one = new Rested { Id = p.Id, Began = p.StartTime, Was = p.PriorityClass };
                if (one.Was != ProcessPriorityClass.Idle) p.PriorityClass = ProcessPriorityClass.BelowNormal;
                Quiet(p.Handle, true); long before = p.WorkingSet64; EmptyWorkingSet(p.Handle); p.Refresh(); freed += Math.Max(0, before - p.WorkingSet64);
                lock (rested) rested.Add(one);
            }
            catch (Exception) { } // gone meanwhile, or not ours to change
        lock (rested) App.Log("smart boost: " + mode + ", browser windows asked to close " + asked + ", resting " + rested.Count + " processes, " + (freed >> 20) + " MB given back" + lifted);
    }
    /// Everything as it was.
    public static void End()
    {
        try { PowerBack(); } catch (Exception x) { App.Log("smart boost, power mode: " + x.Message); }
        lock (rested)
        {
            foreach (var one in rested) try { using (var p = Process.GetProcessById(one.Id)) if (p.StartTime == one.Began) { p.PriorityClass = one.Was; Quiet(p.Handle, false); } } catch (Exception) { }
            rested.Clear();
        }
    }
}

/// After the graphics driver was reset, the next sessions record which step of the drawing the card stopped at, so that the log
/// can tell the cause. It costs a little speed, so it goes off by itself.
static class FaultRecorder
{
    public const int Sessions = 3;
    public static int Left { get { int n; return int.TryParse(App.Get("potato", "fault_recorder", "0"), out n) && n > 0 ? Math.Min(n, Sessions) : 0; } }
    static void Put(int n) { App.Put("potato", "fault_recorder", n.ToString()); }
    /// After a session that ended with `code`; `was`: it was recorded. What to tell the player, or null.
    public static string Ended(uint code, bool was)
    {
        if (code >= 0x887A0005 && code <= 0x887A0007 || code == 0x887A0020)
        {
            Put(Sessions); App.Log("fault recorder: on for " + Sessions + " sessions, after a driver reset" + (was ? "; this one was recorded" : ""));
            return was ? " The log of this session now shows where the card stopped. Please send it from the Sessions page." : " Potato now records where the card stops, for the next " + Sessions + " sessions. If it happens again, please send that log.";
        }
        if (was && Left > 0) { Put(Left - 1); if (Left == 0) App.Log("fault recorder: off again"); }
        return null;
    }
}

/// Preparing shaders. All modes share the compiled files; what the game really draws with is on a list, and Potato comes with
/// one to start from, so that a new player does not wait for the many shaders the game makes and never uses.
class Shaders
{
    const string Seen = "drawn-pipelines.txt";
    static string Lists(string mode) { return Path.Combine(App.CacheDir(mode), "pipelines"); }
    /// What the prepared shaders were made for. shaders.id names everything they follow from, so a new version of Potato that
    /// changes none of it keeps them. Without that file every new engine file counts as a change.
    static string Stamp(string mode)
    {
        var f = new FileInfo(App.EngineExe(mode)); if (!f.Exists) return ""; string id = Path.Combine(f.DirectoryName, "shaders.id"), own = Path.Combine(f.DirectoryName, "shaders-no-rays.id");
        if (App.Store(mode) == "fastest" && File.Exists(own)) id = own; // the mode without ray tracing draws with shaders of its own
        try { if (File.Exists(id)) return "id " + File.ReadAllText(id).Trim() + " " + App.Console + (Radeon.Safe ? " radeon" : ""); } catch (IOException) { }
        return f.Length + " " + f.LastWriteTimeUtc.Ticks + " " + App.Console;
    }
    static string Marker(string mode, bool all) { return Path.Combine(App.CacheDir(mode), (all ? "prepared-all" : "prepared") + (App.Store(mode) == "fastest" ? "-performance" : "") + ".txt"); }
    /// True when this mode's shaders were prepared for the engine files that are there now.
    public static bool Ready(string mode, bool all = false) { try { string had = File.ReadAllText(Marker(mode, all)).Trim(), now = Stamp(mode); return had == now; } catch { return false; } }
    public static void Mark(string mode, bool all = false) { try { Put(Marker(mode, all), Stamp(mode)); if (all) Put(Marker(mode, false), Stamp(mode)); } catch { } }
    /// Written beside the old file first: if the PC stops halfway, the old one is still whole and nothing has to be prepared again.
    static void Put(string file, string text)
    {
        if (File.Exists(file) && File.ReadAllText(file) == text) return; string next = file + ".new"; File.WriteAllText(next, text);
        if (File.Exists(file)) File.Replace(next, file, null); else File.Move(next, file);
    }
    public static int Known(string mode) { try { return File.ReadLines(Path.Combine(Lists(mode), Seen)).Count(); } catch { return 0; } }
    public static long Size(string mode) { return Files.Size(Path.Combine(App.CacheDir(mode), "shaders")) + Files.Size(Lists(mode)); }
    public static void Clear(string mode)
    {
        foreach (var d in new[] { Path.Combine(App.CacheDir(mode), "shaders"), Lists(mode) })
        {
            if (!Directory.Exists(d)) continue; // the small lists stay: without them nothing could be prepared again
            foreach (var x in Directory.GetDirectories(d)) Directory.Delete(x, true);
            foreach (var f in Directory.GetFiles(d).Where(f => !Regex.IsMatch(Path.GetFileName(f), @"^(created|drawn|quad)-"))) File.Delete(f);
        }
        foreach (var f in Directory.GetFiles(App.CacheDir(mode), "prepared*.txt")) File.Delete(f);
    }
    /// Adds the lists Potato comes with to the player's own. Returns how many were new.
    public static int Seed(string mode)
    {
        int n = 0; Directory.CreateDirectory(Lists(mode));
        foreach (var name in new[] { Seen, "quad-pipelines.txt" })
        {
            string from = Path.Combine(App.Root, "defaults", name), own = Path.Combine(Lists(mode), name), mark = own + ".added"; if (!File.Exists(from) || File.Exists(mark)) continue;
            var have = new HashSet<string>(File.Exists(own) ? File.ReadAllLines(own).Select(l => l.Trim()) : new string[0]); var add = new StringBuilder();
            foreach (var l in File.ReadAllLines(from).Select(l => l.Trim())) if (Regex.IsMatch(l, "^[0-9a-f]{32}$") && have.Add(l)) { add.Append(l).Append('\n'); n++; }
            bool open = File.Exists(own) && new FileInfo(own).Length > 0 && !File.ReadAllText(own).EndsWith("\n"); File.AppendAllText(own, (open ? "\n" : "") + add); File.WriteAllText(mark, "");
        }
        return n;
    }
    /// Before the first game there is nothing to prepare from: the game itself tells the engine what its shaders look like.
    public static bool Fresh(string mode) { var f = new FileInfo(Path.Combine(Lists(mode), "created-pipelines.bin")); return !f.Exists || f.Length < 100000; }

    // ---- preparing ---------------------------------------------------------------
    public string[] Queue; public bool All; public string Mode, Text = ""; public int Done, Total; public DateTime Began, ModeBegan; public event Action Changed; public event Action<string> Ended;
    Process p; volatile bool stop;
    public double Part { get { return Total > 0 ? (double)Done / Total : 0; } }
    public string Left { get { double s = (DateTime.Now - ModeBegan).TotalSeconds; if (Part < 0.02 || s < 20) return ""; var t = TimeSpan.FromSeconds(s * (1 - Part) / Part); return "about " + (t.TotalMinutes < 1 ? "a minute" : t.TotalHours < 1 ? (int)Math.Ceiling(t.TotalMinutes) + " min" : t.TotalHours.ToString("0.0", System.Globalization.CultureInfo.InvariantCulture) + " h") + " left"; } }

    public void Start(IEnumerable<string> modes, bool all)
    {
        Queue = modes.ToArray(); All = all; Began = DateTime.Now;
        new Thread(() =>
        {
            string wrong = null;
            try { foreach (var m in Queue) { if (stop) break; wrong = One(m); if (wrong != null) break; } } catch (Exception e) { App.Log("ERROR " + e); wrong = e.Message; }
            var h = Ended; if (h != null) h(stop ? "" : wrong);
        }) { IsBackground = true, Name = "shaders" }.Start();
    }
    string One(string mode)
    {
        string wrong = Runner.Problem(mode); if (wrong != null) return wrong.Replace("\n", " ");
        Mode = mode; Done = Total = 0; marked = false; Text = "Starting"; ModeBegan = DateTime.Now; Tell(); int added = Seed(mode); App.Log("shaders " + mode + (All ? " everything" : "") + " start, " + added + " added to the list");
        // Three quarters of the threads: about as fast as all of them on a laptop, with less heat and a usable desktop.
        int jobs = Math.Max(2, Environment.ProcessorCount * 3 / 4); string game = " \"" + App.GameDir + "\"";
        string args = "precompile --jobs " + jobs + (All ? game : "");
        var i = new ProcessStartInfo(App.EngineExe(mode), args) { UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true, WorkingDirectory = App.RunDir(mode) };
        i.EnvironmentVariables.Clear(); foreach (var kv in Runner.Options(mode)) i.EnvironmentVariables[kv.Key] = kv.Value; i.EnvironmentVariables["LARP_PRECOMPILE_PROGRESS"] = "1"; if (All) i.EnvironmentVariables.Remove("LARP_ONLY_DRAWN");
        using (var log = new StreamWriter(Path.Combine(App.LogsDir, "shaders-" + mode + ".log")) { AutoFlush = true })
        using (p = new Process { StartInfo = i })
        {
            DataReceivedEventHandler h = (o, a) => { if (a.Data == null) return; string l = Regex.Replace(a.Data, "\x1b\\[[0-9;]*m", "").Trim(); if (l == "") return; lock (log) log.WriteLine(DateTime.Now.ToString("HH:mm:ss ") + l); Read(l); };
            p.OutputDataReceived += h; p.ErrorDataReceived += h; p.Start(); try { p.PriorityClass = ProcessPriorityClass.BelowNormal; } catch { }
            p.BeginOutputReadLine(); p.BeginErrorReadLine(); p.WaitForExit(); int code = p.ExitCode; p = null;
            App.Log("shaders " + mode + " ended code=" + code + " after " + (int)(DateTime.Now - ModeBegan).TotalSeconds + " s");
            if (stop) return null; if (code != 0) return "Preparing shaders for " + App.Name(mode) + " stopped with code " + code + ". Details are in logs\\shaders-" + mode + ".log.";
        }
        Mark(mode, All); return null;
    }
    DateTime told; bool marked;
    void Read(string l)
    {
        bool mark = l.StartsWith("PROGRESS"); marked |= mark; // once an engine gives real progress lines, only those count
        var m = Regex.Match(l, @"(\d[\d,]*) ?(?:/|of) ?(\d[\d,]*)"); if (m.Success && (mark || !marked && !l.Contains(" INFO ") && !l.Contains(" WARN "))) { int d, t; if (int.TryParse(m.Groups[1].Value.Replace(",", ""), out d) && int.TryParse(m.Groups[2].Value.Replace(",", ""), out t) && t >= d && t > 0) { if (t != Total) ModeBegan = DateTime.Now; Done = d; Total = t; Text = d.ToString("N0") + " of " + t.ToString("N0"); } }
        else { m = Regex.Match(l, @"files scanned: (\d+)"); if (m.Success) Text = "Reading the game files, " + m.Groups[1].Value; }
        if ((DateTime.Now - told).TotalMilliseconds > 700) Tell();
    }
    void Tell() { told = DateTime.Now; var h = Changed; if (h != null) h(); }
    public void Stop() { stop = true; try { var x = p; if (x != null) x.Kill(); } catch { } }
}

static class Tools
{
    /// The megabytes NVIDIA's driver keeps for shaders in this game, 0 if there is no such driver or it does not say.
    public static int ShaderMemory()
    {
        try
        {
            var i = new ProcessStartInfo(App.EngineExe(App.Mode), "nv-profile --exe " + App.Program) { UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true };
            using (var p = Process.Start(i)) { var said = p.StandardOutput.ReadToEndAsync(); if (!p.WaitForExit(5000)) { p.Kill(); return 0; } var m = Regex.Match(said.Result, @"shader heap .*?(\d+) MiB"); return m.Success ? int.Parse(m.Groups[1].Value) : 0; }
        }
        catch (Exception e) { App.Log("shader memory: " + e.Message); return 0; }
    }
    /// Newest logs and the settings in one zip, for asking for help.
    public static string Bundle(string to)
    {
        if (File.Exists(to)) File.Delete(to);
        using (var z = ZipFile.Open(to, ZipArchiveMode.Create))
            foreach (var f in new DirectoryInfo(App.LogsDir).GetFiles("*.log").OrderByDescending(f => f.LastWriteTime).Take(6).Select(f => f.FullName).Concat(new[] { GameSettings.FilePath, Path.Combine(App.Root, "potato.ini") }).Where(File.Exists))
                using (var from = new FileStream(f, FileMode.Open, FileAccess.Read, FileShare.ReadWrite)) using (var e = z.CreateEntry(Path.GetFileName(f)).Open()) from.CopyTo(e);
        return to;
    }
    /// The programs that use the most memory, when little is free.
    public static string Heavy()
    {
        return string.Join(", ", Process.GetProcesses().GroupBy(p => p.ProcessName).Select(g => { long b = 0; foreach (var p in g) try { b += p.PrivateMemorySize64; } catch { } return new { g.Key, b }; }).Where(x => !new[] { "Memory Compression", "Potato", "Potato-check", "larp" }.Contains(x.Key)).OrderByDescending(x => x.b).Take(3).Select(x => x.Key + " (" + Files.Nice(x.b) + ")"));
    }
}
