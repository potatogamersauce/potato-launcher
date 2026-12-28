// Potato - the upscaling files of NVIDIA, Intel and AMD.
// They belong to those companies, so Potato does not carry them. It gets them from their own pages when the player agrees,
// and keeps a file only when its SHA-256 is the expected one. Addresses and checksums are those the original engine uses.
using System;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Security.Cryptography;
using System.Text.RegularExpressions;
using System.Threading;

class Parts
{
    class Item { public string Dir, Name, Sha, From; } // From: the address after the pack's base, or the name inside its archive
    class Pack { public string Maker, What, Base, Zip, ZipSha; public Item[] Items; public Func<Card, bool> For; }
    static Item I(string dir, string name, string from, string sha) { return new Item { Dir = dir, Name = name, From = from, Sha = sha }; }
    static readonly Pack[] packs =
    {
        new Pack { Maker = "Intel", What = "XeSS", For = c => true, Zip = "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip", ZipSha = "88B8A373F30E33F3558A77A93E634F11B8132FC3047EA1A8EDEEAD32B8471990", Items = new[] {
            I("xess", "libxess.dll", "bin/libxess.dll", "251659DD84A3E84DE67C886A4186E01F3ECA49B00641906FE38BB6B807E5D5B7"), I("xess", "libxess_fg.dll", "bin/libxess_fg.dll", "EC5E0C65E075570C6EDE72618BB666D0BE0C2E10B2EA9762C0FE8CB8E375AB27"),
            I("xess", "libxell.dll", "bin/libxell.dll", "D2030DCD694FDA8F2EC7E044B13E6DB8F0B56D4BA9113A5EFAD334E3F3DED8C7"), I("xess", "LICENSE.txt", "LICENSE.txt", "784BE42C39A4A4D03CF85D88E15E59D75828FCA773CE45B8DBFFFBD7EAF208DF") } },
        new Pack { Maker = "AMD", What = "FSR", For = c => true, Base = "https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK/raw/7539ae8b6568ad29ed78a753404351daf3b5cca7/Kits/FidelityFX/", Items = new[] {
            I("fsr", "amd_fidelityfx_loader_dx12.dll", "signedbin/amd_fidelityfx_loader_dx12.dll", "E2191D3C0828BE45EB8AFFD4E3EC0378F2293ADC345B772A7170EDCF3B021ECB"), I("fsr", "amd_fidelityfx_upscaler_dx12.dll", "signedbin/amd_fidelityfx_upscaler_dx12.dll", "AAD4FCCCCB29084A655F9A4F9F613BD22C8C03FB4A0F8840148CC6543B4CCACE"),
            I("fsr", "amd_fidelityfx_framegeneration_dx12.dll", "signedbin/amd_fidelityfx_framegeneration_dx12.dll", "E6843252F58B0341A0D80F6A20BC0D840643EE95BC48C22CAC08745344577BB6"), I("fsr", "LICENSE.md", "docs/license.md", "32357259B965D6A8001E9E508BA60EDA6034027C5923A7D226FFBAFF813C2BFB") } },
        new Pack { Maker = "NVIDIA", What = "DLSS", For = c => c.Rtx, Base = "https://github.com/NVIDIA/DLSS/raw/9981c6350dc58c0ce21f024fd65e31e851c31689/", Items = new[] {
            I("dlss", "nvngx_dlss.dll", "lib/Windows_x86_64/rel/nvngx_dlss.dll", "D00B5B0AB29C3CA101B70C3A5ECB3A01B7EF33766A3383A28A18623083E6123E"), I("dlss", "nvngx_dlssd.dll", "lib/Windows_x86_64/rel/nvngx_dlssd.dll", "B49435AE346F227FEAFE7BBE937D88277EA0EE7323975EC06488F377FDB46CEE"),
            I("dlss", "LICENSE.txt", "LICENSE.txt", "D4216E39EBEF5F9B50A6712EBB37BEEB5379862A67733A9999C651F21592AAF0") } },
        new Pack { Maker = "NVIDIA", What = "DLSS frame generation", For = c => c.Rtx && Regex.IsMatch(c.Name, @"RTX [45]\d\d\d"), Zip = "https://github.com/NVIDIA-RTX/Streamline/releases/download/v2.14.16/streamline-sdk-v2.14.16.zip", ZipSha = "32041E51DB0CAB709A271B72A352281B690C2ABBD669A827809401A5DD23956B", Items = new[] {
            I("dlss", "nvngx_dlssg.dll", "bin/x64/nvngx_dlssg.dll", "8D59D49B36410DD6B62FEF2503A5871D347415BD85D943FA0848563A95DD50C7"), I("streamline", "sl.interposer.dll", "bin/x64/sl.interposer.dll", "B1D7395AEBD7B9722841D64DCF7433680020B6A8E421F851C16D5BA0C2182EDF"),
            I("streamline", "sl.common.dll", "bin/x64/sl.common.dll", "38EEA3B4209AFC455636EA372B5933D65FCC13BECEC6C84D101DCFC4D8648F75"), I("streamline", "sl.dlss_g.dll", "bin/x64/sl.dlss_g.dll", "3ED9538DF724993BEA8A050195A6A78B9C8C8A566D5B05ADE477AAB3C390E90F"),
            I("streamline", "sl.reflex.dll", "bin/x64/sl.reflex.dll", "443577E869352436FF7EC8F4D9C90418D3E95368436CE219261E0F4F07A38122"), I("streamline", "sl.pcl.dll", "bin/x64/sl.pcl.dll", "5698C38E722318681F215C9FE68E45B9BEDD51378ACC699D8EEE26E961E57770"),
            I("streamline", "license.txt", "license.txt", "7B6F23E7D6F3AD6292F9308D2B42CDC3D82AE4E9B2ABB55F230279D83BEDD43D") } },
    };
    static string At(Item i) { return Path.Combine(App.EngineDir(App.Mode), i.Dir, i.Name); }
    static List<Pack> Wanted() { var c = Hardware.Best(); return packs.Where(p => c == null ? p.Maker != "NVIDIA" : p.For(c)).Where(p => p.Items.Any(i => i.Name.EndsWith(".dll") && !File.Exists(At(i)))).ToList(); }
    /// What this card still needs, such as "XeSS from Intel and FSR from AMD". Null when everything is there.
    public static string Missing() { var w = Wanted().Select(p => p.What + " from " + p.Maker).ToArray(); return w.Length == 0 ? null : w.Length == 1 ? w[0] : string.Join(", ", w.Take(w.Length - 1)) + " and " + w.Last(); }

    // ---- OptiScaler, only for players who switch it on: https://github.com/optiscaler/OptiScaler, GPL-3.0
    public const string OptiVersion = "0.9.5"; const string OptiFrom = "https://github.com/optiscaler/OptiScaler/releases/download/v0.9.5/Optiscaler_0.9.5-final.20261116.7z", OptiSha = "77E3ED76BED04E1FB32BACB5A72799FF172F3DA22ED5231C0CF3E84FE6761662";
    public static string OptiDir { get { return Path.Combine(App.EngineDir(App.Mode), "optiscaler"); } }
    public static bool OptiOn { get { return App.Config.Get("fast", "LARP_OPTISCALER") == "1" && !AnrOn; } }
    public static bool OptiMissing { get { return OptiOn && !File.Exists(Path.Combine(OptiDir, "OptiScaler.dll")); } }
    /// Fetches OptiScaler instead of the makers' files.
    public bool Opti;
    public void GetOpti(string from = OptiFrom, string sha = OptiSha, Action<double> at = null)
    {
        App.Log("fetching OptiScaler " + OptiVersion); Directory.CreateDirectory(App.LogsDir); string pack = Path.Combine(App.LogsDir, "fetch.7z"), made = OptiDir + ".new";
        try
        {
            Fetch(from, pack, sha, at ?? (x => Tell("OptiScaler", x))); if (Directory.Exists(made)) Directory.Delete(made, true); Directory.CreateDirectory(made);
            // .NET cannot open this kind of archive, Windows' own tar can (Windows 11, and 10 with its updates).
            string tar = Path.Combine(Environment.SystemDirectory, "tar.exe"); if (!File.Exists(tar)) throw new InvalidOperationException("this Windows has no tar.exe to unpack it.");
            using (var p = System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo(tar, "-xf \"" + pack + "\" -C \"" + made + "\"") { UseShellExecute = false, CreateNoWindow = true })) { if (!p.WaitForExit(180000)) { p.Kill(); throw new TimeoutException("unpacking took too long."); } if (p.ExitCode != 0) throw new InvalidDataException("this Windows could not unpack it. Unpack OptiScaler " + OptiVersion + " yourself into " + App.Shown(OptiDir) + "."); }
            if (!File.Exists(Path.Combine(made, "OptiScaler.dll"))) throw new InvalidDataException("OptiScaler.dll is not in the archive.");
            string had = Path.Combine(OptiDir, "OptiScaler.ini"); if (File.Exists(had)) File.Copy(had, Path.Combine(made, "OptiScaler.ini"), true); // the player's own choices stay
            if (Directory.Exists(OptiDir)) Directory.Delete(OptiDir, true); Directory.Move(made, OptiDir);
        }
        finally { File.Delete(pack); if (Directory.Exists(made)) Directory.Delete(made, true); }
    }

    // ---- ANR frame generation, only for players who switch it on: https://github.com/apex-compute/ANR. Its package has
    // the build of OptiScaler (GPL-3.0) it needs, which answers the game's DLSS frame generation with it. Potato
    // never carries it. It has a folder of its own, apart from the player's OptiScaler.
    public const string AnrVersion = "FG-V.B20"; const string AnrFrom = "https://github.com/apex-compute/ANR/releases/download/FG-V.B20/anr-fg-V.B20-full.zip", AnrSha = "999E8B08AC177749880D75018BBE02F6D184730BBD3BB13B68633860BF491598";
    public static string AnrDir { get { return Path.Combine(App.EngineDir(App.Mode), "anr"); } }
    public static bool AnrOn { get { return App.Config.Get("fast", "LARP_ANR") == "1"; } }
    public static bool AnrMissing { get { return AnrOn && !File.Exists(Path.Combine(AnrDir, "OptiScaler.dll")); } }
    public bool Anr;
    public void GetAnr(string from = AnrFrom, string sha = AnrSha, Action<double> at = null)
    {
        App.Log("fetching ANR " + AnrVersion); Directory.CreateDirectory(App.LogsDir); string pack = Path.Combine(App.LogsDir, "fetch.zip"), made = AnrDir + ".new";
        try
        {
            Fetch(from, pack, sha, at ?? (x => Tell("ANR", x))); if (Directory.Exists(made)) Directory.Delete(made, true);
            // Its game files and licence only: its installer scripts are not needed.
            using (var z = ZipFile.OpenRead(pack)) foreach (var e in z.Entries)
                {
                    string f = e.FullName.Replace('\\', '/'); if (f.EndsWith("/") || f.Contains("..") || !f.StartsWith("game/") && !f.StartsWith("LICENSES/")) continue;
                    f = f == "game/dxgi.dll" ? "OptiScaler.dll" : f.StartsWith("game/OptiScaler/") ? f.Substring(16) : f.StartsWith("game/") ? f.Substring(5) : f; /* it looks for "custom" beside itself */ string to = Path.Combine(made, f.Replace('/', '\\')); Directory.CreateDirectory(Path.GetDirectoryName(to)); e.ExtractToFile(to, true);
                }
            if (!File.Exists(Path.Combine(made, "OptiScaler.dll"))) throw new InvalidDataException("the archive is not as expected.");
            if (Directory.Exists(AnrDir)) Directory.Delete(AnrDir, true); Directory.Move(made, AnrDir);
        }
        finally { File.Delete(pack); if (Directory.Exists(made)) Directory.Delete(made, true); }
    }

    public string Text = "Starting"; public double Part; public event Action Changed; public event Action<string> Ended; volatile bool stop; DateTime told;
    public void Stop() { stop = true; }
    public void Start()
    {
        new Thread(() =>
        {
            string wrong = null; try { if (Anr) GetAnr(); else if (Opti) GetOpti(); else Get(); } catch (Exception e) { App.Log("ERROR files: " + e); wrong = stop ? "" : (Anr ? "ANR" : Opti ? "OptiScaler" : "The upscaling files") + " could not be fetched: " + e.Message; }
            var h = Ended; if (h != null) h(wrong);
        }) { IsBackground = true, Name = "files" }.Start();
    }
    void Get()
    {
        var all = Wanted(); for (int n = 0; n < all.Count; n++)
        {
            var p = all[n]; int at = n; App.Log("fetching " + p.What + " from " + p.Maker); Directory.CreateDirectory(App.LogsDir);
            if (p.Zip != null)
            {
                string zip = Path.Combine(App.LogsDir, "fetch.zip");
                try
                {
                    Fetch(p.Zip, zip, p.ZipSha, x => Tell(p.What, (at + x) / all.Count));
                    using (var z = ZipFile.OpenRead(zip)) foreach (var i in p.Items)
                        {
                            var e = z.Entries.FirstOrDefault(x => { string f = x.FullName.Replace('\\', '/'); return f.Equals(i.From, StringComparison.OrdinalIgnoreCase) || f.EndsWith("/" + i.From, StringComparison.OrdinalIgnoreCase); });
                            if (e == null) throw new InvalidDataException(i.From + " is not in the archive."); Put(i, t => e.ExtractToFile(t, true));
                        }
                }
                finally { File.Delete(zip); }
            }
            else for (int k = 0; k < p.Items.Length; k++) { int j = k; var i = p.Items[k]; Put(i, t => Fetch(p.Base + i.From, t, i.Sha, x => Tell(p.What, (at + (j + x) / p.Items.Length) / all.Count))); }
        }
    }
    static void Put(Item i, Action<string> make)
    {
        string to = At(i), t = to + ".new"; Directory.CreateDirectory(Path.GetDirectoryName(to));
        try { make(t); Check(t, i.Sha, i.Name); File.Delete(to); File.Move(t, to); } finally { File.Delete(t); }
    }
    static void Check(string file, string sha, string name)
    {
        string is_; using (var s = File.OpenRead(file)) using (var h = SHA256.Create()) is_ = BitConverter.ToString(h.ComputeHash(s)).Replace("-", "");
        if (is_ != sha) throw new InvalidDataException(name + " is not the expected file, so it was not kept.");
    }
    public void Fetch(string from, string to, string sha, Action<double> at)
    {
        ServicePointManager.SecurityProtocol |= (SecurityProtocolType)3072; // TLS 1.2, which .NET Framework does not always choose itself
        var q = WebRequest.Create(from); q.Timeout = 30000; var w = q as HttpWebRequest; if (w != null) { w.UserAgent = "Potato"; w.ReadWriteTimeout = 30000; }
        using (var r = q.GetResponse()) using (var s = r.GetResponseStream()) using (var f = File.Create(to))
        {
            var b = new byte[1 << 17]; long done = 0, all = r.ContentLength; int n;
            while ((n = s.Read(b, 0, b.Length)) > 0) { if (stop) throw new OperationCanceledException(); f.Write(b, 0, n); done += n; if (all > 0) at((double)done / all); }
        }
        if (sha != null) Check(to, sha, Path.GetFileName(new Uri(from).LocalPath));
    }
    void Tell(string what, double part) { Part = part; Text = what + ", " + (int)(part * 100) + "%"; if ((DateTime.Now - told).TotalMilliseconds < 400) return; told = DateTime.Now; var h = Changed; if (h != null) h(); }
}
