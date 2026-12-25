// Potato - new versions. The newest release of Potato's own page on GitHub is compared with this version. Nothing about the
// player is sent. An update is installed only when the player says so, and only if its SHA-256 is the one GitHub lists for it.
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Web.Script.Serialization;

class Release
{
    const string Repo = "potatogamersauce/potato-launcher", File_ = "Potato-Setup.exe";
    public static string From; // only for trying this out: another address for the list of releases
    public string Version, Setup, Sha; public long Size;
    public string Page { get { return "https://github.com/" + Repo + "/releases/tag/v" + Version; } }
    public static bool Wanted { get { return App.Get("potato", "check_updates", "1") == "1"; } }

    /// The newest release if it is newer than this version, else null.
    public static Release Look()
    {
        ServicePointManager.SecurityProtocol |= (SecurityProtocolType)3072; var q = WebRequest.Create(From ?? "https://api.github.com/repos/" + Repo + "/releases/latest"); q.Timeout = 15000;
        var w = q as HttpWebRequest; if (w != null) { w.UserAgent = "Potato"; w.Accept = "application/vnd.github+json"; w.ReadWriteTimeout = 15000; }
        string text; using (var a = q.GetResponse()) using (var s = new StreamReader(a.GetResponseStream())) text = s.ReadToEnd();
        return Read(text);
    }
    static Release Read(string text)
    {
        var j = new JavaScriptSerializer { MaxJsonLength = 8 << 20 }.Deserialize<Dictionary<string, object>>(text); object o; string tag = j.TryGetValue("tag_name", out o) ? o as string : null;
        var m = Regex.Match(tag ?? "", @"^v?(\d+\.\d+(\.\d+)?)$"); if (!m.Success) throw new InvalidDataException("The newest release has no version Potato can read.");
        var r = new Release { Version = m.Groups[1].Value }; if (new Version(r.Version) <= new Version(App.Version)) return null;
        foreach (var x in ((IEnumerable)j["assets"]).Cast<Dictionary<string, object>>().Where(x => (string)x["name"] == File_))
        {
            string at = x["browser_download_url"] as string, sum = x.TryGetValue("digest", out o) ? o as string : null; var d = Regex.Match(sum ?? "", "^sha256:([0-9a-fA-F]{64})$");
            if (d.Success && at != null && (From != null || at.StartsWith("https://github.com/" + Repo + "/releases/download/", StringComparison.Ordinal))) { r.Setup = at; r.Sha = d.Groups[1].Value.ToUpperInvariant(); r.Size = Convert.ToInt64(x["size"]); }
        }
        return r;
    }
    /// Gets the installer and checks it. It returns where the file is.
    public string Get(Action<double> at)
    {
        string dir = Path.Combine(App.LogsDir, "update"), to = Path.Combine(dir, File_); Directory.CreateDirectory(dir); File.Delete(to);
        try { new Parts().Fetch(Setup, to, Sha, at); } catch { File.Delete(to); throw; } return to;
    }
    /// Starts the installer. It waits until this program is gone, updates this folder and opens Potato again.
    public static void Install(string setup) { Process.Start(new ProcessStartInfo(setup, "--silent --no-links --open --wait=" + Process.GetCurrentProcess().Id + " \"--to=" + App.Root + "\"") { UseShellExecute = false, WorkingDirectory = Path.GetTempPath() }); }
    public static void Tidy() { try { string d = Path.Combine(App.LogsDir, "update"); if (Directory.Exists(d)) Directory.Delete(d, true); } catch (Exception) { } }
}
