// Potato - puts mods where the engines load them, remembers which files belong to which mod, and takes them out again.
// Nothing is deleted: what an install replaces or a removal takes out goes to mods-backup.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text.RegularExpressions;
using System.Web.Script.Serialization;

/// One installed mod. Files are below Potato's folder, or whole paths when the mods folder is elsewhere.
public class ModRecord { public string Id = "", Title = "", Version = "", From = "", When = ""; public List<string> Files = new List<string>(); }

static class ModInstall
{
    static readonly Regex program = new Regex(@"\.(bat|cmd|sh|ps1|psm1|exe|vbs|vbe|js|jse|wsf|hta|lnk|msi|scr|com|pif|reg|url|jar|py)$", RegexOptions.IgnoreCase);
    static readonly Regex plugin = new Regex(@"\.(asi|dll)$", RegexOptions.IgnoreCase), script = new Regex(@"\.(lua|luau)$", RegexOptions.IgnoreCase);
    static readonly Regex settings = new Regex(@"\.(ini|cfg|json|toml|log)$", RegexOptions.IgnoreCase);
    static readonly Regex paper = new Regex(@"^(read.?me|licen[sc]e|changelog|changes|credits|install|lisez|leia|liesmich|sha256sums|notice)[^\\]*$", RegexOptions.IgnoreCase);
    // Files with these names replace parts of Windows or of the engines. Both engines refuse them in a mods folder.
    static readonly HashSet<string> proxies = new HashSet<string>(StringComparer.OrdinalIgnoreCase) { "d3d12.dll", "d3d12core.dll", "dxgi.dll", "d3d11.dll", "d3d9.dll", "nvapi64.dll", "nvngx_dlss.dll", "nvngx_dlssg.dll", "nvngx_dlssd.dll", "sl.interposer.dll", "sl.common.dll", "sl.dlss_g.dll", "dinput8.dll", "xinput1_3.dll", "xinput1_4.dll", "version.dll", "winmm.dll", "dbghelp.dll", "bcrypt.dll" };
    public const string Vise = "vise-core";
    const long Most = 6L << 30;

    // ---- what is installed -----------------------------------------------------
    static string ListFile { get { return Path.Combine(App.Root, "mods-installed.json"); } }
    static List<ModRecord> all;
    public static List<ModRecord> All
    {
        get
        {
            if (all != null) return all;
            try { if (File.Exists(ListFile)) all = new JavaScriptSerializer { MaxJsonLength = 1 << 26 }.Deserialize<List<ModRecord>>(File.ReadAllText(ListFile)); }
            catch (Exception e) { App.Log("mods-installed.json: " + e.Message); try { File.Copy(ListFile, ListFile + ".bad", true); } catch (Exception) { } }
            return all ?? (all = new List<ModRecord>());
        }
    }
    static void Save()
    {
        string t = ListFile + ".new"; File.WriteAllText(t, new JavaScriptSerializer { MaxJsonLength = 1 << 26 }.Serialize(All));
        if (File.Exists(ListFile)) File.Replace(t, ListFile, null); else File.Move(t, ListFile);
    }
    /// The record of a mod whose files are still there. A mod that is switched off counts as installed.
    public static ModRecord Find(string id) { return All.FirstOrDefault(r => r.Id == id && r.Files.Any(f => Main(f) && Here(App.Full(f)))); }
    static bool Main(string f) { return plugin.IsMatch(f) || script.IsMatch(f) || !settings.IsMatch(f); }
    static bool Here(string f) { return File.Exists(f) || File.Exists(f + ".off"); }

    // ---- reading a package -----------------------------------------------------
    static string[] Parts(string p) { return p.Split('\\'); }
    static string Dir(string p) { int i = p.LastIndexOf('\\'); return i < 0 ? "" : p.Substring(0, i); }
    static string Below(string root, string p) { return root == "" ? p : p.Substring(root.Length + 1); }
    static bool In(string root, string p) { return root == "" || p.StartsWith(root + "\\", StringComparison.OrdinalIgnoreCase); }

    /// Where the files of a package go: from a path in the package to "mods\..." or "scripts\...". Says in `wrong` why it cannot be installed.
    public static Dictionary<string, string> Plan(IEnumerable<string> paths, out string wrong)
    {
        wrong = null; var to = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase);
        var files = paths.Select(p => p.Replace('/', '\\').TrimStart('\\')).Where(p => p != "" && !p.EndsWith("\\") && !Parts(p).Any(x => x == ".." || x == "__MACOSX" || x.Contains(":")) && !program.IsMatch(p)).ToList();
        Func<string, List<string>> named = name => files.Select(p => { var s = Parts(p); int i = Array.FindIndex(s, 0, s.Length - 1, x => x.Equals(name, StringComparison.OrdinalIgnoreCase)); return i < 0 ? null : string.Join("\\", s.Take(i + 1)); }).Where(r => r != null).Distinct(StringComparer.OrdinalIgnoreCase).ToList();
        Func<List<string>, bool> several = roots => roots.Count > 1;
        var mods = named("mods"); var plugins = named("plugins").Where(r => !mods.Any(m => In(m, r))).ToList(); var scripts = named("scripts").Where(r => !mods.Any(m => In(m, r))).ToList();
        const string choose = "This package holds several versions of the mod. Unpack it, then use Install from file with the version you want.";
        if (several(mods) || several(plugins) || several(scripts)) { wrong = choose; return to; }
        if (mods.Count + plugins.Count + scripts.Count > 0)
        {
            foreach (var p in files)
            {
                string r; if ((r = mods.FirstOrDefault(x => In(x, p))) != null) to[p] = "mods\\" + Below(r, p);
                else if ((r = plugins.FirstOrDefault(x => In(x, p))) != null) to[p] = "mods\\" + Below(r, p);
                else if ((r = scripts.FirstOrDefault(x => In(x, p))) != null) to[p] = "scripts\\" + Below(r, p);
            }
        }
        if (!to.Keys.Any(k => plugin.IsMatch(k) || script.IsMatch(k)) && files.Any(p => plugin.IsMatch(p) && !to.ContainsKey(p))) to.Clear(); // the mod itself lies beside those folders
        if (to.Count == 0)
        {
            var own = files.Where(p => plugin.IsMatch(p)).ToList(); if (own.Count == 0) own = files.Where(p => script.IsMatch(p)).ToList();
            if (own.Count == 0) { wrong = files.Count == 0 ? "This package holds no mod files." : "This mod only replaces files of the game. It needs a mod loader for game files, so I did not install it."; return to; }
            bool luau = script.IsMatch(own[0]); int top = own.Min(p => Parts(p).Length); var at = own.Where(p => Parts(p).Length == top).Select(Dir).Distinct(StringComparer.OrdinalIgnoreCase).ToList();
            if (at.Count > 1) { wrong = choose; return to; }
            foreach (var p in files.Where(p => In(at[0], p))) to[p] = (luau ? "scripts\\" : "mods\\") + Below(at[0], p);
        }
        foreach (var p in to.Keys.ToList())
        {
            string rel = to[p].Substring(to[p].IndexOf('\\') + 1);
            if (!rel.Contains("\\") && (paper.IsMatch(rel) || proxies.Contains(rel))) to.Remove(p);
        }
        if (!to.Keys.Any(k => plugin.IsMatch(k) || script.IsMatch(k)) && !to.Values.Any(v => Parts(v).Length > 2)) { to.Clear(); wrong = "This package holds no mod that the engines can load."; }
        return to;
    }

    /// Unpacks a package into an empty folder. Zip is read here, 7z and rar by the tar program of Windows.
    static void Unpack(string package, string dir)
    {
        string top = Path.GetFullPath(dir).TrimEnd('\\') + "\\"; long size = 0; string ext = Path.GetExtension(package).ToLowerInvariant();
        if (ext == ".zip")
        {
            using (var z = ZipFile.OpenRead(package)) foreach (var e in z.Entries)
            {
                if (e.Name == "" || program.IsMatch(e.Name)) continue;
                string rel = e.FullName.Replace('/', '\\').TrimStart('\\'); if (rel.Split('\\').Any(x => x == "..") || rel.Contains(":")) throw new InvalidDataException("The package is not a normal mod package.");
                string f = Path.GetFullPath(Path.Combine(dir, rel)); if (!f.StartsWith(top, StringComparison.OrdinalIgnoreCase) || (size += e.Length) > Most) throw new InvalidDataException("The package is not a normal mod package.");
                Directory.CreateDirectory(Path.GetDirectoryName(f)); e.ExtractToFile(f, true);
            }
            return;
        }
        string names = Tar("-tf \"" + package + "\"");
        if (names.Split('\n').Select(n => n.Trim().Replace('/', '\\')).Any(n => n.StartsWith("\\") || n.Contains(":") || n.Split('\\').Contains(".."))) throw new InvalidDataException("The package is not a normal mod package.");
        Tar("-xf \"" + package + "\" -C \"" + dir + "\"");
        foreach (var d in Directory.GetFileSystemEntries(dir, "*", SearchOption.AllDirectories)) if ((File.GetAttributes(d) & FileAttributes.ReparsePoint) != 0) throw new InvalidDataException("The package is not a normal mod package.");
    }
    static string Tar(string args)
    {
        string exe = Path.Combine(Environment.SystemDirectory, "tar.exe"); if (!File.Exists(exe)) throw new InvalidDataException("This Windows cannot open that kind of package. Unpack it first and install the .asi or .zip.");
        using (var p = Process.Start(new ProcessStartInfo(exe, args) { UseShellExecute = false, CreateNoWindow = true, RedirectStandardOutput = true, RedirectStandardError = true }))
        {
            var err = p.StandardError.ReadToEndAsync(); string o = p.StandardOutput.ReadToEnd(); p.WaitForExit();
            if (p.ExitCode != 0) { App.Log("tar: " + err.Result); throw new InvalidDataException("Windows could not open that package. Unpack it first and install the .asi or .zip."); }
            return o;
        }
    }

    // ---- installing ------------------------------------------------------------
    static IEnumerable<string> Engines { get { return new[] { App.EngineDir(""), App.NativeDir }.Where(d => Directory.Exists(d)); } }
    public static bool ViseHere { get { return Engines.Any() && Engines.All(d => File.Exists(Path.Combine(d, "vise_core.dll"))); } }

    /// Installs a package or a single mod file, and remembers it under `id`.
    public static ModRecord Install(string package, string modsDir, string id, string title, string version, string from)
    {
        string dir = Path.Combine(App.LogsDir, "mod-new"); if (Directory.Exists(dir)) Directory.Delete(dir, true); Directory.CreateDirectory(dir);
        try
        {
            if (Regex.IsMatch(package, @"\.(zip|7z|rar)$", RegexOptions.IgnoreCase)) Unpack(package, dir);
            else if (plugin.IsMatch(package) || script.IsMatch(package)) File.Copy(package, Path.Combine(dir, Path.GetFileName(package)));
            else throw new InvalidDataException("Potato can install .zip, .7z, .rar, .asi, .dll, .lua and .luau files.");
            int cut = dir.Length + 1; var there = Directory.GetFiles(dir, "*", SearchOption.AllDirectories).Select(f => f.Substring(cut)).ToList(); var put = new List<KeyValuePair<string, string>>();
            if (id == Vise) PlanVise(there, dir, put);
            else
            {
                string wrong; var plan = Plan(there, out wrong); if (wrong != null) throw new InvalidDataException(wrong);
                if (plan.Values.Any(v => v.StartsWith("scripts\\") && script.IsMatch(v)) && !ViseHere) throw new InvalidDataException("This mod is a script and needs VISE Script Loader. Install that first.");
                foreach (var kv in plan)
                {
                    string rel = kv.Value.Substring(kv.Value.IndexOf('\\') + 1);
                    if (kv.Value.StartsWith("mods\\")) put.Add(new KeyValuePair<string, string>(Path.Combine(dir, kv.Key), Path.Combine(modsDir, rel)));
                    else foreach (var e in Engines) put.Add(new KeyValuePair<string, string>(Path.Combine(dir, kv.Key), Path.Combine(e, "scripts", rel)));
                }
            }
            return Put(put, id, title, version, from);
        }
        finally { try { Directory.Delete(dir, true); } catch (Exception) { } }
    }
    /// VISE starts from the folder of the engine's program, so it goes beside both engines. Its own mouse and keyboard plugin would fight with Potato's.
    static void PlanVise(List<string> there, string dir, List<KeyValuePair<string, string>> put)
    {
        var core = there.Where(f => Path.GetFileName(f).Equals("vise_core.dll", StringComparison.OrdinalIgnoreCase)).OrderBy(f => f.Length).FirstOrDefault(); if (core == null) throw new InvalidDataException("vise_core.dll is not in the package.");
        if (!Engines.Any()) throw new InvalidDataException("No engine is installed."); string root = Dir(core);
        foreach (var f in there.Where(f => In(root, f)))
        {
            string rel = Below(root, f); bool mine = Regex.IsMatch(rel, @"^(xinput1_4\.dll|vise_core\.dll|vise\.ini|(profiles|plugins|scripts)\\.+)$", RegexOptions.IgnoreCase); if (!mine || rel.Equals("plugins\\vise-mnk.asi", StringComparison.OrdinalIgnoreCase)) continue;
            foreach (var e in Engines) put.Add(new KeyValuePair<string, string>(Path.Combine(dir, f), Path.Combine(e, rel)));
        }
    }
    static ModRecord Put(List<KeyValuePair<string, string>> put, string id, string title, string version, string from)
    {
        string keep = NewBackup(title); var made = new List<string>(); var saved = new List<KeyValuePair<string, string>>(); var rec = new ModRecord { Id = id, Title = title, Version = version ?? "", From = from ?? "", When = DateTime.Now.ToString("s") };
        try
        {
            foreach (var kv in put)
            {
                string at = !File.Exists(kv.Value) && File.Exists(kv.Value + ".off") ? kv.Value + ".off" : kv.Value; rec.Files.Add(Shown(kv.Value));
                if (File.Exists(at)) { if (settings.IsMatch(kv.Value)) continue; string b = Path.Combine(keep, Flat(at)); Copy(at, b); saved.Add(new KeyValuePair<string, string>(b, at)); } else made.Add(at);
                Copy(kv.Key, at);
            }
            All.RemoveAll(r => r.Id == id); All.Add(rec); Save();
        }
        catch { foreach (var s in saved) try { Copy(s.Key, s.Value); } catch (Exception) { } foreach (var m in made) try { File.Delete(m); } catch (Exception) { } throw; }
        App.Log("mod installed: " + title + " " + version + ", " + put.Count + " files"); return rec;
    }
    /// Takes a mod out. Its files go to mods-backup; a file another mod also brought stays.
    public static void Remove(ModRecord rec)
    {
        string keep = NewBackup(rec.Title); var others = new HashSet<string>(All.Where(r => r != rec).SelectMany(r => r.Files), StringComparer.OrdinalIgnoreCase);
        foreach (var f in rec.Files.Where(f => !others.Contains(f))) foreach (var at in new[] { App.Full(f), App.Full(f) + ".off" }.Where(File.Exists))
        {
            string b = Path.Combine(keep, Flat(at)); Directory.CreateDirectory(Path.GetDirectoryName(b)); if (File.Exists(b)) File.Delete(b); File.Move(at, b);
            for (string d = Path.GetDirectoryName(at); d.Length > App.Root.Length && !Directory.EnumerateFileSystemEntries(d).Any() && !Path.GetFileName(d).Equals("mods", StringComparison.OrdinalIgnoreCase); d = Path.GetDirectoryName(d)) Directory.Delete(d);
        }
        All.Remove(rec); Save(); App.Log("mod removed: " + rec.Title);
    }
    static string NewBackup(string title) { return Path.Combine(App.Root, "mods-backup", DateTime.Now.ToString("yyyyMMdd-HHmmss") + " " + Regex.Replace(title, @"[^\w .-]", "").Trim()); }
    static string Shown(string f) { string r = App.Root + "\\"; return f.StartsWith(r, StringComparison.OrdinalIgnoreCase) ? f.Substring(r.Length) : f; }
    static string Flat(string f) { return Shown(f).Replace(":", ""); }
    static void Copy(string a, string b) { Directory.CreateDirectory(Path.GetDirectoryName(b)); File.Copy(a, b, true); }

    // ---- the player's downloads --------------------------------------------------
    public static string Downloads
    {
        get
        {
            try { var v = Microsoft.Win32.Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Explorer\User Shell Folders", "{374DE290-123F-4565-9164-39C4925E467B}", null) as string; if (!string.IsNullOrEmpty(v) && Directory.Exists(v = Environment.ExpandEnvironmentVariables(v))) return v; } catch (Exception) { }
            return Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), "Downloads");
        }
    }
    /// A mod package that arrived in the downloads folder after `since` and is complete.
    public static string Arrived(string dir, DateTime since)
    {
        try { return !Directory.Exists(dir) ? null : new DirectoryInfo(dir).GetFiles().Where(f => f.LastWriteTimeUtc >= since && f.Length > 0 && Regex.IsMatch(f.Name, @"\.(zip|7z|rar|asi|dll|lua|luau)$", RegexOptions.IgnoreCase) && !File.Exists(f.FullName + ".crdownload") && !File.Exists(f.FullName + ".part") && Free(f.FullName)).OrderByDescending(f => f.LastWriteTimeUtc).Select(f => f.FullName).FirstOrDefault(); }
        catch (Exception) { return null; }
    }
    static bool Free(string f) { try { using (File.Open(f, FileMode.Open, FileAccess.Read, FileShare.Read)) return true; } catch (Exception) { return false; } }

    // ---- self-test (Potato.exe --test-profiles) --------------------------------
    public static int SelfTest()
    {
        int bad = 0; Action<string, string[], string> t = (name, paths, want) =>
        {
            string wrong; var p = Plan(paths, out wrong); string got = wrong != null ? "!" : string.Join("|", p.Values.OrderBy(v => v, StringComparer.OrdinalIgnoreCase)); if (got == want) return;
            bad++; Console.WriteLine("mod plan, " + name + ": " + got + " instead of " + want);
        };
        t("plain", new[] { "A.asi", "A.ini", "README.txt" }, "mods\\A.asi|mods\\A.ini");
        t("wrapped", new[] { "A v1/A.asi", "A v1/A/x.png", "readme.md" }, "mods\\A.asi|mods\\A\\x.png");
        t("own mods folder", new[] { "pack/mods/A.asi", "pack/mods/loose/S/a.awc", "pack/README.txt" }, "mods\\A.asi|mods\\loose\\S\\a.awc");
        t("loader layout", new[] { "plugins/A.asi", "scripts/b.luau" }, "mods\\A.asi|scripts\\b.luau");
        t("script", new[] { "x/b.luau", "x/lib/c.luau" }, "scripts\\b.luau|scripts\\lib\\c.luau");
        t("versions", new[] { "4K/A.asi", "2K/A.asi" }, "!");
        t("programs and proxies", new[] { "A.asi", "setup.exe", "dxgi.dll", "run.bat" }, "mods\\A.asi");
        t("game files only", new[] { "x64/dlc.rpf" }, "!");
        t("leaving the folder", new[] { "../A.asi", "C:/B.asi" }, "!");
        t("mod beside an unused folder", new[] { "A.asi", "scripts/note.txt" }, "mods\\A.asi|mods\\scripts\\note.txt");
        return bad;
    }
}
