// Potato - the Mod Browser page: shelves of mods, their state (installed or not), installing and removing.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;

partial class Launcher
{
    class Shelf { public string Key, Name, Wrong; public List<StoreMod> Mods = new List<StoreMod>(); public int Next = 1; public bool Loaded, Busy, More; }
    readonly List<Shelf> shelves = new List<Shelf>(); Shelf shelf; StoreMod detailMod, waitingFor; string storeWork, storeWorkId; int searchRun;
    DispatcherTimer searchLater, arrival;
    const string SearchKey = "?", MineKey = "installed", OwnKey = "catalogs", PicksKey = "picks", LatestKey = "latest";

    void WireBrowse()
    {
        Action<string, string> add = (k, n) => shelves.Add(new Shelf { Key = k, Name = n });
        add(LatestKey, "Latest"); add(PicksKey, "Recommended"); add(MineKey, "Installed"); foreach (var c in ModStore.SiteCategories) add(c, ModStore.CategoryLabel(c)); add(OwnKey, "My catalogs"); add(SearchKey, "Search");
        foreach (var s in shelves.Where(x => x.Key != SearchKey))
        {
            var it = s; var chip = new RadioButton { Content = s.Name, GroupName = "mcat", Style = (Style)Application.Current.Resources["Chip"], Tag = s.Key };
            chip.Checked += delegate { if (F<TextBox>("BrowseSearch").Text != "") F<TextBox>("BrowseSearch").Text = ""; ShowShelf(it); }; F<WrapPanel>("BrowseCats").Children.Add(chip);
        }
        F<Button>("BrowseRefresh").Click += delegate { if (shelf == null || shelf.Busy) return; shelf.Loaded = false; shelf.Next = 1; shelf.Mods.Clear(); ShowShelf(shelf); };
        F<Button>("BrowseLocal").Click += delegate { InstallFromFile(null); };
        F<Button>("BrowseSourcesOpen").Click += delegate { var b = F<Border>("BrowseSourcesBox"); b.Visibility = b.IsVisible ? Visibility.Collapsed : Visibility.Visible; };
        F<Button>("BrowseAdd").Click += delegate { string u = F<TextBox>("BrowseUrl").Text.Trim(); if (!ModStore.AddCatalog(u)) { Toast("Enter an address that starts with https://"); return; } F<TextBox>("BrowseUrl").Text = ""; var o = ShelfOf(OwnKey); o.Loaded = false; o.Mods.Clear(); Sources(); PickChip(OwnKey); };
        F<TextBox>("BrowseUrl").TextChanged += delegate { F<TextBlock>("BrowseUrlHint").Visibility = F<TextBox>("BrowseUrl").Text == "" ? Visibility.Visible : Visibility.Collapsed; };
        searchLater = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(600) }; searchLater.Tick += delegate { searchLater.Stop(); SearchStore(); };
        F<TextBox>("BrowseSearch").TextChanged += delegate { string q = F<TextBox>("BrowseSearch").Text; F<TextBlock>("BrowseSearchHint").Visibility = q == "" ? Visibility.Visible : Visibility.Collapsed; searchLater.Stop(); searchLater.Start(); };
        F<Button>("BrowseMore").Click += delegate { LoadShelf(); };
        F<ScrollViewer>("BrowseScroll").ScrollChanged += (o, e) => { if (e.VerticalChange > 0 && e.VerticalOffset >= F<ScrollViewer>("BrowseScroll").ScrollableHeight - 200) LoadShelf(); };
        F<ScrollViewer>("BrowseScroll").SizeChanged += (o, e) => { if (e.WidthChanged) Columns(); };
        F<Button>("DetailClose").Click += delegate { F<Border>("BrowseDetailOverlay").Visibility = Visibility.Collapsed; };
        F<Button>("DetailOpen").Click += delegate { if (detailMod != null && !string.IsNullOrEmpty(detailMod.Homepage)) Try(() => Process.Start(detailMod.Homepage)); };
        F<Button>("DetailInstall").Click += delegate { if (detailMod == null) return; var m = detailMod; F<Border>("BrowseDetailOverlay").Visibility = Visibility.Collapsed; ActOn(m); };
        F<Button>("WaitCancel").Click += delegate { StopWaiting(); }; F<Button>("WaitFile").Click += delegate { InstallFromFile(waitingFor); };
        arrival = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2) };
    }
    Shelf ShelfOf(string key) { return shelves.First(s => s.Key == key); }
    void PickChip(string key) { foreach (RadioButton r in F<WrapPanel>("BrowseCats").Children) if ((string)r.Tag == key) { if (r.IsChecked == true) ShowShelf(ShelfOf(key)); else r.IsChecked = true; } }
    void BrowsePage() { Sources(); if (shelf == null) PickChip(LatestKey); else RenderBrowse(); }
    void ShowShelf(Shelf s) { shelf = s; F<ScrollViewer>("BrowseScroll").ScrollToTop(); if (!s.Loaded) LoadShelf(); else RenderBrowse(); }
    void Columns() { F<System.Windows.Controls.Primitives.UniformGrid>("BrowseList").Columns = Math.Max(1, (int)((F<ScrollViewer>("BrowseScroll").ActualWidth - 10) / 250)); }

    /// Loads the next page of the shelf on screen. Only the shelf that is opened is fetched.
    void LoadShelf()
    {
        var s = shelf; if (s == null || s.Busy || s.Loaded && !s.More) return;
        if (s.Key == MineKey || s.Key == PicksKey) { s.Mods = s.Key == PicksKey ? ModStore.Featured() : Mine(); s.Loaded = s.Key == PicksKey; RenderBrowse(); return; }
        if (s.Key == SearchKey) return; s.Busy = true; s.Wrong = null; int page = s.Next; var urls = ModStore.CatalogUrls(); RenderBrowse();
        Task.Run(() =>
        {
            bool more = false; string err = null; List<StoreMod> got;
            if (s.Key == LatestKey) got = ModStore.LoadLatest(out err);
            else if (s.Key == OwnKey) { got = new List<StoreMod>(); foreach (var u in urls) { string n, e; got.AddRange(ModStore.LoadCatalog(u, out n, out e)); if (e != null) err = n + ": " + e; } }
            else got = ModStore.LoadGta6ModsFrPage(s.Key, page, out more, out err);
            return Tuple.Create(got, more, err);
        }).ContinueWith(t =>
        {
            s.Busy = false; s.Loaded = true; string err = t.IsFaulted ? t.Exception.GetBaseException().Message : t.Result.Item3;
            if (err != null) { App.Log("mod browser, " + s.Key + ": " + err); s.Wrong = err; }
            if (!t.IsFaulted) { var seen = new HashSet<string>(s.Mods.Select(m => m.Id)); s.Mods.AddRange(t.Result.Item1.Where(m => seen.Add(m.Id))); s.More = err == null && t.Result.Item2; if (err == null) s.Next = page + 1; }
            if (shelf == s) RenderBrowse();
        }, TaskScheduler.FromCurrentSynchronizationContext());
    }
    List<StoreMod> Mine()
    {
        var known = shelves.Where(s => s.Key != MineKey).SelectMany(s => s.Mods).Concat(ModStore.Featured()).GroupBy(m => m.Id).ToDictionary(g => g.Key, g => g.First()); var list = new List<StoreMod>();
        foreach (var r in ModInstall.All.Where(r => ModInstall.Find(r.Id) != null)) { StoreMod m; list.Add(known.TryGetValue(r.Id, out m) ? m : new StoreMod { Id = r.Id, Title = r.Title, Version = r.Version, Source = r.From, Category = "Installed", Homepage = ModStore.IsHttps(r.From) ? r.From : null }); }
        foreach (var m in ModStore.Featured()) if (StateOf(m) != State.None && !list.Any(x => x.Id == m.Id)) list.Add(m);
        return list;
    }
    void SearchStore()
    {
        string q = F<TextBox>("BrowseSearch").Text.Trim(); var s = ShelfOf(SearchKey); int run = ++searchRun;
        if (q.Length < 2) { if (shelf == s) { var c = F<WrapPanel>("BrowseCats").Children.OfType<RadioButton>().FirstOrDefault(r => r.IsChecked == true); if (c != null) ShowShelf(ShelfOf((string)c.Tag)); } return; }
        shelf = s; s.Mods.Clear(); s.Busy = true; s.Wrong = null; RenderBrowse();
        var near = shelves.Where(x => x != s).SelectMany(x => x.Mods).Concat(ModStore.Featured()).Where(m => (m.Title + " " + m.Author).IndexOf(q, StringComparison.OrdinalIgnoreCase) >= 0).ToList();
        Task.Run(() => { string err; var got = ModStore.SearchGta6ModsFr(q, out err); return Tuple.Create(got, err); }).ContinueWith(t =>
        {
            if (run != searchRun) return; s.Busy = false; s.Loaded = true; var seen = new HashSet<string>(); s.Mods = near.Concat(t.IsFaulted ? new List<StoreMod>() : t.Result.Item1).Where(m => seen.Add(m.Id)).ToList(); s.Wrong = t.IsFaulted ? "error" : t.Result.Item2; if (shelf == s) RenderBrowse();
        }, TaskScheduler.FromCurrentSynchronizationContext());
    }

    // ---- what a mod's card says --------------------------------------------------
    enum State { None, Installed, Newer, ByHand }
    State StateOf(StoreMod m)
    {
        var r = ModInstall.Find(m.Id); if (r != null) return m.Version != "" && r.Version != "" && m.Version != r.Version ? State.Newer : State.Installed;
        if (m.Id == ModInstall.Vise) return ModInstall.ViseHere ? State.ByHand : State.None;
        return m.Installed(ModsDir) || ModStore.LooksInstalled(m, ModsDir) ? State.ByHand : State.None;
    }
    void RenderBrowse()
    {
        if (shelf == null) return; if (shelf.Key == MineKey) shelf.Mods = Mine(); var host = F<System.Windows.Controls.Primitives.UniformGrid>("BrowseList"); host.Children.Clear(); Columns();
        foreach (var m in shelf.Mods) host.Children.Add(Tile(m));
        string say = shelf.Busy && shelf.Mods.Count == 0 ? "Loading..." : shelf.Wrong != null && shelf.Mods.Count == 0 ? "The mod site did not answer. Check your internet connection and press Refresh."
            : shelf.Mods.Count > 0 ? "" : shelf.Key == MineKey ? "Nothing installed yet." : shelf.Key == OwnKey ? "Add a catalog under Sources." : "No mods found.";
        F<TextBlock>("BrowseEmpty").Text = say; F<TextBlock>("BrowseEmpty").Visibility = say == "" ? Visibility.Collapsed : Visibility.Visible;
        var more = F<Button>("BrowseMore"); more.Visibility = shelf.Loaded && shelf.More ? Visibility.Visible : Visibility.Collapsed; more.IsEnabled = !shelf.Busy; more.Content = shelf.Busy ? "Loading..." : "Load more";
        F<Border>("WaitBar").Visibility = waitingFor != null ? Visibility.Visible : Visibility.Collapsed; if (waitingFor != null) F<TextBlock>("WaitText").Text = "Download " + waitingFor.Title + " in your browser. Potato installs it when it arrives.";
    }
    FrameworkElement Tile(StoreMod m)
    {
        var st = StateOf(m); var art = new Border { Height = 124, CornerRadius = new CornerRadius(9), Background = B("Raised"), Cursor = Cursors.Hand }; art.MouseLeftButtonUp += delegate { OpenModDetails(m); };
        var letter = T(m.Title == "" ? "?" : m.Title.Substring(0, 1).ToUpperInvariant(), "H1"); letter.Foreground = B("Muted"); letter.HorizontalAlignment = HorizontalAlignment.Center; letter.VerticalAlignment = VerticalAlignment.Center;
        var over = new Grid(); over.Children.Add(letter); if (st != State.None)
            over.Children.Add(new Border { Background = B("Soil"), CornerRadius = new CornerRadius(7), Padding = new Thickness(8, 3, 9, 4), Margin = new Thickness(8), HorizontalAlignment = HorizontalAlignment.Left, VerticalAlignment = VerticalAlignment.Top, Child = new TextBlock { Text = st == State.Newer ? "Update" : "\u2713 Installed", FontSize = 12, Foreground = B(st == State.Newer ? "Warn" : "Sprout") } });
        art.Child = over; if (ModStore.IsHttps(m.ImageUrl)) LoadThumbAsync(m.ImageUrl, art, 480, letter);
        var name = new TextBlock { Text = m.Title, FontSize = 14.5, FontWeight = FontWeights.SemiBold, Foreground = B("Text"), TextTrimming = TextTrimming.CharacterEllipsis, TextWrapping = TextWrapping.NoWrap, Margin = new Thickness(0, 10, 0, 1), ToolTip = m.Title };
        var by = T(string.Join("  \u00b7  ", new[] { m.Author, m.Version == "" ? "" : "v" + m.Version.TrimStart('v', 'V') }.Where(x => !string.IsNullOrEmpty(x))), "Note"); by.FontSize = 12; by.TextTrimming = TextTrimming.CharacterEllipsis; by.TextWrapping = TextWrapping.NoWrap; if (by.Text == "") by.Text = m.Category;
        bool mine = storeWorkId == m.Id; var act = Btn(mine ? storeWork : Verb(m, st), () => ActOn(m), storeWork == null); act.Margin = new Thickness(0, 10, 0, 0); act.HorizontalAlignment = HorizontalAlignment.Stretch; if (st == State.None || st == State.Newer) act.Style = (Style)Application.Current.Resources["Primary"];
        System.Windows.Automation.AutomationProperties.SetName(act, act.Content + " " + m.Title); var p = new StackPanel(); foreach (var c in new FrameworkElement[] { art, name, by, act }) p.Children.Add(c);
        return new Border { Style = (Style)Application.Current.Resources["RowCard"], Padding = new Thickness(10, 10, 10, 12), Margin = new Thickness(0, 0, 10, 10), Child = p };
    }
    static string Verb(StoreMod m, State st) { return st == State.Installed ? "Remove" : st == State.Newer ? "Update" : st == State.ByHand ? "Manage" : "Install"; }

    static readonly Dictionary<string, List<Action>> thumbs = new Dictionary<string, List<Action>>(StringComparer.OrdinalIgnoreCase);
    void LoadThumbAsync(string url, Border target, int width, UIElement instead = null)
    {
        if (!ModStore.IsHttps(url)) return; string dir = Path.Combine(App.LogsDir, "thumbs"), key;
        using (var sha = System.Security.Cryptography.SHA256.Create()) key = BitConverter.ToString(sha.ComputeHash(System.Text.Encoding.UTF8.GetBytes(url))).Replace("-", "").Substring(0, 24).ToLowerInvariant();
        string file = Path.Combine(dir, key + ".img"); Func<bool> have = () => File.Exists(file) && new FileInfo(file).Length >= 64;
        Action show = () =>
        {
            if (!have()) return; try { var b = new BitmapImage(); b.BeginInit(); b.CacheOption = BitmapCacheOption.OnLoad; b.DecodePixelWidth = width; b.UriSource = new Uri(file); b.EndInit(); b.Freeze(); target.Background = new ImageBrush(b) { Stretch = Stretch.UniformToFill }; if (instead != null) instead.Visibility = Visibility.Collapsed; }
            catch (Exception) { } // a picture Windows cannot read: the letter stays
        };
        if (have()) { show(); return; } if (ModStore.Offline != null) return;
        List<Action> wait; if (thumbs.TryGetValue(url, out wait)) { wait.Add(show); return; } thumbs[url] = new List<Action> { show };
        Task.Run(() => { try { Directory.CreateDirectory(dir); using (var wc = new System.Net.WebClient()) { wc.Headers.Add("User-Agent", "Potato-Launcher/" + App.Version); var d = wc.DownloadData(url); if (d.Length >= 64 && d.Length <= 4 << 20) File.WriteAllBytes(file, d); } } catch (Exception) { } })
            .ContinueWith(t => { var all = thumbs[url]; thumbs.Remove(url); foreach (var a in all) a(); }, TaskScheduler.FromCurrentSynchronizationContext());
    }

    void OpenModDetails(StoreMod m)
    {
        detailMod = m; var st = StateOf(m); F<TextBlock>("DetailTitle").Text = m.Title; F<TextBlock>("DetailDesc").Text = m.IsCommunitySite ? "Loading..." : m.Summary;
        F<TextBlock>("DetailMeta").Text = string.Join("  \u00b7  ", new[] { m.Author, m.Version == "" ? "" : "v" + m.Version.TrimStart('v', 'V'), m.Category, m.Source }.Where(x => !string.IsNullOrEmpty(x)));
        foreach (var n in new[] { "DetailInstHead", "DetailInst" }) F<TextBlock>(n).Visibility = Visibility.Collapsed; var shots = F<WrapPanel>("DetailShots"); shots.Children.Clear();
        Action<string, bool> shot = (u, open) => { var b = new Border { Width = 240, Height = 135, CornerRadius = new CornerRadius(9), Background = B("Raised"), Margin = new Thickness(0, 0, 10, 10) }; if (open) { b.Cursor = Cursors.Hand; b.MouseLeftButtonUp += delegate { Try(() => Process.Start(u)); }; } LoadThumbAsync(u, b, 480); shots.Children.Add(b); };
        if (ModStore.IsHttps(m.ImageUrl)) shot(m.ImageUrl, false);
        F<Button>("DetailInstall").Content = Verb(m, st); F<Button>("DetailInstall").IsEnabled = storeWork == null; F<Button>("DetailOpen").Visibility = ModStore.IsHttps(m.Homepage) ? Visibility.Visible : Visibility.Collapsed; F<Border>("BrowseDetailOverlay").Visibility = Visibility.Visible;
        if (!m.IsCommunitySite || string.IsNullOrEmpty(m.DetailUrl)) return;
        Task.Run(() => { string e; return ModStore.LoadModDetails(m.DetailUrl, out e); }).ContinueWith(t =>
        {
            if (detailMod != m) return; var d = t.Result; F<TextBlock>("DetailDesc").Text = string.IsNullOrWhiteSpace(d.Description) ? "No description." : d.Description;
            if (!string.IsNullOrWhiteSpace(d.InstallNotes)) { F<TextBlock>("DetailInst").Text = d.InstallNotes; foreach (var n in new[] { "DetailInstHead", "DetailInst" }) F<TextBlock>(n).Visibility = Visibility.Visible; }
            if (d.Screenshots.Count > 0) { shots.Children.Clear(); foreach (var u in d.Screenshots) shot(u, true); }
        }, TaskScheduler.FromCurrentSynchronizationContext());
    }

    // ---- installing and removing ---------------------------------------------------
    void ActOn(StoreMod m)
    {
        var st = StateOf(m); if (st == State.ByHand) { F<RadioButton>("NavMods").IsChecked = true; return; } if (!Closed() || storeWork != null) return;
        if (st == State.Installed)
        {
            if (!Ask("Remove " + m.Title + "?\n\nIts files move to the mods-backup folder.")) return;
            Try(() => { ModInstall.Remove(ModInstall.Find(m.Id)); plugins = null; ModsBadge(); Toast(m.Title + " removed."); }); RenderBrowse(); return;
        }
        if (!string.IsNullOrEmpty(m.Repo) && m.Id != ModInstall.Vise) { InstallKnown(m); return; }
        string dir = ModsDir; Work(m, "Looking...", () =>
        {
            if (m.Id == ModInstall.Vise) return ModStore.OnGitHub(m.Repo, "^VISE-Runner-Bundle-.*windows-x64\\.zip$", m.Title);
            if (!m.IsCommunitySite) return new StorePackage { Url = m.DownloadUrl, Sha = m.Sha256, Name = ModStore.FileOf(m), Version = m.Version, Size = m.Size, From = new Uri(m.DownloadUrl).Host };
            return ModStore.PackageOf(m);
        }, pack =>
        {
            if (pack == null) { if (m.IsCommunitySite) WaitFor(m); else Toast("No fitting package was found on its page."); return; }
            if (!Ask("Install " + m.Title + (string.IsNullOrEmpty(pack.Version) ? "" : " " + pack.Version) + "?\n\nFrom: " + pack.From + (pack.Size > 0 ? "\nSize: " + Files.Nice(pack.Size) : "") + "\n\nMods are made by other people and run as programs. Install only what you trust.")) return;
            Work(m, "Installing...", () =>
            {
                string tmp = Path.Combine(App.LogsDir, "mod-get"), file = Path.Combine(tmp, Path.GetFileName(pack.Name)); if (Directory.Exists(tmp)) Directory.Delete(tmp, true); Directory.CreateDirectory(tmp);
                try { new Parts().Fetch(pack.Url, file, pack.Sha, x => { }); return ModInstall.Install(file, dir, m.Id, m.Title, m.Version != "" && m.Id != ModInstall.Vise ? m.Version : pack.Version, m.Homepage ?? pack.From); } finally { try { Directory.Delete(tmp, true); } catch (Exception) { } }
            }, r => Installed(m.Title));
        });
    }
    void Work<R>(StoreMod m, string says, Func<R> f, Action<R> then)
    {
        storeWork = says; storeWorkId = m.Id; RenderBrowse();
        Task.Run(f).ContinueWith(t => { storeWork = storeWorkId = null; if (t.IsFaulted) { var e = t.Exception.GetBaseException(); App.Log("ERROR mod " + m.Title + ": " + e); Toast(e.Message); } else then(t.Result); RenderBrowse(); }, TaskScheduler.FromCurrentSynchronizationContext());
    }
    void Installed(string title) { plugins = null; ModsSwitch(true); ModsBadge(); Toast(title + " is installed for both engines."); }
    /// Kerosene and Native First Person: Potato's own updater knows their packages.
    void InstallKnown(StoreMod m)
    {
        var p = new Plugin { Dir = ModsDir, Name = m.FileName, On = true }; Directory.CreateDirectory(p.Dir);
        Work(m, "Looking...", () => { p.Look(); return true; }, x =>
        {
            if (!p.CanGet) { Toast(p.Wrong ?? "No fitting package was found on its page."); return; }
            if (Ask("Install " + m.Title + " " + p.Newest + "?\n\nFrom: github.com/" + m.Repo + "\nSize: " + Files.Nice(p.Size) + "\n\nMods are made by other people and run as programs. Install only what you trust.")) Work(m, "Installing...", () => { p.Get(y => { }); return true; }, y => Installed(m.Title));
        });
    }
    /// The site hands out its files only in a browser: opens the page and installs the file when it is in the downloads folder.
    void WaitFor(StoreMod m)
    {
        StopWaiting(); waitingFor = m; DateTime since = DateTime.UtcNow.AddSeconds(-2), until = since.AddMinutes(20); string dir = ModInstall.Downloads; Try(() => Process.Start(m.DetailUrl)); var refused = new HashSet<string>();
        arrival = new DispatcherTimer { Interval = TimeSpan.FromSeconds(2) }; var mine = arrival; mine.Tick += delegate
        {
            if (DateTime.UtcNow > until) { StopWaiting(); return; } if (storeWork != null || Running) return; string f = ModInstall.Arrived(dir, since); if (f == null || refused.Contains(f)) return; mine.Stop();
            if (Ask("Install " + m.Title + " from this file?\n\n" + Path.GetFileName(f))) { StopWaiting(); InstallFile(m, f); } else { refused.Add(f); if (waitingFor == m) mine.Start(); }
        }; mine.Start(); RenderBrowse();
    }
    void StopWaiting() { arrival.Stop(); waitingFor = null; RenderBrowse(); }
    void InstallFromFile(StoreMod m)
    {
        if (!Closed() || storeWork != null) return; string dir = ModInstall.Downloads;
        var d = new Microsoft.Win32.OpenFileDialog { Title = "Choose a mod", Filter = "Mods|*.zip;*.7z;*.rar;*.asi;*.dll;*.lua;*.luau", InitialDirectory = Directory.Exists(dir) ? dir : App.Root }; if (d.ShowDialog(Win) != true) return;
        string name = Path.GetFileNameWithoutExtension(d.FileName); if (m != null) StopWaiting(); InstallFile(m ?? new StoreMod { Id = "file-" + name.ToLowerInvariant(), Title = name }, d.FileName);
    }
    void InstallFile(StoreMod m, string file) { string dir = ModsDir; Work(m, "Installing...", () => ModInstall.Install(file, dir, m.Id, m.Title, m.Version, m.Homepage ?? "a file"), r => Installed(m.Title)); }

    void Sources()
    {
        var p = F<StackPanel>("BrowseSources"); p.Children.Clear(); var urls = ModStore.CatalogUrls();
        foreach (var u in urls) { var url = u; var row = new DockPanel { Margin = new Thickness(0, 8, 0, 0) }; var rm = Btn("Remove", () => { ModStore.RemoveCatalog(url); var o = ShelfOf(OwnKey); o.Loaded = false; o.Mods.Clear(); Sources(); if (shelf == o) ShowShelf(o); }); rm.Style = (Style)Application.Current.Resources["Link"]; DockPanel.SetDock(rm, Dock.Right); row.Children.Add(rm); row.Children.Add(T(url, "Note")); p.Children.Add(row); }
        foreach (RadioButton r in F<WrapPanel>("BrowseCats").Children) if ((string)r.Tag == OwnKey) r.Visibility = urls.Count > 0 ? Visibility.Visible : Visibility.Collapsed;
    }
}
