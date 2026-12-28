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
    public string Version, Setup, Sha; public long Size; public DateTime? Day;
    public string Page { get { return "https://github.com/" + Repo + "/releases/tag/v" + Version; } }
    public static bool Wanted { get { return App.Get("potato", "check_updates", "1") == "1"; } }

    /// The newest release if it is newer than this version, else null.
    public static Release Look() { var r = Read(Parse<Dictionary<string, object>>(Ask(From ?? "https://api.github.com/repos/" + Repo + "/releases/latest"))); return new Version(r.Version) > new Version(App.Version) ? r : null; }
    /// The versions before this one that can be put back, newest first. 5.0 is left out: it cannot look for updates, and its game can crash.
    public static List<Release> Earlier()
    {
        string at = From == null ? "https://api.github.com/repos/" + Repo + "/releases?per_page=50" : From.EndsWith("/latest") ? From.Substring(0, From.Length - 7) : From + "-list"; var all = new List<Release>();
        foreach (var j in Parse<List<Dictionary<string, object>>>(Ask(at)))
        {
            object o; if (j.TryGetValue("draft", out o) && true.Equals(o) || j.TryGetValue("prerelease", out o) && true.Equals(o)) continue;
            try { all.Add(Read(j)); } catch (InvalidDataException) { } // a release that is no version of Potato
        }
        return all.Where(r => r.Setup != null && new Version(r.Version) < new Version(App.Version) && new Version(r.Version) >= new Version(5, 0, 1)).OrderByDescending(r => new Version(r.Version)).ToList();
    }
    internal static T Parse<T>(string text) { return new JavaScriptSerializer { MaxJsonLength = 8 << 20 }.Deserialize<T>(text); }
    internal static string Ask(string url)
    {
        ServicePointManager.SecurityProtocol |= (SecurityProtocolType)3072; var q = WebRequest.Create(url); q.Timeout = 15000;
        var w = q as HttpWebRequest; if (w != null) { w.UserAgent = "Potato"; w.Accept = "application/vnd.github+json"; w.ReadWriteTimeout = 15000; }
        using (var a = q.GetResponse()) using (var s = new StreamReader(a.GetResponseStream())) return s.ReadToEnd();
    }
    static Release Read(Dictionary<string, object> j)
    {
        object o; string tag = j.TryGetValue("tag_name", out o) ? o as string : null;
        var m = Regex.Match(tag ?? "", @"^v?(\d+\.\d+(\.\d+)?)$"); if (!m.Success) throw new InvalidDataException("The release has no version Potato can read.");
        var r = new Release { Version = m.Groups[1].Value }; DateTime day; if (j.TryGetValue("published_at", out o) && DateTime.TryParse(o as string, System.Globalization.CultureInfo.InvariantCulture, System.Globalization.DateTimeStyles.AssumeUniversal, out day)) r.Day = day;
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
