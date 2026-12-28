// Potato - newer versions of the graphics files of others: NVIDIA DLSS and Streamline, AMD FSR, Intel XeSS, OptiScaler and ANR.
// Asked for at their makers' own pages on GitHub. A file is kept only if its checksum is the one GitHub lists, and, for the makers of
// graphics cards, only with the maker's own valid signature. Only the same main version is offered: a new one can need a new engine.
using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Runtime.InteropServices;
using System.Security.Cryptography;
using System.Security.Cryptography.X509Certificates;
using System.Text;
using System.Text.RegularExpressions;

class FileMaker
{
    public static string From; // only for trying this out: a folder with the lists of releases
    public string Key, Name, Repo, First, Dir, Folder, Asset, Signer; public string[] Files; // First: the version Potato itself fetches
    public string Newest, Wrong; public bool Looked; public long Size; string link, sha; List<string[]> parts; // parts: name, address, blob checksum
    public static readonly FileMaker[] All =
    {
        new FileMaker { Key = "dlss", Name = "NVIDIA DLSS", Repo = "NVIDIA/DLSS", First = "310.9.16", Dir = "dlss", Folder = "lib/Windows_x86_64/rel", Signer = "NVIDIA", Files = new[] { "nvngx_dlss.dll", "nvngx_dlssd.dll" } },
        new FileMaker { Key = "streamline", Name = "NVIDIA DLSS frame generation", Repo = "NVIDIA-RTX/Streamline", First = "2.14.16", Dir = "streamline", Asset = @"^streamline-sdk-v[\d.]+\.zip$", Signer = "NVIDIA", Files = new[] { "../dlss/nvngx_dlssg.dll", "sl.interposer.dll", "sl.common.dll", "sl.dlss_g.dll", "sl.reflex.dll", "sl.pcl.dll" } },
        new FileMaker { Key = "fsr", Name = "AMD FSR", Repo = "GPUOpen-LibrariesAndSDKs/FidelityFX-SDK", First = "2.3.0", Dir = "fsr", Folder = "Kits/FidelityFX/signedbin", Signer = "Advanced Micro Devices", Files = new[] { "amd_fidelityfx_loader_dx12.dll", "amd_fidelityfx_upscaler_dx12.dll", "amd_fidelityfx_framegeneration_dx12.dll" } },
        new FileMaker { Key = "xess", Name = "Intel XeSS", Repo = "intel/xess", First = "3.0.2", Dir = "xess", Asset = @"^XeSS_SDK_[\d.]+\.zip$", Signer = "Intel", Files = new[] { "libxess.dll", "libxess_fg.dll", "libxell.dll" } },
        new FileMaker { Key = "optiscaler", Name = "OptiScaler", Repo = "optiscaler/OptiScaler", First = Parts.OptiVersion, Dir = "optiscaler", Asset = @"^Optiscaler_.*\.7z$" },
        new FileMaker { Key = "anr", Name = "ANR frame generation", Repo = "apex-compute/ANR", First = Parts.AnrVersion, Dir = "anr", Asset = @"^anr-fg-.*-full\.zip$" },
    };
    string Home { get { return Path.Combine(App.EngineDir(App.Mode), Dir); } }
    static string Backups { get { return Path.Combine(App.Root, "engines-backup"); } }
    string At(string f) { return Path.GetFullPath(Path.Combine(Home, f.Replace('/', '\\'))); }
    public bool Here { get { return File.Exists(Files == null ? Path.Combine(Home, "OptiScaler.dll") : At(Files[Files.Length - 1])); } }
    public string Version { get { string v = App.Config.Get("parts", Key); return string.IsNullOrEmpty(v) ? First : v; } }
    static int[] Numbers(string s) { return Regex.Matches(s ?? "", @"\d+").Cast<Match>().Select(m => int.Parse(m.Value)).ToArray(); }
    static int Compare(string a, string b) { int[] x = Numbers(a), y = Numbers(b); for (int i = 0; i < Math.Max(x.Length, y.Length); i++) { int p = i < x.Length ? x[i] : 0, q = i < y.Length ? y[i] : 0; if (p != q) return p.CompareTo(q); } return 0; }
    public bool Newer { get { return Newest != null && Compare(Newest, Version) > 0; } }
    public string About { get { return "Version " + Version + ". " + (Wrong ?? (Newest == null ? "From github.com/" + Repo + "." : Newer ? Newest + " is out." : "Up to date.")); } }

    static object V(Dictionary<string, object> d, string k) { object o; return d.TryGetValue(k, out o) ? o : null; }
    static string Ask(string url, string local) { return Release.Ask(From == null ? url : new Uri(Path.Combine(From, local)).AbsoluteUri); }
    public void Look()
    {
        Looked = true; Newest = Wrong = link = null; parts = null; Size = 0;
        try
        {
            string api = "https://api.github.com/repos/" + Repo, own = "https://github.com/" + Repo + "/releases/download/";
            foreach (var r in Release.Parse<List<Dictionary<string, object>>>(Ask(api + "/releases?per_page=15", Key + ".json")).Where(r => !true.Equals(V(r, "draft")) && !true.Equals(V(r, "prerelease"))))
            {
                string tag = V(r, "tag_name") as string ?? "", v = Key == "anr" ? tag : tag.TrimStart('v'); var n = Numbers(v); if (n.Length == 0 || Key != "anr" && n[0] != Numbers(First)[0] || Newest != null && Compare(v, Newest) <= 0) continue;
                if (Folder == null)
                {
                    var a = ((IEnumerable)r["assets"]).Cast<Dictionary<string, object>>().FirstOrDefault(x => Regex.IsMatch(V(x, "name") as string ?? "", Asset, RegexOptions.IgnoreCase)); if (a == null) continue;
                    var d = Regex.Match(V(a, "digest") as string ?? "", "^sha256:([0-9a-fA-F]{64})$"); string at = V(a, "browser_download_url") as string; if (!d.Success || at == null || From == null && !at.StartsWith(own, StringComparison.OrdinalIgnoreCase)) continue;
                    link = at; sha = d.Groups[1].Value.ToUpperInvariant(); Size = Convert.ToInt64(a["size"]);
                }
                Newest = v;
            }
            if (Newest == null) { Wrong = "Its page lists no version Potato can use."; return; }
            if (Folder == null || !Newer) return;
            string raw = "https://raw.githubusercontent.com/" + Repo + "/"; var all = Release.Parse<List<Dictionary<string, object>>>(Ask(api + "/contents/" + Folder + "?ref=v" + Newest, Key + "-files.json")); parts = new List<string[]>();
            foreach (var f in Files) { var x = all.FirstOrDefault(y => (V(y, "name") as string) == f); string at = x == null ? null : V(x, "download_url") as string; if (at == null || From == null && !at.StartsWith(raw, StringComparison.OrdinalIgnoreCase)) { parts = null; Wrong = Newest + " is out, but its files have changed. A later Potato can use it."; Newest = null; return; } parts.Add(new[] { f, at, V(x, "sha") as string }); Size += Convert.ToInt64(x["size"]); }
        }
        catch (Exception e) { App.Log("graphics files " + Key + ": " + e.Message); Newest = null; Wrong = e.Message.Contains("403") || e.Message.Contains("429") ? "GitHub wants a pause. Try again in an hour." : "Its page did not answer."; }
    }

    public string Backup { get { string d = Path.Combine(Backups, Key); return File.Exists(Path.Combine(d, "version.txt")) ? d : null; } }
    public void Get(Action<double> at)
    {
        string dir = Path.Combine(App.LogsDir, "graphics"), made = Path.Combine(dir, "new"); if (Directory.Exists(dir)) Directory.Delete(dir, true); Directory.CreateDirectory(made); string now = Version;
        try
        {
            if (Files == null) { Save(now); var p = new Parts(); if (Key == "anr") p.GetAnr(link, sha, at); else p.GetOpti(link, sha, at); }
            else
            {
                string pack = Path.Combine(dir, "fetched");
                if (parts != null) for (int i = 0; i < parts.Count; i++) { int n = i; string to = Path.Combine(made, parts[i][0]); new Parts().Fetch(parts[i][1], to, null, x => at((n + x) / parts.Count)); if (!Blob(to).Equals(parts[i][2], StringComparison.OrdinalIgnoreCase)) throw new InvalidDataException(parts[i][0] + " is not the file its maker lists, so it was not kept."); }
                else
                {
                    new Parts().Fetch(link, pack, sha, at);
                    using (var z = ZipFile.OpenRead(pack)) foreach (var f in Files) { string n = "bin/" + (Key == "streamline" ? "x64/" : "") + Path.GetFileName(f); var e = z.Entries.FirstOrDefault(x => { string y = x.FullName.Replace('\\', '/'); return y.Equals(n, StringComparison.OrdinalIgnoreCase) || y.EndsWith("/" + n, StringComparison.OrdinalIgnoreCase); }); if (e == null) throw new InvalidDataException(n + " is not in the archive."); e.ExtractToFile(Path.Combine(made, Path.GetFileName(f)), true); }
                }
                foreach (var f in Files) if (!Signed(Path.Combine(made, Path.GetFileName(f)), Signer)) throw new InvalidDataException(Path.GetFileName(f) + " does not have a valid signature of its maker, so it was not kept.");
                Save(now); try { foreach (var f in Files) { Directory.CreateDirectory(Path.GetDirectoryName(At(f))); File.Copy(Path.Combine(made, Path.GetFileName(f)), At(f), true); } } catch { Undo(); throw; }
            }
            App.Put("parts", Key, Newest); App.Log("graphics files: " + Name + " " + now + " -> " + Newest);
        }
        finally { try { Directory.Delete(dir, true); } catch (Exception) { } }
    }
    /// Keeps the version in use, one per maker.
    void Save(string now)
    {
        string d = Path.Combine(Backups, Key); if (Directory.Exists(d)) Directory.Delete(d, true); Directory.CreateDirectory(d);
        if (Files != null) { foreach (var f in Files) if (File.Exists(At(f))) File.Copy(At(f), Path.Combine(d, Path.GetFileName(f)), true); }
        else if (Directory.Exists(Home)) foreach (var f in Directory.GetFiles(Home, "*", SearchOption.AllDirectories)) { string to = Path.Combine(d, "files", f.Substring(Home.Length).TrimStart('\\')); Directory.CreateDirectory(Path.GetDirectoryName(to)); File.Copy(f, to, true); }
        File.WriteAllText(Path.Combine(d, "version.txt"), now);
    }
    public void Undo()
    {
        string d = Backup; if (d == null) return; string v = File.ReadAllText(Path.Combine(d, "version.txt")).Trim();
        if (Files != null) { foreach (var f in Files) { string b = Path.Combine(d, Path.GetFileName(f)); if (File.Exists(b)) File.Copy(b, At(f), true); } }
        else { string b = Path.Combine(d, "files"); if (Directory.Exists(b)) { if (Directory.Exists(Home)) Directory.Delete(Home, true); foreach (var f in Directory.GetFiles(b, "*", SearchOption.AllDirectories)) { string to = Path.Combine(Home, f.Substring(b.Length).TrimStart('\\')); Directory.CreateDirectory(Path.GetDirectoryName(to)); File.Copy(f, to, true); } } }
        App.Put("parts", Key, v); File.Delete(Path.Combine(d, "version.txt")); App.Log("graphics files: " + Name + " back to " + v);
    }

    /// The checksum Git gives a file.
    static string Blob(string file)
    {
        using (var h = SHA1.Create()) using (var s = File.OpenRead(file))
        {
            var head = Encoding.ASCII.GetBytes("blob " + s.Length + "\0"); h.TransformBlock(head, 0, head.Length, null, 0); var b = new byte[1 << 17]; int n; while ((n = s.Read(b, 0, b.Length)) > 0) h.TransformBlock(b, 0, n, null, 0);
            h.TransformFinalBlock(b, 0, 0); return BitConverter.ToString(h.Hash).Replace("-", "");
        }
    }
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct FileInfo_ { public int Size; public string Path; public IntPtr Handle, Subject; }
    [StructLayout(LayoutKind.Sequential)] struct Trust { public int Size; public IntPtr Policy, Sip; public int Ui, Revocation, Union; public IntPtr File; public int Action; public IntPtr State, Url; public int Flags, Context; public IntPtr Settings; }
    [DllImport("wintrust.dll", ExactSpelling = true)] static extern int WinVerifyTrust(IntPtr window, [MarshalAs(UnmanagedType.LPStruct)] Guid action, ref Trust data);
    /// Whether Windows finds the file's signature valid and it is of `who`.
    public static bool Signed(string file, string who)
    {
        var i = new FileInfo_ { Size = Marshal.SizeOf(typeof(FileInfo_)), Path = file }; IntPtr p = Marshal.AllocHGlobal(i.Size);
        try
        {
            Marshal.StructureToPtr(i, p, false); var t = new Trust { Size = Marshal.SizeOf(typeof(Trust)), Ui = 2, Union = 1, File = p, Action = 0, Flags = 0x1000 }; // no window, no question to the network
            if (WinVerifyTrust(new IntPtr(-1), new Guid("00AAC56B-CD44-11d0-8CC2-00C04FC295EE"), ref t) != 0) return false;
            using (var c = new X509Certificate2(X509Certificate.CreateFromSignedFile(file))) return c.Subject.IndexOf("O=" + who, StringComparison.OrdinalIgnoreCase) >= 0 || c.Subject.IndexOf("CN=" + who, StringComparison.OrdinalIgnoreCase) >= 0;
        }
        catch (Exception) { return false; }
        finally { Marshal.DestroyStructure(p, typeof(FileInfo_)); Marshal.FreeHGlobal(p); }
    }
}
