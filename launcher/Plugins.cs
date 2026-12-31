// Potato - newer versions of the player's own mods. Each mod has a page on GitHub: a few are known, for others the player gives it.
// Nothing about the player is sent. A mod is changed only when the player says so, and only if its SHA-256 is the one GitHub lists.
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Text.RegularExpressions;

static class FeaturedMods
{
    const string Bundle = "VISE-Runner-Bundle-1.2.2-windows-x64";
    const string Script = "adaptive_fps_guardian.luau";
    public const string Garage = "AllGarages99.asi";
    static string Home { get { return App.EngineDir(App.Mode); } }
    public static string Guardian { get { return Path.Combine(Home, "scripts", Script); } }
    static string Core { get { return Path.Combine(Home, "vise_core.dll"); } }
    static string Luau { get { return Path.Combine(Home, "plugins", "vise-luau.asi"); } }

    static void Stage(Action<string> action)
    {
        string dir = Path.Combine(Path.GetTempPath(), "potato-mod-" + Guid.NewGuid().ToString("N"));
        Directory.CreateDirectory(dir);
        try { action(dir); }
        finally { Directory.Delete(dir, true); }
    }

    public static void InstallGuardian()
    {
        Stage(dir =>
        {
            var parts = new Parts();
            string script = Path.Combine(dir, Script);
            parts.Fetch("https://github.com/nocturnalworship5-glitch/gta6-adaptive-fps-guardian/releases/download/v1.0.1/" + Script,
                script, "69F809A5CBFAB26C1B2665F709EE285CBF0500D79B165B2EF599453D99D87355", _ => { });
            if (!File.Exists(Core) || !File.Exists(Luau))
            {
                if (File.Exists(Path.Combine(Home, "xinput1_4.dll")) && !File.Exists(Core))
                    throw new InvalidOperationException("This engine already has an XInput loader. Resolve that conflict before installing VISE.");
                string archive = Path.Combine(dir, "vise.zip");
                parts.Fetch("https://github.com/letilav0/VISE/releases/download/v1.2.2/" + Bundle + ".zip",
                    archive, "06F92C6684E45F3EB51930889DB33A2E8033FBECB0DD18BD5C2AB4086C249CDD", _ => { });
                ZipFile.ExtractToDirectory(archive, dir);
                string installer = Path.Combine(dir, Bundle, "Install-VISE.cmd");
                var start = new ProcessStartInfo(installer, "/install \"" + Home + "\" --no-trainer") { UseShellExecute = true, WindowStyle = ProcessWindowStyle.Hidden };
                using (var process = Process.Start(start))
                {
                    if (!process.WaitForExit(120000)) throw new TimeoutException("The VISE installer timed out.");
                    if (process.ExitCode != 0 || !File.Exists(Core) || !File.Exists(Luau))
                        throw new InvalidOperationException("The VISE installer did not install the Luau runtime.");
                }
            }
            CopyNew(script, Guardian + ".off");
        });
    }

    public static void InstallGarage(string folder)
    {
        if (!File.Exists(Path.Combine(folder, "ViceHook.dll")) && !File.Exists(Path.Combine(Home, "ViceHook.dll")))
            throw new InvalidOperationException("AllGarages99 needs ViceHook. Install VISE or enable a compatible ViceHook first.");
        Stage(dir =>
        {
            string source = Path.Combine(dir, Garage);
            new Parts().Fetch("https://raw.githubusercontent.com/psd8p9czyk-lang/AllGarages99/a029f592a0d0cd3db371cee4e0f4ab06849406b9/AllGarages99.asi",
                source, "01799B3D9F3E1ED961DC455FEB546957E8C11E7C01BA492CB1AEA19EF52C4D78", _ => { });
            CopyNew(source, Path.Combine(folder, Garage + ".off"));
        });
    }

    static void CopyNew(string from, string to)
    {
        Directory.CreateDirectory(Path.GetDirectoryName(to));
        string temporary = to + "." + Guid.NewGuid().ToString("N") + ".tmp";
        try { File.Copy(from, temporary); File.Move(temporary, to); }
        finally { File.Delete(temporary); }
    }
}

class Plugin
{
    public static string From; // only for trying this out: a folder with the lists of releases
    static readonly Dictionary<string, string> known = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase) { { "Kerosene.asi", "ACDevkit/Kerosene" }, { "ViceHook.dll", "0x000NULL/vicehook" }, { "NativeFirstPerson.asi", "0xAuro/NativeFirstPerson" }, { "vise_core.dll", "letilav0/VISE" } };
    public string Dir, Name; public bool On; // Name without ".off"
    public string Newest, Wrong; string asset, sha; public long Size; public bool Looked;
    public string At { get { return Path.Combine(Dir, On ? Name : Name + ".off"); } }
    string Base { get { return Path.GetFileNameWithoutExtension(Name); } }

    public static List<Plugin> List(string dir)
    {
        if (!Directory.Exists(dir)) return new List<Plugin>();
        return Directory.GetFiles(dir).Where(f => Regex.IsMatch(f, @"\.(asi|dll)(\.off)?$", RegexOptions.IgnoreCase)).Select(f => { bool off = f.EndsWith(".off", StringComparison.OrdinalIgnoreCase); string n = Path.GetFileName(f); return new Plugin { Dir = dir, On = !off, Name = off ? n.Substring(0, n.Length - 4) : n }; }).ToList();
    }
    /// ViceHook comes with Kerosene, in the version Kerosene was made for: beside it, it is updated only together with it.
    public bool WithKerosene { get { return Name.Equals("ViceHook.dll", StringComparison.OrdinalIgnoreCase) && Own == null && List(Dir).Any(p => p.Name.Equals("Kerosene.asi", StringComparison.OrdinalIgnoreCase)); } }
    string Own { get { string p = App.Config.Get("plugins", Name + ".page"); return string.IsNullOrEmpty(p) ? null : p; } }
    /// "owner/name", or null when nobody said where the mod is from.
    public string Page { get { string p; return Own ?? (known.TryGetValue(Name, out p) ? p : Named()); } }
    static readonly Dictionary<string, string> named = new Dictionary<string, string>();
    /// The page a mod's own file names, if one there is called like the mod. The player can change it.
    string Named()
    {
        try
        {
            var f = new FileInfo(At); if (!f.Exists || f.Length > 64L << 20) return null; string key = f.FullName + "|" + f.Length + "|" + f.LastWriteTimeUtc.Ticks, got;
            lock (named) if (named.TryGetValue(key, out got)) return got;
            Func<string, string> plain = s => Regex.Replace(s.ToLowerInvariant(), "[^a-z0-9]", ""); string me = plain(Base);
            var pages = Regex.Matches(System.Text.Encoding.GetEncoding(28591).GetString(File.ReadAllBytes(At)), @"github\.com/([A-Za-z0-9-]{1,39})/([A-Za-z0-9._-]{1,100})").Cast<Match>().Select(m => m.Groups[1].Value + "/" + Regex.Replace(m.Groups[2].Value, @"(\.git)?\.*$", "")).Distinct(StringComparer.OrdinalIgnoreCase)
                .Where(x => { string r = plain(x.Substring(x.IndexOf('/') + 1)); return r.Length > 3 && me.Length > 3 && (r.StartsWith(me) || me.StartsWith(r)); }).ToList();
            got = pages.Count == 1 ? pages[0] : null; lock (named) named[key] = got; return got;
        }
        catch (Exception) { return null; }
    }
    /// Takes an address or "owner/name"; empty goes back to what is known. False: that is no page on GitHub.
    public bool SetPage(string typed)
    {
        typed = (typed ?? "").Trim(); if (typed == "") { App.Put("plugins", Name + ".page", null); return true; }
        var m = Regex.Match(typed, @"^(?:https?://)?(?:www\.)?(?:github\.com/)?([A-Za-z0-9-]{1,39})/([A-Za-z0-9._-]{1,100}?)(?:\.git)?(?:/.*)?$"); if (!m.Success) return false;
        App.Put("plugins", Name + ".page", m.Groups[1].Value + "/" + m.Groups[2].Value); Newest = Wrong = null; Looked = false; return true;
    }

    static string Numbers(string s) { var m = Regex.Match(s ?? "", @"\d+(\.\d+)+"); return m.Success ? m.Value : null; }
    static int Compare(string a, string b)
    {
        var x = a.Split('.').Select(long.Parse).ToArray(); var y = b.Split('.').Select(long.Parse).ToArray();
        for (int i = 0; i < Math.Max(x.Length, y.Length); i++) { long p = i < x.Length ? x[i] : 0, q = i < y.Length ? y[i] : 0; if (p != q) return p.CompareTo(q); } return 0;
    }
    /// The version in use, or null when the file does not say it: what Potato put there, else what the file states.
    public string Version
    {
        get
        {
            try
            {
                var had = (App.Config.Get("plugins", Name + ".have") ?? "").Split('|'); if (had.Length == 2 && had[1] == new FileInfo(At).Length.ToString()) return had[0];
                string v = Numbers(FileVersionInfo.GetVersionInfo(At).FileVersion); return v == null || v.Split('.').All(n => n == "0") || v == "1.0.0.0" ? null : v;
            }
            catch (Exception) { return null; }
        }
    }
    public bool Newer { get { string v = Version; return Newest != null && (v == null || Compare(Newest, v) > 0); } }
    public string About
    {
        get
        {
            string v = Version; string t = v == null ? "Version not stated in the file" : "Version " + v; if (WithKerosene) return t + ". Comes with Kerosene and is updated with it.";
            if (Page == null) return t + ". Set its GitHub page to get updates."; t += ", github.com/" + Page + ".";
            return Wrong != null ? t + " " + Wrong : Newest == null ? t : v == null ? t + " The newest is " + Newest + "." : Newer ? t + " " + Newest + " is out." : t + " Up to date.";
        }
    }

    static object V(Dictionary<string, object> d, string k) { object o; return d.TryGetValue(k, out o) ? o : null; }
    /// Asks the page for its newest release. What goes wrong is said in Wrong.
    public void Look()
    {
        Newest = Wrong = asset = null; Looked = true; if (Page == null || WithKerosene) return;
        try
        {
            string at = From == null ? "https://api.github.com/repos/" + Page + "/releases?per_page=10" : new Uri(Path.Combine(From, Page.Replace('/', '-') + ".json")).AbsoluteUri;
            var all = Release.Parse<List<Dictionary<string, object>>>(Release.Ask(at)).Where(r => !true.Equals(V(r, "draft"))).ToList();
            var rel = all.FirstOrDefault(r => !true.Equals(V(r, "prerelease"))) ?? all.FirstOrDefault(); if (rel == null) { Wrong = "Its page has no releases."; return; }
            string v = Numbers(V(rel, "tag_name") as string) ?? Numbers(V(rel, "name") as string); if (v == null) { Wrong = "Its newest release has no version number."; return; }
            var pick = Pick(((IEnumerable)rel["assets"]).Cast<Dictionary<string, object>>().ToList());
            string link = pick == null ? null : V(pick, "browser_download_url") as string; var d = Regex.Match(pick == null ? "" : V(pick, "digest") as string ?? "", "^sha256:([0-9a-fA-F]{64})$");
            if (link != null && d.Success && (From != null || link.StartsWith("https://github.com/" + Page + "/releases/download/", StringComparison.OrdinalIgnoreCase))) { asset = link; sha = d.Groups[1].Value.ToUpperInvariant(); Size = Convert.ToInt64(V(pick, "size")); }
            Newest = v;
        }
        catch (Exception e) { App.Log("plugin " + Name + ": " + e.Message); Wrong = e.Message.Contains("404") ? "That page was not found." : e.Message.Contains("403") || e.Message.Contains("429") ? "GitHub wants a pause. Try again in an hour." : "Its page did not answer."; }
    }
    /// The file of a release that is this mod: the mod itself, else the one archive that can be it. Null: the player has to choose.
    Dictionary<string, object> Pick(List<Dictionary<string, object>> files)
    {
        Func<Dictionary<string, object>, string> n = f => (V(f, "name") as string ?? "").ToLowerInvariant(); var self = files.FirstOrDefault(f => n(f) == Name.ToLowerInvariant()); if (self != null) return self;
        var zips = files.Where(f => n(f).EndsWith(".zip") && !Regex.IsMatch(n(f), "darner|linux|source|symbols|debug|sdk|dotnet|conformance|loader")).ToList(); if (zips.Count < 2) return zips.FirstOrDefault();
        foreach (var test in new Func<Dictionary<string, object>, bool>[] { f => n(f).Contains("larp"), f => n(f).Contains(Base.ToLowerInvariant()) }) { var left = zips.Where(test).ToList(); if (left.Count == 1) return left[0]; }
        return null;
    }
    /// Whether Potato can put the newest version in by itself.
    public bool CanGet { get { return asset != null; } }

    static string Backups { get { return Path.Combine(App.Root, "mods-backup"); } }
    string LastBackup { get { return Directory.Exists(Backups) ? Directory.GetDirectories(Backups, "* " + Base).OrderByDescending(d => d, StringComparer.Ordinal).FirstOrDefault() : null; } }
    public bool CanUndo { get { return LastBackup != null; } }

    /// Fetches the newest version, checks it, copies what it replaces into mods-backup and puts it in. The player's own settings of the mod stay.
    public void Get(Action<double> at)
    {
        string dir = Path.Combine(App.LogsDir, "plugin"), to = Path.Combine(dir, "fetched"), made = Path.Combine(dir, "new"); if (Directory.Exists(dir)) Directory.Delete(dir, true); Directory.CreateDirectory(made);
        try
        {
            new Parts().Fetch(asset, to, sha, at); var files = new List<string>(); // the places below the mods folder
            if (asset.EndsWith(".zip", StringComparison.OrdinalIgnoreCase)) files = Unpack(to, made); else { File.Copy(to, Path.Combine(made, Name)); files.Add(Name); }
            string keep = Path.Combine(Backups, DateTime.Now.ToString("yyyyMMdd-HHmmss") + " " + Base); Directory.CreateDirectory(keep);
            var put = files.Select(f => new { New = Path.Combine(made, f), Old = Place(f), Name = f }).Where(x => !(File.Exists(x.Old) && Regex.IsMatch(x.Old, @"\.(ini|cfg|json|toml|log)$", RegexOptions.IgnoreCase))).ToList();
            foreach (var x in put.Where(x => File.Exists(x.Old))) Copy(x.Old, Path.Combine(keep, x.Old.Substring(Dir.Length).TrimStart('\\')));
            try { foreach (var x in put) Copy(x.New, x.Old); }
            catch { Restore(keep); throw; }
            if (!Directory.EnumerateFileSystemEntries(keep).Any()) Directory.Delete(keep); // a first install: nothing to go back to
            App.Put("plugins", Name + ".have", Newest + "|" + new FileInfo(At).Length); App.Log("plugin " + Name + " " + Newest + ": " + put.Count + " files");
        }
        finally { try { Directory.Delete(dir, true); } catch (Exception) { } }
    }
    static void Copy(string from, string to) { Directory.CreateDirectory(Path.GetDirectoryName(to)); File.Copy(from, to, true); }
    /// Where a file goes. A mod that is off stays off.
    string Place(string f) { string p = Path.Combine(Dir, f); return !File.Exists(p) && File.Exists(p + ".off") ? p + ".off" : p; }
    /// Unpacks what belongs to the mod: itself, its folder, and files beside it that are in the mods folder already. No scripts and no programs.
    List<string> Unpack(string zip, string made)
    {
        var got = new List<string>();
        using (var z = ZipFile.OpenRead(zip))
        {
            var mine = z.Entries.Where(e => e.Name.Equals(Name, StringComparison.OrdinalIgnoreCase)).OrderBy(e => e.FullName.Length).FirstOrDefault(); if (mine == null) throw new InvalidDataException(Name + " is not in the package. Get it from its page.");
            string root = mine.FullName.Substring(0, mine.FullName.Length - mine.Name.Length), top = Path.GetFullPath(made) + "\\"; bool kerosene = Name.Equals("Kerosene.asi", StringComparison.OrdinalIgnoreCase); long all = 0;
            foreach (var e in z.Entries.Where(e => e.Name != "" && e.FullName.StartsWith(root, StringComparison.Ordinal)))
            {
                string rel = e.FullName.Substring(root.Length).Replace('/', '\\'); int cut = rel.IndexOf('\\'); string first = cut < 0 ? rel : rel.Substring(0, cut);
                if (Regex.IsMatch(rel, @"\.(bat|cmd|sh|ps1|exe|vbs|js|lnk|msi|scr|com)$", RegexOptions.IgnoreCase)) continue;
                bool ours = cut < 0 ? e == mine || Regex.IsMatch(rel, @"\.(asi|dll)$", RegexOptions.IgnoreCase) && (File.Exists(Place(rel)) || kerosene && rel.Equals("ViceHook.dll", StringComparison.OrdinalIgnoreCase)) : first.Equals(Base, StringComparison.OrdinalIgnoreCase) || Directory.Exists(Path.Combine(Dir, first));
                if (!ours) continue; string to = Path.GetFullPath(Path.Combine(made, rel)); if (!to.StartsWith(top, StringComparison.OrdinalIgnoreCase) || (all += e.Length) > 1L << 30) throw new InvalidDataException("The package is not one Potato can use.");
                Directory.CreateDirectory(Path.GetDirectoryName(to)); e.ExtractToFile(to, true); got.Add(e == mine ? Name : rel);
            }
        }
        return got;
    }
    void Restore(string keep) { foreach (var f in Directory.GetFiles(keep, "*", SearchOption.AllDirectories)) Copy(f, Path.Combine(Dir, f.Substring(keep.Length).TrimStart('\\'))); }
    /// Back to what the last update replaced.
    public void Undo()
    {
        string keep = LastBackup; if (keep == null) return; foreach (var f in Directory.GetFiles(keep, "*", SearchOption.AllDirectories)) { string r = f.Substring(keep.Length).TrimStart('\\'); if (r.EndsWith(".off", StringComparison.OrdinalIgnoreCase)) r = r.Substring(0, r.Length - 4); Copy(f, Place(r)); }
        App.Put("plugins", Name + ".have", null); Directory.Move(keep, keep + " (put back)"); App.Log("plugin " + Name + ": put back");
    }
}
