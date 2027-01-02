// Potato 6.0.0 - Online Mod Browser & SHA-256 Catalog Installer.
// Connects only to HTTPS GitHub releases and user-added HTTPS JSON mod catalogs.
// Every downloaded archive/file must pass SHA-256 verification and never touches the game folder.
using System;
using System.Collections;
using System.Collections.Generic;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Net;
using System.Text.RegularExpressions;

class StoreMod
{
    public string Id = "", Title = "", Author = "", Summary = "", Source = "", Version = "", License = "", Category = "Gameplay";
    public string Repo;      // GitHub owner/name (for built-in open-source mods)
    public string FileName;  // Expected .asi / .dll filename
    public string DownloadUrl, Sha256, Homepage, ImageUrl, DetailUrl;
    public bool IsCommunitySite;
    public long Size;
    public bool CanInstall { get { return !string.IsNullOrEmpty(Repo) || (IsCommunitySite && !string.IsNullOrEmpty(DetailUrl)) || (!string.IsNullOrEmpty(DownloadUrl) && !string.IsNullOrEmpty(Sha256)); } }
    public bool Installed(string modsDir)
    {
        if (string.IsNullOrEmpty(FileName) || !Directory.Exists(modsDir)) return false;
        return File.Exists(Path.Combine(modsDir, FileName)) || File.Exists(Path.Combine(modsDir, FileName + ".off"));
    }
}

/// A package that can be fetched and checked.
class StorePackage { public string Url, Sha, Name, Version, From; public long Size; }

static class ModStore
{
    /// Only for trying things out (--store=folder): pages come from this folder and nothing is fetched.
    public static string Offline;

    // Verified open-source mods already trusted by Potato's updater (Plugins.cs).
    public static List<StoreMod> Featured()
    {
        return new List<StoreMod>
        {
            new StoreMod {
                Id = "kerosene", Title = "Kerosene + ViceHook", Author = "ACDevkit & 0x000NULL",
                License = "MIT", Source = "GitHub (built-in)", Category = "Scripts",
                Repo = "ACDevkit/Kerosene", FileName = "Kerosene.asi",
                Homepage = "https://github.com/ACDevkit/Kerosene/releases",
                ImageUrl = "https://avatars.githubusercontent.com/u/197009184?v=4",
                Summary = "Trainer menu in the game (F4). Comes with ViceHook, which other mods use."
            },
            new StoreMod {
                Id = "native-first-person", Title = "Native First Person", Author = "0xAuro",
                License = "GPL-3.0", Source = "GitHub (built-in)", Category = "Player",
                Repo = "0xAuro/NativeFirstPerson", FileName = "NativeFirstPerson.asi",
                Homepage = "https://github.com/0xAuro/NativeFirstPerson/releases",
                Summary = "First-person camera on foot and in vehicles."
            },
            new StoreMod {
                Id = ModInstall.Vise, Title = "VISE Script Loader", Author = "letilav0",
                License = "Open source", Source = "GitHub (built-in)", Category = "Tools",
                Repo = "letilav0/VISE", FileName = "vise_core.dll",
                Homepage = "https://github.com/letilav0/VISE/releases",
                Summary = "Runs script mods (.luau). Many mods on the site need it."
            }
        };
    }

    public static List<string> CatalogUrls()
    {
        string raw = App.Get("mods", "catalogs", "");
        return raw.Split(new[] { ';', '\n', '\r' }, StringSplitOptions.RemoveEmptyEntries)
            .Select(s => s.Trim())
            .Where(IsHttps)
            .Distinct(StringComparer.OrdinalIgnoreCase)
            .ToList();
    }

    public static bool IsHttps(string url)
    {
        Uri u;
        return Uri.TryCreate((url ?? "").Trim(), UriKind.Absolute, out u) && u.Scheme == Uri.UriSchemeHttps;
    }

    public static bool AddCatalog(string url)
    {
        url = (url ?? "").Trim();
        if (!IsHttps(url)) return false;
        var list = CatalogUrls();
        if (!list.Any(x => x.Equals(url, StringComparison.OrdinalIgnoreCase))) list.Add(url);
        App.Put("mods", "catalogs", string.Join(";", list));
        return true;
    }

    public static void RemoveCatalog(string url)
    {
        var list = CatalogUrls().Where(x => !x.Equals(url, StringComparison.OrdinalIgnoreCase)).ToList();
        App.Put("mods", "catalogs", string.Join(";", list));
    }

    static string Str(Dictionary<string, object> d, string k)
    {
        object o; return d != null && d.TryGetValue(k, out o) && o != null ? Convert.ToString(o) : "";
    }

    public static List<StoreMod> LoadCatalog(string url, out string catalogName, out string error)
    {
        catalogName = url; error = null;
        var result = new List<StoreMod>();
        try
        {
            ServicePointManager.SecurityProtocol |= (SecurityProtocolType)3072;
            string json = Release.Ask(url);
            if ((json ?? "").TrimStart().StartsWith("<")) { error = "URL returned a web page (HTML), not a JSON mod catalog."; return result; }
            var root = Release.Parse<Dictionary<string, object>>(json);
            if (root == null) { error = "Catalog is not valid JSON."; return result; }
            string name = Str(root, "name");
            if (name != "") catalogName = name;
            object modsObj;
            if (!root.TryGetValue("mods", out modsObj) || !(modsObj is IEnumerable)) { error = "Catalog has no mods list."; return result; }
            Uri baseUri = new Uri(url);
            foreach (var item in (IEnumerable)modsObj)
            {
                var d = item as Dictionary<string, object>; if (d == null) continue;
                string id = Str(d, "id"), title = Str(d, "title");
                if (id == "" || title == "") continue;
                string dl = Str(d, "download_url"), sha = Str(d, "sha256").ToUpperInvariant();
                string home = Str(d, "homepage"), fn = Str(d, "file_name");
                string img = Str(d, "image_url"); if (img == "") img = Str(d, "thumbnail"); if (img == "") img = Str(d, "icon");
                string cat = Str(d, "category"); if (cat == "") cat = "Gameplay";
                if (dl != "" && !Uri.IsWellFormedUriString(dl, UriKind.Absolute))
                {
                    Uri resolved;
                    if (Uri.TryCreate(baseUri, dl, out resolved) && resolved.Scheme == Uri.UriSchemeHttps) dl = resolved.AbsoluteUri;
                    else dl = "";
                }
                else if (dl != "" && !IsHttps(dl)) dl = "";
                if (img != "" && !IsHttps(img))
                {
                    Uri resolvedImg;
                    if (Uri.TryCreate(baseUri, img, out resolvedImg) && resolvedImg.Scheme == Uri.UriSchemeHttps) img = resolvedImg.AbsoluteUri;
                    else img = "";
                }
                if (home != "" && !IsHttps(home)) home = "";
                if (!Regex.IsMatch(sha, "^[0-9A-F]{64}$")) sha = "";
                long sz = 0; object so; if (d.TryGetValue("size", out so) && so != null) long.TryParse(Convert.ToString(so), out sz);
                if (fn == "" && dl != "")
                {
                    try { fn = Path.GetFileName(new Uri(dl).LocalPath); } catch { }
                }
                result.Add(new StoreMod {
                    Id = id, Title = title, Author = Str(d, "author"), Summary = Str(d, "summary"),
                    Version = Str(d, "version"), License = Str(d, "license"), Source = catalogName, Category = cat,
                    DownloadUrl = dl, Sha256 = sha, Homepage = home, ImageUrl = img, FileName = fn, Size = sz
                });
            }
        }
        catch (Exception e)
        {
            App.Log("mod catalog " + url + ": " + e.Message);
            error = e.Message;
        }
        return result;
    }

    static string FetchText(string url, int timeoutMs = 10000)
    {
        if (Offline != null) return File.ReadAllText(Path.Combine(Offline, Regex.Replace(new Uri(url).PathAndQuery.Trim('/'), "[^a-zA-Z0-9]+", "-") + ".html"));
        ServicePointManager.SecurityProtocol |= (SecurityProtocolType)3072;
        var req = (HttpWebRequest)WebRequest.Create(url);
        req.Method = "GET";
        req.Timeout = timeoutMs;
        req.ReadWriteTimeout = timeoutMs;
        req.AutomaticDecompression = DecompressionMethods.GZip | DecompressionMethods.Deflate;
        req.UserAgent = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Potato-Launcher/" + App.Version;
        using (var resp = (HttpWebResponse)req.GetResponse())
        using (var sr = new StreamReader(resp.GetResponseStream(), System.Text.Encoding.UTF8))
            return sr.ReadToEnd();
    }

    static string CleanHtml(string raw)
    {
        if (string.IsNullOrEmpty(raw)) return "";
        string s = Regex.Replace(raw, "<[^>]+>", " ");
        s = WebUtility.HtmlDecode(s);
        return Regex.Replace(s, @"\s+", " ").Trim();
    }

    public class ModDetails
    {
        public string Description = "", InstallNotes = "", DownloadPageUrl = "";
        public List<string> Screenshots = new List<string>();
    }

    public static readonly string[] SiteCategories = { "scripts", "tools", "graphics", "vehicles", "weapons", "player", "maps", "paintings", "various" };

    public static string CategoryLabel(string slug)
    {
        if (string.IsNullOrEmpty(slug)) return "Various";
        return char.ToUpperInvariant(slug[0]) + slug.Substring(1).ToLowerInvariant();
    }

    static List<StoreMod> ParseModCards(string html, string catSlug, string catLabel)
    {
        var list = new List<StoreMod>();
        var parts = Regex.Split(html, "(?=<div class=\"jet-listing-grid__item\\b)");
        foreach (var part in parts)
        {
            if (!part.StartsWith("<div class=\"jet-listing-grid__item", StringComparison.OrdinalIgnoreCase)) continue;
            var pm = Regex.Match(part, "data-post-id=\"(\\d+)\"");
            var am = Regex.Match(part, "<a[^>]+href=\"(https://gta6-mods\\.fr/en/[^\"/#?]+/)\"", RegexOptions.IgnoreCase);
            if (!pm.Success || !am.Success) continue;
            string postId = pm.Groups[1].Value;
            string detail = am.Groups[1].Value;
            var imgM = Regex.Match(part, "<img[^>]+(?:data-src|src)=\"(https://img\\.gta6-mods\\.fr/[^\"]+)\"", RegexOptions.IgnoreCase);
            string img = imgM.Success ? WebUtility.HtmlDecode(imgM.Groups[1].Value) : "";
            var titleM = Regex.Match(part, "mod-title[^>]*>.*?<h3[^>]*>(.*?)</h3>", RegexOptions.Singleline | RegexOptions.IgnoreCase);
            string title = titleM.Success ? CleanHtml(titleM.Groups[1].Value) : "";
            if (title == "")
            {
                var altM = Regex.Match(part, "<img[^>]+alt=\"([^\"]+)\"", RegexOptions.IgnoreCase);
                title = altM.Success ? CleanHtml(altM.Groups[1].Value) : "";
            }
            if (title == "") continue;
            var verM = Regex.Match(part, "mod-version[^>]*>.*?<div[^>]*>(.*?)</div>", RegexOptions.Singleline | RegexOptions.IgnoreCase);
            string ver = verM.Success ? CleanHtml(verM.Groups[1].Value) : "";
            var authM = Regex.Match(part, "class=\"user-profile-link\"[^>]*>(.*?)</a>", RegexOptions.Singleline | RegexOptions.IgnoreCase);
            string auth = authM.Success ? CleanHtml(authM.Groups[1].Value) : "";
            list.Add(new StoreMod {
                Id = "g6m-" + postId,
                Title = title,
                Author = auth,
                Version = ver,
                Category = catLabel,
                Source = "gta6-mods.fr",
                Homepage = detail,
                DetailUrl = detail,
                ImageUrl = img,
                Summary = "",
                IsCommunitySite = true
            });
        }
        return list;
    }

    /// Loads a specific page (1-based) of a single gta6-mods.fr category for infinite scroll pagination.
    public static List<StoreMod> LoadGta6ModsFrPage(string categorySlug, int page, out bool hasMore, out string error)
    {
        hasMore = false; error = null;
        try
        {
            string url = page <= 1
                ? "https://gta6-mods.fr/en/categories/" + categorySlug + "/"
                : "https://gta6-mods.fr/en/categories/" + categorySlug + "/page/" + page + "/";
            string html = FetchText(url, 10000);
            var list = ParseModCards(html, categorySlug, CategoryLabel(categorySlug));
            var pm = Regex.Match(html, "data-pages=\"(\\d+)\"");
            int totalPages = pm.Success ? int.Parse(pm.Groups[1].Value) : (list.Count >= 12 ? page + 1 : page);
            hasMore = page < totalPages && list.Count > 0;
            return list;
        }
        catch (Exception e) { error = e.Message; return new List<StoreMod>(); }
    }

    /// The newest mods, from the site's front page.
    public static List<StoreMod> LoadLatest(out string error)
    {
        error = null;
        try { var list = Newest(FetchText("https://gta6-mods.fr/en/", 20000)); if (list.Count == 0) error = "no newest mods on the front page"; return list; }
        catch (Exception e) { error = e.Message; return new List<StoreMod>(); }
    }
    /// The cards between the heading "Latest mods" and the next section.
    static List<StoreMod> Newest(string html)
    {
        var head = Regex.Match(html, "<h[1-3][^>]*>(?:(?!</h[1-3]>).)*?Latest mods", RegexOptions.Singleline | RegexOptions.IgnoreCase); if (!head.Success) return new List<StoreMod>();
        string rest = html.Substring(head.Index + head.Length); var next = Regex.Match(rest, "<h2[ >]", RegexOptions.IgnoreCase); var seen = new HashSet<string>();
        return ParseModCards(next.Success ? rest.Substring(0, next.Index) : rest, "latest", "Latest").Where(m => seen.Add(m.Id)).ToList();
    }

    /// Live site-wide search on gta6-mods.fr/en/?s=<query>.
    public static List<StoreMod> SearchGta6ModsFr(string query, out string error)
    {
        error = null;
        if (string.IsNullOrWhiteSpace(query)) return new List<StoreMod>();
        try
        {
            string url = "https://gta6-mods.fr/en/?s=" + Uri.EscapeDataString(query.Trim());
            string html = FetchText(url, 10000);
            var list = ParseModCards(html, "search", "Search");
            var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            return list.Where(m => seen.Add(m.DetailUrl)).ToList();
        }
        catch (Exception e) { error = e.Message; return new List<StoreMod>(); }
    }

    /// Fetches rich mod details (full description, install notes, screenshot URLs, download page link).
    public static ModDetails LoadModDetails(string detailUrl, out string error)
    {
        error = null;
        var d = new ModDetails { DownloadPageUrl = detailUrl };
        if (string.IsNullOrEmpty(detailUrl) || !IsHttps(detailUrl)) { error = "Invalid mod URL."; return d; }
        try
        {
            string html = FetchText(detailUrl, 12000);
            var ogDesc = Regex.Match(html, "<meta[^>]+property=\"og:description\"[^>]+content=\"([^\"]+)\"", RegexOptions.IgnoreCase);
            var bodyM = Regex.Match(html, "data-(?:cdt-)?field=\"description\"[^>]*>(.*?)</div>", RegexOptions.Singleline | RegexOptions.IgnoreCase);
            if (bodyM.Success)
            {
                string raw = Regex.Replace(bodyM.Groups[1].Value, "</(p|div|li|br|h\\d)>", "\n", RegexOptions.IgnoreCase);
                d.Description = Regex.Replace(CleanHtml(raw.Replace("\n", " ||NL|| ")).Replace("||NL||", "\n"), @"\n\s*\n+", "\n\n").Trim();
            }
            if (string.IsNullOrWhiteSpace(d.Description) && ogDesc.Success)
                d.Description = WebUtility.HtmlDecode(ogDesc.Groups[1].Value).Trim();

            var instM = Regex.Match(html, "data-(?:cdt-)?field=\"installation\"[^>]*>(.*?)</div>", RegexOptions.Singleline | RegexOptions.IgnoreCase);
            if (instM.Success) d.InstallNotes = CleanHtml(instM.Groups[1].Value);

            var dlM = Regex.Match(html, "href=\"(https://gta6-mods\\.fr/en/[^\"/]+/telechargement/\\d+/[^\"]*)\"", RegexOptions.IgnoreCase);
            if (dlM.Success) d.DownloadPageUrl = WebUtility.HtmlDecode(dlM.Groups[1].Value);

            var seen = new HashSet<string>(StringComparer.OrdinalIgnoreCase);
            var imgs = Regex.Matches(html, "(https://img\\.gta6-mods\\.fr/images-mods/[^\"'\\s<>()]+\\.(?:webp|jpg|jpeg|png))", RegexOptions.IgnoreCase);
            foreach (Match im in imgs)
            {
                string u = WebUtility.HtmlDecode(im.Groups[1].Value);
                if (u.IndexOf("-480x270", StringComparison.OrdinalIgnoreCase) >= 0) continue; // prefer full-size gallery shots
                if (seen.Add(u)) d.Screenshots.Add(u);
                if (d.Screenshots.Count >= 8) break;
            }
            if (d.Screenshots.Count == 0)
            {
                foreach (Match im in imgs)
                {
                    string u = WebUtility.HtmlDecode(im.Groups[1].Value);
                    if (seen.Add(u)) d.Screenshots.Add(u);
                    if (d.Screenshots.Count >= 6) break;
                }
            }
        }
        catch (Exception e) { error = e.Message; }
        return d;
    }

    static string NormalizeKey(string s)
    {
        return Regex.Replace((s ?? "").ToLowerInvariant(), "[^a-z0-9]", "");
    }

    /// Whether a plugin in the mods folder is named like this mod, so it was put there by hand.
    public static bool LooksInstalled(StoreMod m, string modsDir)
    {
        string me = NormalizeKey(m.Title); if (me.Length < 4 || !Directory.Exists(modsDir)) return false;
        return Directory.GetFiles(modsDir).Select(f => Regex.Replace(Path.GetFileName(f), @"\.off$", "", RegexOptions.IgnoreCase)).Any(f => Regex.IsMatch(f, @"\.(asi|dll)$", RegexOptions.IgnoreCase) && NormalizeKey(Path.GetFileNameWithoutExtension(f)) == me);
    }
    public static string FileOf(StoreMod m) { string n = Path.GetFileName(string.IsNullOrEmpty(m.FileName) ? new Uri(m.DownloadUrl).LocalPath : m.FileName); return n == "" ? m.Id : n; }

    /// The newest release of a GitHub page, if it has one package that fits and GitHub lists its SHA-256. Null: none, or the player has to choose.
    public static StorePackage OnGitHub(string repo, string wanted, string title)
    {
        var all = Release.Parse<List<Dictionary<string, object>>>(Release.Ask("https://api.github.com/repos/" + repo + "/releases?per_page=10"));
        var rel = all.FirstOrDefault(r => !true.Equals(Get(r, "prerelease")) && !true.Equals(Get(r, "draft"))) ?? all.FirstOrDefault(r => !true.Equals(Get(r, "draft"))); if (rel == null || !(Get(rel, "assets") is IEnumerable)) return null;
        var files = ((IEnumerable)Get(rel, "assets")).OfType<Dictionary<string, object>>().Where(a => Regex.IsMatch(Str(a, "name"), wanted ?? @"\.(zip|7z|rar|asi|dll|lua|luau)$", RegexOptions.IgnoreCase) && (wanted != null || !Regex.IsMatch(Str(a, "name"), "linux|source|symbols|debug|sdk|macos", RegexOptions.IgnoreCase))).ToList();
        if (files.Count > 1) { string me = NormalizeKey(title); var near = files.Where(a => NormalizeKey(Str(a, "name")).Contains(me)).ToList(); files = near.Count == 1 ? near : new List<Dictionary<string, object>>(); } if (files.Count == 0) return null;
        string link = Str(files[0], "browser_download_url"); var d = Regex.Match(Str(files[0], "digest"), "^sha256:([0-9a-fA-F]{64})$"); if (!d.Success || !link.StartsWith("https://github.com/" + repo + "/releases/download/", StringComparison.OrdinalIgnoreCase)) return null;
        return new StorePackage { Url = link, Sha = d.Groups[1].Value.ToUpperInvariant(), Name = Str(files[0], "name"), Version = Str(rel, "tag_name").TrimStart('v', 'V'), From = "github.com/" + repo, Size = Convert.ToInt64(Get(files[0], "size") ?? 0L) };
    }
    static object Get(Dictionary<string, object> d, string k) { object o; return d.TryGetValue(k, out o) ? o : null; }

    /// The package of a mod on the site, if its page names a GitHub page called like the mod. Null: it has to be downloaded in the browser.
    public static StorePackage PackageOf(StoreMod m)
    {
        string html; try { html = FetchText(m.DetailUrl, 15000); } catch (Exception e) { App.Log("mod page " + m.DetailUrl + ": " + e.Message); return null; }
        string title = NormalizeKey(m.Title), slug = NormalizeKey(new Uri(m.DetailUrl).AbsolutePath.Trim('/').Split('/').Last()); var tools = new HashSet<string>(Featured().Select(f => f.Repo), StringComparer.OrdinalIgnoreCase); var pages = new List<string>();
        foreach (Match g in Regex.Matches(html, "https://github\\.com/([A-Za-z0-9-]+)/([A-Za-z0-9_.-]+)", RegexOptions.IgnoreCase))
        {
            string repo = Regex.Replace(g.Groups[2].Value.TrimEnd('.'), "\\.git$", ""), full = g.Groups[1].Value + "/" + repo, key = NormalizeKey(repo); if (key.Length < 4 || tools.Contains(full) || pages.Contains(full, StringComparer.OrdinalIgnoreCase)) continue;
            if (title.Contains(key) || key.Contains(title) && title.Length > 3 || slug.Contains(key)) pages.Add(full);
        }
        foreach (var p in pages) try { var got = OnGitHub(p, null, m.Title); if (got != null) return got; } catch (Exception e) { App.Log("mod release " + p + ": " + e.Message); }
        return null;
    }
}
