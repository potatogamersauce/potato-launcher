// Potato - the launcher window.
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;

class Do : ICommand
{
    readonly Action f; public Do(Action f) { this.f = f; }
    public bool CanExecute(object p) { return true; }
    public void Execute(object p) { f(); }
    public event EventHandler CanExecuteChanged { add { } remove { } }
}

/// A line in a settings list.
class Row : INotifyPropertyChanged
{
    string Unset { get { return s.A.d == null ? "Game default" : "Game default (" + Nice(s.A.d) + ")"; } }
    readonly Setting s; readonly Launcher ui; readonly Dictionary<string, string> shown = new Dictionary<string, string>();
    public List<string> Choices { get; private set; }
    public Row(Setting s, Launcher ui)
    {
        this.s = s; this.ui = ui; Choices = new List<string> { Unset }; shown[Unset] = null;
        // The value this mode has for this card carries its name, so it is found again after trying others.
        foreach (var c in s.Choices) Add(c, string.Equals(c, Def, StringComparison.OrdinalIgnoreCase) ? Nice(c) + " (default)" : Nice(c));
        if (Maker && (Launcher.AnrFits || Parts.AnrOn)) Add("anr", "ANR");
        string now = GameSettings.Get(s); if (now != null && !shown.Values.Contains(now, StringComparer.OrdinalIgnoreCase)) Add(now, Nice(now));
    }
    static readonly Dictionary<string, string> names = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase) { { "dlss", "DLSS" }, { "fsr", "FSR" }, { "xess", "XeSS" }, { "mvfg", "MVFG" }, { "dittosr", "DittoSR" }, { "ditto", "DittoSR" }, { "taa", "TAA" } };
    string Nice(string v)
    {
        string t; if (s.Texts != null && s.Texts.TryGetValue(v, out t) || names.TryGetValue(v, out t)) return t;
        if (s.Store == "env" && (v == "1" || v == "0")) return v == "1" ? "On" : "Off";
        return v.Length > 1 && v[0] >= 'a' && v[0] <= 'z' ? char.ToUpperInvariant(v[0]) + v.Substring(1) : v;
    }
    void Add(string value, string text) { if (!shown.ContainsKey(text)) { shown[text] = value; Choices.Add(text); } }
    string Text(string value) { return value == null ? Unset : shown.First(x => string.Equals(x.Value, value, StringComparison.OrdinalIgnoreCase)).Key; }
    /// The frame generator: ANR stands in its list too, though it is a start option of its own.
    bool Maker { get { return s.Id == "frame_generator"; } }
    string Now { get { return Maker && Parts.AnrOn ? "anr" : GameSettings.Get(s); } }
    public string Label { get { return s.Label; } }
    /// The name of its section, on the first setting of each.
    public string Head { get; set; } public Visibility HeadShown { get { return Head == null ? Visibility.Collapsed : Visibility.Visible; } }
    public string Help { get { return s.Help + (s.A.w == 1 ? " In the F10 menu a change counts at once." : s.A.w == 2 || s.Store == "env" || s.Store == "game" ? " A change counts after a restart." : ""); } }
    public string Value
    {
        get { return Text(Now); }
        set
        {
            if (value == null || !shown.ContainsKey(value) || value == Value) return;
            if (s.Id == "upscaler" && Parts.AnrOn && shown[value] != "dlss") { ui.Toast("ANR works only with DLSS. Pick another frame generator first."); ui.Win.Dispatcher.BeginInvoke(new Action(Again)); return; }
            if (Maker) ui.Maker(s, shown[value]); else GameSettings.Set(s, shown[value], ui.Running);
            ui.RowsAgain(); ui.SettingChanged();
        }
    }
    public string Tags { get { return GameSettings.Overruled(s) ? "Set in Advanced, so this choice is not used." : ""; } }
    public Visibility TagsShown { get { return Tags == "" ? Visibility.Collapsed : Visibility.Visible; } }
    string Def { get { return GameSettings.Default(s); } }
    public string ResetText { get { return Def == null ? "Use the game default" : "Use the setting for your card: " + Nice(Def); } }
    public Visibility ResetShown { get { return string.Equals(Def, Now, StringComparison.OrdinalIgnoreCase) ? Visibility.Collapsed : Visibility.Visible; } }
    public ICommand ResetCommand { get { return new Do(() => { if (Def != null && !shown.Values.Contains(Def, StringComparer.OrdinalIgnoreCase)) Add(Def, Nice(Def)); Value = Text(Def); }); } }
    public event PropertyChangedEventHandler PropertyChanged;
    internal void Again() { foreach (var p in new[] { "Value", "ResetText", "ResetShown", "Tags", "TagsShown" }) Tell(p); }
    void Tell(string n) { var h = PropertyChanged; if (h != null) h(this, new PropertyChangedEventArgs(n)); }
}

/// A name and a free text value, for keys and start options.
class Pair { public string Label { get; set; } string v; public Action<string> Changed; public string Value { get { return v; } set { if (v == value) return; bool first = v == null; v = value; if (!first && Changed != null) Changed(value.Trim()); } } public ICommand ResetCommand { get; set; } }

/// Frame rate over a session, with the 15 fps line.
class Chart : FrameworkElement
{
    public List<double> Fps = new List<double>(); public Brush Ink, Line, Muted;
    protected override void OnRender(DrawingContext d)
    {
        if (Fps.Count < 2 || ActualWidth < 60) return;
        double w = ActualWidth - 34, h = ActualHeight - 6, top = Math.Max(30, Math.Min(60, Math.Ceiling(Fps.Max() / 10) * 10));
        Func<double, double> y = f => 3 + h * (1 - Math.Min(f, top) / top);
        foreach (double f in new[] { 15.0, 30, 60 }.Where(f => f <= top))
        {
            var pen = new Pen(f == 15 ? Muted : Line, 1); if (f == 15) pen.DashStyle = new DashStyle(new double[] { 4, 4 }, 0);
            d.DrawLine(pen, new Point(34, y(f)), new Point(34 + w, y(f)));
            var t = new FormattedText(f.ToString(), CultureInfo.InvariantCulture, FlowDirection.LeftToRight, new Typeface("Segoe UI"), 12, Muted, 1.0); d.DrawText(t, new Point(0, y(f) - t.Height / 2));
        }
        int n = Math.Min(Fps.Count, (int)(w / 2)); var g = new StreamGeometry();
        using (var c = g.Open()) for (int i = 0; i < n; i++)
            {
                int a = i * Fps.Count / n, b = Math.Max(a + 1, (i + 1) * Fps.Count / n); var p = new Point(34 + w * i / (n - 1), y(Fps.Skip(a).Take(b - a).Average()));
                if (i == 0) c.BeginFigure(p, false, false); else c.LineTo(p, true, true);
            }
        d.DrawGeometry(null, new Pen(Ink, 2) { LineJoin = PenLineJoin.Round }, g);
    }
}

/// Cards side by side, as many as fit, in rows of the same height. Headings take a whole row.
class Flow : StackPanel
{
    public double Cell = 440, Gap; public int Most = 2;
    int Columns(double width) { return double.IsInfinity(width) ? 1 : Math.Max(1, Math.Min(Most, (int)((width + Gap) / (Cell + Gap)))); }
    /// Goes through the rows; f gets the row's children and the width of one.
    double Rows(double width, Func<List<UIElement>, double, double, double> f)
    {
        int n = Columns(width); double one = double.IsInfinity(width) ? width : Math.Max(0, (width - Gap * (n - 1)) / n), y = 0; bool first = true; var row = new List<UIElement>();
        Action flush = () => { if (row.Count == 0) return; if (y > 0) y += Gap; y += f(row, first && row.Count == 1 ? width : one, y); row.Clear(); first = false; }; // a card alone under its heading takes the row
        foreach (UIElement x in InternalChildren)
        {
            if (x.Visibility == Visibility.Collapsed) { x.Measure(new Size(0, 0)); continue; }
            if (x is TextBlock) { flush(); row.Add(x); if (y > 0) y += Gap; y += f(row, width, y); row.Clear(); first = true; continue; }
            row.Add(x); if (row.Count == n) flush();
        }
        flush(); return y;
    }
    protected override Size MeasureOverride(Size room)
    {
        double widest = 0; double h = Rows(room.Width, (row, w, y) => { foreach (var x in row) { x.Measure(new Size(w, double.PositiveInfinity)); widest = Math.Max(widest, x.DesiredSize.Width); } return row.Max(x => x.DesiredSize.Height); });
        return new Size(double.IsInfinity(room.Width) ? widest : room.Width, h);
    }
    protected override Size ArrangeOverride(Size room)
    {
        Rows(room.Width, (row, w, y) => { double h = row.Max(x => x.DesiredSize.Height); for (int i = 0; i < row.Count; i++) row[i].Arrange(new Rect(i * (w + Gap), y, w, h)); return h; });
        return room;
    }
}

class Launcher
{
    public readonly Window Win; public Runner Game; readonly Chart chart; readonly string[] pages = { "Play", "Settings", "Keys", "Mods", "Saves", "Shaders", "System", "Logs", "Setup", "Advanced" };
    readonly bool direct; bool again, ready; string group = Catalog.Often; Shaders prepare; Parts parts; bool playAfter; readonly DispatcherTimer toast = new DispatcherTimer { Interval = TimeSpan.FromSeconds(5) }, tick = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) }; int ticks;
    public bool Running { get { return Game != null; } }
    /// Puts a side-by-side panel in the place of a list from the window file.
    void Flowing(string name, double cell, int most, double gap)
    {
        var old = F<StackPanel>(name); var flow = new Flow { Cell = cell, Most = most, Gap = gap, Margin = old.Margin }; var all = old.Children.Cast<UIElement>().ToArray(); old.Children.Clear();
        foreach (var x in all) flow.Children.Add(x);
        var scroll = old.Parent as ScrollViewer; if (scroll != null) scroll.Content = flow; else { var p = (Panel)old.Parent; int i = p.Children.IndexOf(old); p.Children.RemoveAt(i); p.Children.Insert(i, flow); }
        Win.UnregisterName(name); Win.RegisterName(name, flow);
    }
    T F<T>(string n) where T : class { return Win.FindName(n) as T; }
    Brush B(string k) { return (Brush)Application.Current.Resources[k]; }
    /// The dusk picture, drawn for Potato. The start screen in the game shows the same one.
    public static ImageBrush Art() { return new ImageBrush(Image("dusk.jpg")) { Stretch = Stretch.UniformToFill, AlignmentY = AlignmentY.Top }; }
    public static ImageSource Image(string res) { var b = new BitmapImage(); b.BeginInit(); b.StreamSource = App.Resource(res); b.CacheOption = BitmapCacheOption.OnLoad; b.EndInit(); b.Freeze(); return b; }

    public Launcher(bool direct)
    {
        this.direct = direct; Win = (Window)XamlReader.Load(App.Resource("main.xaml")); Win.Icon = Image("potato.png"); F<Image>("Logo").Source = Image("potato.png"); F<TextBlock>("RailVersion").Text = "Version " + App.Version; F<Border>("Hero").Background = Art();
        chart = new Chart { Ink = B("Skin"), Line = B("Line"), Muted = B("Muted") }; F<Border>("ChartHost").Child = chart;
        Flowing("Modes", 330, 3, 12); Flowing("Halves", 480, 2, 16); foreach (var n in new[] { "Checks", "SetupList", "SaveList", "ModList", "LogList" }) Flowing(n, 440, 2, 0);
        var room = SystemParameters.WorkArea; Win.Width = Math.Max(Win.MinWidth, Math.Min(Win.Width, room.Width * 0.96)); Win.Height = Math.Max(Win.MinHeight, Math.Min(Win.Height, room.Height * 0.96));
        F<Button>("Min").Click += delegate { Win.WindowState = WindowState.Minimized; };
        F<Button>("Max").Click += delegate { Win.WindowState = Win.WindowState == WindowState.Maximized ? WindowState.Normal : WindowState.Maximized; };
        F<Button>("Close").Click += delegate { Win.Close(); };
        Win.SourceInitialized += delegate { System.Windows.Interop.HwndSource.FromHwnd(new System.Windows.Interop.WindowInteropHelper(Win).Handle).AddHook(Native.KeepOffTaskbar); };
        Win.Closing += (o, e) =>
        {
            if (Running) { e.Cancel = true; Win.WindowState = WindowState.Minimized; Toast("Potato stays open while the game runs."); return; }
            if (parts != null) parts.Stop(); if (prepare != null) { if (!Ask("Shaders are still being prepared. Stop and close Potato?")) { e.Cancel = true; return; } prepare.Stop(); }
        };
        foreach (var n in pages) { string p = n; F<RadioButton>("Nav" + n).Checked += delegate { Show(p); }; }
        toast.Tick += delegate { toast.Stop(); F<Border>("Toast").Visibility = Visibility.Collapsed; }; tick.Tick += delegate { if (++ticks % 5 == 0 || Running && !Game.Live.Loaded) Status(); }; tick.Start();
        Wire(); ready = true; Cards(); F<ComboBox>("CardPick").SelectionChanged += delegate { Try(PickCard); }; Status(); Refresh(); Release.Tidy(); if (Release.From != null || !App.Quiet && Release.Wanted) Win.Loaded += delegate { LookForUpdate(false); ModsAtStart(); };
        if (!App.Quiet && !direct) Win.Loaded += delegate { Win.Dispatcher.BeginInvoke(new Action(() => Try(() => { if (Hardware.Moved()) { FitCard(Hardware.Best(), App.Get("potato", "fitted_card", "") == ""); App.Put("potato", "fitted_card", Hardware.Best().Id); } if (Parts.Missing() != null) GetParts(false); })), DispatcherPriority.Background); };
    }
    public void Toast(string t) { F<TextBlock>("ToastText").Text = t; F<Border>("Toast").Visibility = Visibility.Visible; toast.Stop(); toast.Start(); }
    public void Warn(string t) { F<TextBlock>("WarnText").Text = t; F<Border>("Warn").Visibility = t == null ? Visibility.Collapsed : Visibility.Visible; if (t != null) { App.Log("notice: " + t); F<RadioButton>("NavPlay").IsChecked = true; } }
    public static Func<string, bool> Answer; // tests answer the questions themselves
    bool Ask(string t) { if (Answer != null) return Answer(t); return MessageBox.Show(Win, t, "Potato", MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.No) == MessageBoxResult.Yes; }
    void Try(Action f) { try { f(); } catch (Exception e) { App.Log("ERROR " + e); Toast(e.Message); } }
    static void Open(string p) { Directory.CreateDirectory(p); Process.Start("explorer.exe", "\"" + p + "\""); }

    public void Show(string page)
    {
        foreach (var n in pages) ((FrameworkElement)Win.FindName("Page" + n)).Visibility = n == page ? Visibility.Visible : Visibility.Collapsed;
        if (page == "Play") Refresh(); if (page == "Settings") Settings(); if (page == "Keys") Keys(); if (page == "Mods") Mods(); if (page == "Saves") SavesPage(); if (page == "Shaders") ShadersPage(); if (page == "System") SystemPage(); if (page == "Logs") Logs(); if (page == "Setup") Setup(); if (page == "Advanced") Advanced();
    }

    // ---- new versions
    Release update; bool updating, later, list; string getting;
    /// The banner on top of the Play page is there when a version is out, is being fetched, or when somebody wants an earlier one.
    /// The buttons to look and to go back are in the card at the bottom left, on every page.
    void Banner()
    {
        bool offer = update != null && !later && !updating && !list; list = list && !updating;
        F<Border>("Update").Visibility = updating || offer || list ? Visibility.Visible : Visibility.Collapsed;
        F<Border>("Update").Background = B(list ? "Panel" : "Line"); F<TextBlock>("UpdateText").Text = updating ? getting : list ? "Rollback to an earlier version" : offer ? "Potato " + update.Version + " is out" : "";
        F<TextBlock>("UpdateNote").Text = updating ? "Potato closes and opens again by itself." : list ? "For when a new version gives you trouble. Your saves are backed up first, and settings, keys and mods stay." : "You have " + App.Version + ".";
        foreach (var b in new[] { "UpdateNow", "UpdateNews", "UpdateLater" }) F<Button>(b).Visibility = offer ? Visibility.Visible : Visibility.Collapsed;
        F<Button>("ListClose").Visibility = F<StackPanel>("UpdateList").Visibility = list ? Visibility.Visible : Visibility.Collapsed;
        F<Button>("UpdateCheck").Content = update != null ? "Get " + update.Version : "Check updates"; F<DockPanel>("RailUpdate").IsEnabled = !updating; F<Button>("Play").IsEnabled = !updating;
    }
    /// Looks on Potato's page for a newer version and says so. Without a connection only somebody who asked hears of it.
    void LookForUpdate(bool asked)
    {
        if (updating) return; if (asked) Toast("Looking for a new version.");
        Task.Run(() => Release.Look()).ContinueWith(t =>
        {
            if (updating) return;
            if (t.IsFaulted) { App.Log("updates: " + t.Exception.GetBaseException().Message); if (asked) Toast("Potato could not reach its page. Check the internet connection and try again."); return; }
            update = t.Result; later = false; if (asked) list = false; Banner(); if (update == null) { if (asked) Toast("You have the newest version, " + App.Version + "."); return; }
            App.Log("updates: " + update.Version + " is out"); if (asked) F<RadioButton>("NavPlay").IsChecked = true; else Toast("Potato " + update.Version + " is out. The Play page has it.");
        }, TaskScheduler.FromCurrentSynchronizationContext());
    }
    void UpdateNow()
    {
        var u = update; if (u == null || updating || !Closed()) return; if (prepare != null || parts != null) { Toast("Wait until Potato is done preparing."); return; }
        if (u.Setup == null) { Process.Start(u.Page); return; }
        if (!App.Quiet && !Ask("Update to Potato " + u.Version + " now?\n\nPotato gets " + (u.Size >> 20) + " MB from its page on GitHub, checks the file, closes, and opens again as the new version. Your saves, settings, keys and mods stay. Prepared shaders stay too, unless this version changes how they are made.")) return;
        Fetch(u);
    }
    /// Gets the installer of a version, newer or older, and lets it replace this one.
    void Fetch(Release u)
    {
        updating = true; getting = "Getting Potato " + u.Version; Banner(); var told = DateTime.MinValue;
        Task.Run(() => u.Get(x => { if ((DateTime.Now - told).TotalMilliseconds < 300) return; told = DateTime.Now; Win.Dispatcher.BeginInvoke(new Action(() => { if (!updating) return; getting = "Getting Potato " + u.Version + ", " + (int)(x * 100) + "%"; Banner(); })); })).ContinueWith(t =>
        {
            updating = false; Banner();
            if (t.IsFaulted) { App.Log("ERROR update: " + t.Exception.GetBaseException()); Warn("Potato " + u.Version + " could not be fetched, and nothing was changed: " + t.Exception.GetBaseException().Message); return; }
            Try(() => { App.Log((u == update ? "updating to " : "rolling back to ") + u.Version); Release.Install(t.Result); Win.Close(); });
        }, TaskScheduler.FromCurrentSynchronizationContext());
    }

    const string Discord = "https://discord.gg/3fr65FMrDd", Coffee = "https://discord.gg/3fr65FMrDd";
    /// Lists the versions that can be put back in the banner on the Play page.
    void Versions()
    {
        if (updating) return; F<RadioButton>("NavPlay").IsChecked = true; F<ScrollViewer>("PagePlay").ScrollToTop(); list = true; Banner(); var to = F<StackPanel>("UpdateList");
        to.Children.Clear(); to.Children.Add(T("Looking for earlier versions.", "Note"));
        Task.Run(() => Release.Earlier()).ContinueWith(t =>
        {
            to.Children.Clear();
            if (t.IsFaulted) { App.Log("earlier versions: " + t.Exception.GetBaseException().Message); to.Children.Add(T("Potato could not reach its page. Check the internet connection and try again.", "Note")); return; }
            if (t.Result.Count == 0) { to.Children.Add(T("There is no earlier version to roll back to.", "Note")); return; }
            foreach (var x in t.Result) { var r = x; var l = Line("Potato " + r.Version, (r.Day == null ? "" : "Published " + r.Day.Value.ToLocalTime().ToString("d MMMM yyyy", System.Globalization.CultureInfo.InvariantCulture) + ". ") + (r.Size >> 20) + " MB.", null, "Use this version", () => GoBack(r)); l.Background = B("Soil"); to.Children.Add(l); }
        }, TaskScheduler.FromCurrentSynchronizationContext());
    }
    void GoBack(Release r)
    {
        if (updating || !Closed()) return; if (prepare != null || parts != null) { Toast("Wait until Potato is done preparing."); return; }
        if (!App.Quiet && !Ask("Roll back to Potato " + r.Version + "?\n\nYour saves are backed up first. Then Potato gets " + (r.Size >> 20) + " MB from its page on GitHub, checks the file, closes, and opens again as " + r.Version + ". Your saves, settings, keys and mods stay. Prepared shaders stay too, unless " + r.Version + " makes them in another way.\n\nPotato will offer the newer version again. Choose Later to stay on " + r.Version + ".")) return;
        if (Saves.Any(App.SavesDir)) Saves.Backup(Math.Max(1, Saves.Keep), null, true); F<RadioButton>("NavPlay").IsChecked = true; Fetch(r);
    }

    void Wire()
    {
        F<Button>("Discord").Click += delegate { Try(() => Process.Start(Discord)); }; F<Button>("Coffee").Click += delegate { Try(() => Process.Start(Coffee)); };
        F<Button>("UpdateNow").Click += delegate { UpdateNow(); }; F<Button>("UpdateNews").Click += delegate { Try(() => Process.Start(update.Page)); }; F<Button>("UpdateLater").Click += delegate { later = true; Banner(); }; F<Button>("UpdateCheck").Click += delegate { LookForUpdate(true); }; F<Button>("UpdateBack").Click += delegate { Versions(); }; F<Button>("ListClose").Click += delegate { list = false; Banner(); }; Banner();
        F<Button>("WarnClose").Click += delegate { Warn(null); };
        F<RadioButton>("Use" + App.Mode).IsChecked = true; foreach (var x in App.Modes) { string m = x; F<RadioButton>("Use" + m).Checked += delegate { PickMode(m); }; }
        F<Button>("Play").Click += delegate { if (Running) BackToGame(); else Play(); };
        F<Button>("Restart").Click += delegate { if (Ask("Restart the game? " + LastSaveText())) End(true); };
        F<Button>("Quit").Click += delegate { if (Ask("Quit the game? " + LastSaveText())) End(false); };
        foreach (var box in new[] { "OptUltimate", "AddUltimate" }) Bind(box, () => App.Get("potato", "ultimate_edition", "1") == "1", on => App.Put("potato", "ultimate_edition", on ? "1" : "0"));
        foreach (var box in new[] { "OptVice", "AddVice" }) Bind(box, () => App.Get("potato", "vice_city_pack", "1") == "1", on => App.Put("potato", "vice_city_pack", on ? "1" : "0"));
        var rain = GameSettings.Find("rain_fix"); Bind("OptRain", () => GameSettings.Get(rain) != "off", on => { GameSettings.Set(rain, on ? "on" : "off", Running); if (Running) Toast("Used after a restart. In the game, F10 changes it at once."); });
        Bind("OptMods", () => App.Get("potato", "mods_folder", "") != "", on => ModsSwitch(on)); Bind("ModsOn", () => App.Get("potato", "mods_folder", "") != "", on => ModsSwitch(on));
        Bind("OptIntro", () => App.Get("game", "skip_intro", "1") == "1", on => App.Put("game", "skip_intro", on ? "1" : "0"));
        Bind("OptBoost", () => SmartBoost.Mode != "off", on => { App.Put("game", "smart_boost", on ? "close" : "off"); if (!on) SmartBoost.End(); Toast(on ? "Smart boost is on. At the next start, open browsers are asked to close and other known apps rest until you stop playing." : "Smart boost is off."); });
        var hud = GameSettings.Find("perf_overlay"); Bind("OptHud", () => (GameSettings.Get(hud) ?? "0") != "0", on => GameSettings.Set(hud, on ? "mini" : "0", Running));

        foreach (var g in Catalog.Groups) { var c = new RadioButton { Content = g, GroupName = "grp", Style = (Style)Application.Current.Resources["Side"], IsChecked = g == group }; string n = g; c.Click += delegate { group = n; F<TextBox>("Search").Text = ""; Settings(); }; F<StackPanel>("Chips").Children.Add(c); }
        F<TextBox>("Search").TextChanged += delegate { F<TextBlock>("SearchHint").Visibility = F<TextBox>("Search").Text == "" ? Visibility.Visible : Visibility.Collapsed; Settings(); };
        F<Button>("AutoSet").Click += delegate { Try(Automatic); }; F<Button>("AutoUndo").Click += delegate { Try(BackAgain); };
        F<Button>("Reset").Click += delegate { if (Closed() && Ask("Go back to the settings Potato has for your graphics card? Your current settings are kept in a backup file.")) Try(() => { GameSettings.Restore(); Settings(); Toast("The settings for your card are back."); }); };
        F<Button>("Import").Click += delegate { if (!Closed()) return; var d = new Microsoft.Win32.OpenFileDialog { Title = "Choose a settings file", Filter = "Settings (*.ini)|*.ini", InitialDirectory = SetsFolder() }; if (d.ShowDialog(Win) == true) Try(() => Bring(d.FileName)); };
        F<Button>("Export").Click += delegate { var d = new Microsoft.Win32.SaveFileDialog { Title = "Save your settings as a file", Filter = "Settings (*.ini)|*.ini", FileName = "Potato settings " + App.Name(App.Mode) + ".ini", InitialDirectory = SetsFolder() }; if (d.ShowDialog(Win) == true) Try(() => { GameSettings.Export(d.FileName); Toast("Settings saved. You can share the file: it has no folders or names of this PC in it."); }); };

        F<Button>("KeysLayout").Click += delegate { string path = App.KeysFile(App.Mode); string now = File.Exists(path) ? KeyMap.Layout(IniFile.Load(path, false)) : "standard"; if (now != "own" || Ask("Use the second layout? The keys you changed are lost.")) Try(() => { KeyMap.Use(path, now != "second"); Keys(); Toast((now != "second" ? "The second layout is on" : "The standard layout is on") + (Running ? " after a restart." : ".")); }); };
        F<Button>("KeysReset").Click += delegate { if (Ask("Set all keys back to the standard ones? The keys you changed are lost.")) Try(() => { KeyMap.Reset(App.KeysFile(App.Mode)); Keys(); Toast(Running ? "The standard keys are back after a restart." : "The standard keys are back."); }); };
        Win.PreviewKeyDown += (o, e) => { var f = NextKey; if (f == null) return; e.Handled = true; f(KeyInterop.VirtualKeyFromKey(e.Key == Key.System ? e.SystemKey : e.Key == Key.ImeProcessed ? e.ImeProcessedKey : e.Key)); };
        Win.PreviewMouseDown += (o, e) => { var f = NextKey; if (f == null) return; e.Handled = true; f(e.ChangedButton == MouseButton.Left ? 1 : e.ChangedButton == MouseButton.Right ? 2 : e.ChangedButton == MouseButton.Middle ? 4 : e.ChangedButton == MouseButton.XButton1 ? 5 : 6); };
        F<Button>("ModsCheck").Click += delegate { var due = plugins == null ? new List<Plugin>() : plugins.Where(p => p.Newer && p.CanGet && p.Version != null).ToList(); if (due.Count > 1) GetMods(due); else LookForMods(true); };
        F<Button>("ModsPick").Click += delegate { var p = Folder("Choose the folder that holds your mods", ModsDir); if (p != null) { App.Config.Set("potato", "mods_last", p); App.Put("potato", "mods_folder", p); Mods(); } };
        F<Button>("ModsOpen").Click += delegate { Try(() => Open(ModsDir)); };
        F<Button>("SaveNow").Click += delegate { Try(() => { if (!Saves.Any(App.SavesDir)) { Toast("There are no saves yet."); return; } Saves.Backup(Math.Max(1, Saves.Keep), null, true); SavesPage(); Toast("Saves backed up."); }); };
        F<Button>("SaveOpen").Click += delegate { Try(() => Open(App.SavesDir)); };
        F<Button>("SaveImport").Click += delegate { var p = Folder("Choose a saves folder", App.Root); if (p != null) Try(() => BringSaves(Saves.Root(p), p)); };
        F<Button>("SaveExport").Click += delegate { if (!Saves.Any(App.SavesDir)) { Toast("There are no saves yet."); return; } var d = new Microsoft.Win32.SaveFileDialog { Title = "Save your progress as a file", Filter = "Potato save (*.zip)|*.zip", FileName = "Potato save " + DateTime.Now.ToString("yyyy-MM-dd HHmm") + ".zip" }; if (d.ShowDialog(Win) == true) Try(() => { Saves.Export(d.FileName); Toast(Running ? "Save exported, as of the game's last autosave." : "Save exported. Keep the file safe, or bring it in on another PC."); }); };
        F<Button>("SaveFile").Click += delegate { if (!Closed()) return; var d = new Microsoft.Win32.OpenFileDialog { Title = "Choose an exported save", Filter = "Potato save (*.zip)|*.zip" }; if (d.ShowDialog(Win) == true) Try(() => { try { BringSaves(Saves.Open(d.FileName), Path.GetFileName(d.FileName)); } finally { Saves.Tidy(); } }); };
        F<Button>("LogsOpen").Click += delegate { Try(() => Open(App.LogsDir)); };
        F<Button>("LogsZip").Click += delegate { var d = new Microsoft.Win32.SaveFileDialog { Filter = "Zip (*.zip)|*.zip", FileName = "Potato logs " + DateTime.Now.ToString("yyyy-MM-dd HHmm") + ".zip" }; if (d.ShowDialog(Win) == true) Try(() => { Tools.Bundle(d.FileName); Toast("Logs saved. They contain folder names from this PC, so look before you share them."); }); };
        F<RadioButton>("AdvFast").IsChecked = true; foreach (var x in new[] { "AdvFast", "AdvMode" }) F<RadioButton>(x).Checked += delegate { Advanced(); };
        F<Button>("AdvAdd").Click += delegate
        {
            string k = (F<ComboBox>("AdvName").Text ?? "").Trim().ToUpperInvariant(), v = F<TextBox>("AdvValue").Text.Trim();
            if (!Catalog.Options.Values.Any(o => o.Contains(k))) { Toast("Pick an option from the list."); return; }
            App.Put(AdvSection, k, v); F<ComboBox>("AdvName").Text = ""; F<TextBox>("AdvValue").Text = ""; Advanced(); Toast(k + " added.");
        };
    }
    static string SetsFolder() { Directory.CreateDirectory(GameSettings.SetsDir); return GameSettings.SetsDir; }
    readonly List<Action> binds = new List<Action>();
    void Bind(string box, Func<bool> get, Action<bool> set) { var c = F<CheckBox>(box); bool busy = false; Action read = () => { busy = true; c.IsChecked = get(); busy = false; }; binds.Add(read); read(); RoutedEventHandler h = delegate { if (!busy) Try(() => { set(c.IsChecked == true); foreach (var b in binds) b(); }); }; c.Checked += h; c.Unchecked += h; }
    bool Closed() { if (Running) Toast("Close the game first."); return !Running; }
    string Folder(string title, string at) { using (var d = new System.Windows.Forms.FolderBrowserDialog { Description = title, SelectedPath = Directory.Exists(at) ? at : App.Root }) return d.ShowDialog() == System.Windows.Forms.DialogResult.OK ? d.SelectedPath : null; }

    // ---- playing ---------------------------------------------------------------
    /// Loads a settings file, in the mode it was made for if the player wants that.
    void Bring(string path)
    {
        string m = GameSettings.ModeOf(path), at = App.Mode;
        if (m != null && m != at)
        {
            var c = Hardware.Best(); string no = c == null ? null : Hardware.Against(c, m);
            var a = MessageBox.Show(Win, "These settings were made for the mode " + App.Name(m) + ". You use " + App.Name(at) + " now." + (no == null ? "" : "\n\n" + no) + "\n\nChange to " + App.Name(m) + " as well?\n\nYes: change the mode and load the settings\nNo: load them in " + App.Name(at), "Potato", MessageBoxButton.YesNoCancel, MessageBoxImage.Question, no == null ? MessageBoxResult.Yes : MessageBoxResult.No);
            if (a == MessageBoxResult.Cancel) return; if (a == MessageBoxResult.Yes) F<RadioButton>("Use" + m).IsChecked = true;
        }
        bool more = GameSettings.HasMore(path) && Ask("This file also has settings for the window, the controller and the panels.\n\nTake those too?\n\nYes: everything, best for your own file\nNo: only the picture and game settings, best for a file from someone else");
        var left = new List<string>(); int n = GameSettings.Import(path, left, more); foreach (var b in binds) b(); Settings(); Refresh();
        Toast(n == 0 ? "That file has no settings Potato knows, so nothing was changed." : n + " settings loaded for " + App.Name(App.Mode) + ". Your old ones are kept as a backup.");
        if (left.Count > 0) Warn("Left out, because the game does not take the value in the file: " + string.Join(", ", left) + ".");
    }
    // ---- automatic settings: the mode and everything in it for this card ----------
    Dictionary<string, string> before; byte[] beforeFile;
    static readonly string[] AutoKeys = { "potato/mode", "fast/stream_budget", "fast/LARP_DSTORAGE_WORKERS", "fast/LARP_PRESENT_QUEUE", "potato/fitted_card", "game/console", "game/keep_fps", "game/card_limit" };
    void Automatic()
    {
        var c = Hardware.Best(); if (c == null) { Toast("No graphics card was found."); return; } if (!Closed() || prepare != null) return;
        var was = AutoKeys.ToDictionary(k => k, k => App.Config.Get(k.Split('/')[0], k.Split('/')[1])); var bytes = File.Exists(GameSettings.FilePath) ? File.ReadAllBytes(GameSettings.FilePath) : null;
        GameSettings.PutAway(App.Mode); Hardware.Automatic(c); before = was; beforeFile = bytes; Shown();
        Toast(App.Name(App.Mode) + " is set, with everything for " + c.Name.Replace("NVIDIA ", "") + ".");
    }
    void BackAgain()
    {
        if (before == null || !Closed() || prepare != null) return;
        foreach (var kv in before) App.Config.Set(kv.Key.Split('/')[0], kv.Key.Split('/')[1], kv.Value); App.Config.Save();
        if (beforeFile != null) File.WriteAllBytes(GameSettings.FilePath, beforeFile); before = null; GameSettings.Load(); Shown(); Toast("Your settings from before are back.");
    }
    void Shown() { ready = false; F<RadioButton>("Use" + App.Mode).IsChecked = true; ready = true; foreach (var b in binds) b(); Status(); Refresh(); }
    void PickMode(string m)
    {
        if (!ready || Running || App.Mode == m) return;
        Try(() => GameSettings.SwitchMode(App.Mode, m)); foreach (var b in binds) b(); Status(); Refresh();
        var c = Hardware.Best(); string no = c == null ? null : Hardware.Against(c, m); if (no != null) Toast(no);
    }
    public string LastSaveText() { var t = Saves.LastSave(App.SavesDir); return t == null ? "No autosave was found, so unsaved progress is lost." : "The last autosave was " + Files.Ago(t.Value) + ". Anything after that is lost."; }

    static Process ShaderMemory() { return Process.Start(new ProcessStartInfo("cmd.exe", "/c \"\"" + App.EngineExe(App.Mode) + "\" nv-profile --mb 1024 --exe " + App.Program + "\"") { UseShellExecute = true, Verb = "runas" }); }
    public void Play(bool backup = true)
    {
        if (modsBusy) { Warn("Wait for the mod operation to finish before starting the game."); return; }
        string mode = App.Mode, wrong = Runner.Problem(mode); if (wrong != null) { Warn(wrong); return; }
        if (prepare != null) { Warn("Shaders are still being prepared. Wait for that, or stop it on the Shaders page."); return; }
        if (!App.Quiet && !again && Shaders.Fresh(mode)) Toast("The first start prepares the shaders itself, with a count at the top of the picture. That takes a while, and only once.");
        else if (!App.Quiet && !again && !playAfter && !Shaders.Ready(mode))
        {
            var a = MessageBox.Show(Win, "The shaders for " + App.Name(mode) + " are not prepared yet, so the game would freeze often while it makes them.\n\nPrepare them first? The game starts by itself when that is done.\n\nYes: prepare, then play\nNo: play now", "Potato", MessageBoxButton.YesNoCancel, MessageBoxImage.Question, MessageBoxResult.Yes);
            if (a == MessageBoxResult.Cancel) return; if (a == MessageBoxResult.Yes) { playAfter = true; Prepare(new[] { mode }, false); return; }
        }
        if (parts != null) { Warn("The upscaling files are still being fetched."); return; }
        if (!App.Quiet && !again && !partsAsked && Parts.Missing() != null) { GetParts(true); return; }
        if (!App.Quiet && !again && Parts.AnrMissing && !GetAnr()) return; if (!App.Quiet && !again && Parts.OptiMissing && !GetOpti()) return;
        var nv = Hardware.Best(); var live = nv != null && nv.Nvidia ? Native.ReadCard() : null; string drv = live == null ? null : live.Driver;
        if (!App.Quiet && !again && drv != null && drv.StartsWith("621.") && App.Get("potato", "driver_told", "") != drv)
        {
            App.Put("potato", "driver_told", drv); // once for each driver version
            if (Ask("Your NVIDIA driver " + drv + " often crashes in this game. Of the PCs that sent reports, about one in three crashed inside a 621 driver, and far fewer with 617.\n\nOpen NVIDIA's download page now? Choose version 617.42 for your card there.\n\nNo: play now.")) { Process.Start(DriverPage); return; }
        }
        if (!App.Quiet && !again && App.Get("potato", "shader_memory", "") != "no")
        {
            // NVIDIA's driver ends the game with "device lost" (0x887A0005) once its memory for shaders, 512 MB as delivered, is full.
            int mb = Tools.ShaderMemory();
            if (mb > 0 && mb < 1024)
            {
                if (Ask("NVIDIA's driver keeps only " + mb + " MB for shaders, and the game can crash when that is full.\n\nSet it to 1024 MB for this game? Windows asks for administrator approval once.")) Try(() => { var p = ShaderMemory(); if (p != null) p.WaitForExit(30000); });
                else App.Put("potato", "shader_memory", "no");
            }
        }
        playAfter = false; long free = Runner.FreeGb(mode); double ram = Native.FreeRam();
        if (!App.Quiet && !again && free < 8 && !Ask("Only " + free + " GB is free on the drive. Below 8 GB the game can stutter or fail to save. Start anyway?")) return;
        if (!App.Quiet && !again && ram < 7 && !Ask("Only " + ram.ToString("0.0", CultureInfo.InvariantCulture) + " GB of memory is free, and the game uses about 10. Closing other programs first avoids stutter.\n\nUsing the most now: " + Tools.Heavy() + ".\n\nStart anyway?")) return;
        Warn(null); var g = new Runner(); g.Ended += (r, problem) => Win.Dispatcher.BeginInvoke(new Action(() => Over(problem)));
        try { g.Start(mode, backup); } catch (Exception e) { Warn("Potato could not start the game: " + e.Message); return; }
        bool back = again; again = false; Game = g; Status(); StepAside(g, back);
    }
    bool partsAsked;
    /// Upscaling files belong to their makers, so the player decides whether to fetch them.
    void GetParts(bool play)
    {
        string what = Parts.Missing(); if (what == null || parts != null || Running) return; partsAsked = true;
        if (!Ask("Get the upscaling files now?\n\nPotato needs " + what + " for a sharp picture and frame generation. They come straight from the makers' pages on GitHub, and every file is checked. Getting them means you accept the makers' licences, which are saved next to the files.\n\nWithout them the game runs, but slower and less sharp.")) { if (play) Play(); return; }
        var x = parts = new Parts(); Warn(null); F<RadioButton>("NavPlay").IsChecked = true;
        x.Changed += () => Win.Dispatcher.BeginInvoke(new Action(() => { if (parts == x) Status(); }));
        x.Ended += wrong => Win.Dispatcher.BeginInvoke(new Action(() => { parts = null; Status(); if (F<DockPanel>("PageSystem").IsVisible) SystemPage(); if (wrong != null) { partsAsked = false; if (wrong != "") Warn(wrong); return; } if (play) Play(); else Toast("The upscaling files are ready."); }));
        x.Start(); Status();
    }
    /// OptiScaler is a program of others, switched on in the settings: fetched only after a yes. True: play on without it.
    bool GetOpti()
    {
        if (!Ask("Get OptiScaler " + Parts.OptiVersion + " now?\n\nYou switched it on in the settings. It is a free program by other people (GPL-3.0) that swaps the upscaler while you play: XeSS, FSR or DLSS. Potato gets it from its own page on GitHub, about 70 MB, and checks the file.\n\nIn the game, Insert opens its menu. Do not use it in online games.\n\nNo: play without it, and the setting goes off.")) { App.Config.Set("fast", "LARP_OPTISCALER", "0"); Refresh(); return true; }
        var x = parts = new Parts { Opti = true }; Warn(null); F<RadioButton>("NavPlay").IsChecked = true;
        x.Changed += () => Win.Dispatcher.BeginInvoke(new Action(() => { if (parts == x) Status(); }));
        x.Ended += wrong => Win.Dispatcher.BeginInvoke(new Action(() => { parts = null; Status(); if (!string.IsNullOrEmpty(wrong)) Warn(wrong); else if (wrong == null) Play(); }));
        x.Start(); Status(); return false;
    }
    /// ANR is made by others and runs through OptiScaler: fetched only after a yes. True: play on without it.
    bool GetAnr(bool play = true)
    {
        if (!Ask("Get ANR frame generation " + Parts.AnrVersion + " now?\n\nYou picked it for frame generation. It is made by other people (apex-compute) and makes the extra pictures with a small neural network. It brings its own OptiScaler (GPL-3.0). Potato gets it from its page on GitHub, about 12 MB, and checks the file.\n\nIt is young: if the picture flickers or the game stops, pick another one on the Play page.\n\nNo: " + (play ? "play without it." : "keep the one you had."))) { App.Config.Set("fast", "LARP_ANR", "0"); Refresh(); return true; }
        var x = parts = new Parts { Anr = true }; Warn(null); F<RadioButton>("NavPlay").IsChecked = true;
        x.Changed += () => Win.Dispatcher.BeginInvoke(new Action(() => { if (parts == x) Status(); }));
        x.Ended += wrong => Win.Dispatcher.BeginInvoke(new Action(() => { parts = null; Status(); if (!string.IsNullOrEmpty(wrong)) Warn(wrong); else if (wrong == null) { if (play) Play(); else Toast("ANR is ready. It is used at the next start of the game."); } }));
        x.Start(); Status(); return false;
    }
    /// Potato stays on the screen until the game shows its own window, so it is clear that something happens.
    /// After a restart the new window is put in front, or the keys and the controller would not reach the game.
    async void StepAside(Runner g, bool front)
    {
        for (int i = 0; i < 240 && Game == g; i++) { if (g.Window != IntPtr.Zero)
            {
                await Task.Delay(400); if (Game != g) return; Win.WindowState = WindowState.Minimized; if (!front) return;
                bool ok = false; for (int t = 0; t < 12 && Game == g && !ok; t++) { ok = Native.ToFront(g.Window); await Task.Delay(300); }
                if (Game == g && ok) Native.ToFront(g.Window); App.Log("restarted game in front: " + ok); return;
            } await Task.Delay(250); }
    }
    const string DriverPage = "https://www.nvidia.com/en-us/drivers/";
    void Over(string problem)
    {
        bool reset = Game != null && Game.DriverReset, mods = Game != null && Game.ModsSuspected; again |= Game != null && Game.Again; Game = null; Try(GameSettings.ApplyPending);
        if (again) { Play(false); again = false; if (Game != null) return; }
        if (direct && problem == null) { Win.Close(); return; }
        Status(); Refresh(); Win.Show(); Win.WindowState = WindowState.Normal; Win.Activate(); if (problem == null) return;
        Warn(problem + " Details are on the Sessions page."); if (App.Quiet) return;
        if (reset) { if (Ask(problem + "\n\nStart the game again without extra frames, this one time? That leaves the card more memory and time. Your settings stay as they are.")) { Runner.Calm = true; Play(false); if (Game == null) Runner.Calm = false; } return; }
        if (!mods) { if (Ask(problem + "\n\nStart the game again?")) Play(false); return; }
        if (Ask(problem + "\n\nStart the game again without mods, this one time? If it does not crash then, a mod is the cause. Your mods stay installed.")) { Runner.NoMods = true; Play(false); if (Game == null) Runner.NoMods = false; }
    }
    /// The game's window in front, also when it was minimized.
    async void BackToGame()
    {
        var g = Game; var w = g.Window; if (w == IntPtr.Zero) { Toast("The game is still opening its window."); return; }
        if (Native.IsIconic(w)) { Native.ShowWindow(w, 9); await Task.Delay(200); }
        bool ok = false; for (int i = 0; i < 6 && Game == g && !ok; i++) { ok = Native.ToFront(w); if (!ok) await Task.Delay(150); }
        App.Log("back to the game: " + ok); if (!ok && Game == g) Toast("Windows did not let Potato bring the game to the front. Click it in the taskbar.");
    }
    /// Closes the game the normal way and starts it again when asked.
    public void End(bool restart) { if (!Running) return; again = restart; App.Log(restart ? "restart asked" : "quit asked"); var g = Game; if (!g.Close()) { g.Kill(); return; }
        // Should the game not go by itself, it is closed for it: Quit has to quit.
        var late = new DispatcherTimer { Interval = TimeSpan.FromSeconds(20) }; late.Tick += delegate { late.Stop(); if (Game == g && Running) { App.Log("still open after 20 s: closed for it"); g.Kill(); } }; late.Start(); }
    public void Force() { if (Running) { App.Log("forced to close"); Game.Kill(); } }

    void Status()
    {
        F<ComboBox>("CardPick").IsEnabled = !Running;
        var t = Saves.LastSave(App.SavesDir); var card = Hardware.Best(); string m = Running ? Game.Mode : App.Mode; if (Running && !Game.Live.Loaded) Game.Live.Update(); bool loading = Running && !Game.Live.Loaded; // the log says when the game is there
        F<TextBlock>("PlayTitle").Text = loading ? "Starting the game" : Running ? "Playing in " + App.Name(Game.Mode) : prepare != null ? "Preparing shaders" : parts != null ? "Getting files" : !File.Exists(App.GameExe) ? "Almost ready" : "Ready to play";
        string s = !File.Exists(App.GameExe) ? "Choose your game folder in Setup." : Running ? "Everything runs. Changes you make here are used after a restart." : Shaders.Ready(m) ? "Everything is prepared for " + App.Name(m) + "." : "The first start in " + App.Name(m) + " prepares shaders. Later starts are quick."; double part = 0;
        if (loading) { int most = Game.Live.ShadersMost, left = Game.Live.ShadersLeft; s = most > 0 && left > 0 ? "Loading shaders, " + left.ToString("N0", CultureInfo.InvariantCulture) + " left." : "The game window opens in a moment."; part = LoadPart(most > 0 ? 1 - (double)left / most : 0); }
        else if (Running && loadGame == Game && !loadKept) { loadKept = true; loadFull = DateTime.UtcNow; int took = (int)(DateTime.UtcNow - loadFrom).TotalSeconds; if (took >= 3 && took <= 900) App.Put("potato", "start_seconds", took.ToString(CultureInfo.InvariantCulture)); }
        else if (parts != null) { s = parts.Text + ". Straight from the maker, checked before it is used."; part = parts.Part; }
        else if (prepare != null) { s = App.Name(prepare.Mode ?? App.Mode) + ": " + prepare.Text + (prepare.Left == "" ? "" : ", " + prepare.Left) + (playAfter ? ". The game starts when this is done." : "."); part = prepare.Part; }
        bool full = !loading && parts == null && prepare == null && Loaded; if (full) { s = "The game is ready."; part = 1; }
        F<TextBlock>("PlayState").Text = s; F<TextBlock>("PlayText").Text = Running ? "Back to the game" : "Play"; F<Grid>("LoadBar").Visibility = full || loading || prepare != null || parts != null ? Visibility.Visible : Visibility.Collapsed; Part("LoadDone", "LoadLeft", part);
        F<TextBlock>("PillCard").Text = card == null ? "No graphics card found" : card.Name.Replace("NVIDIA ", "").Replace("GeForce ", "").Replace(" Laptop GPU", " Laptop") + ", " + Hardware.Size(card) + " settings"; F<TextBlock>("PillShaders").Text = Shaders.Ready(m) ? "Shaders ready" : "Shaders not prepared"; F<TextBlock>("PillSave").Text = t == null ? "No autosave yet" : "Autosave " + Files.Ago(t.Value);
        F<StackPanel>("RunningRow").Visibility = Running ? Visibility.Visible : Visibility.Collapsed; foreach (var x in App.Modes) F<RadioButton>("Use" + x).IsEnabled = !Running && !playAfter;
        F<TextBlock>("RailCard").Text = card == null ? "Potato" : card.Name.Replace("NVIDIA ", "").Replace("GeForce ", "").Replace(" Laptop GPU", " Laptop"); F<TextBlock>("RailState").Text = Running ? "Game is running" : prepare != null ? "Preparing shaders" : "Version " + App.Version + ", made by Alyong";
    }
    object loadGame; DateTime loadFrom, loadFull; double loadPart; bool loadKept;
    /// The game is there: the bar stands full for a moment before it goes.
    bool Loaded { get { return Running && loadKept && loadGame == Game && (DateTime.UtcNow - loadFull).TotalSeconds < 2.5; } }
    /// How far a start is: the shaders where the engine counts them, else the time against the last start's. It never goes back, and is full only once the game is there.
    double LoadPart(double shaders)
    {
        if (loadGame != Game) { loadGame = Game; loadFrom = DateTime.UtcNow; loadPart = 0; loadKept = false; }
        double last; if (!double.TryParse(App.Get("potato", "start_seconds", ""), NumberStyles.Float, CultureInfo.InvariantCulture, out last) || last < 3) last = 40;
        double t = (DateTime.UtcNow - loadFrom).TotalSeconds / last, time = t < 1 ? 0.9 * t : 0.9 + 0.08 * (1 - 1 / t);
        return loadPart = Math.Max(loadPart, Math.Max(0.03, Math.Min(0.98, Math.Max(time, 0.95 * shaders))));
    }
    void Part(string done, string left, double part) { part = Math.Max(0, Math.Min(1, part)); ((ColumnDefinition)Win.FindName(done)).Width = new GridLength(part, GridUnitType.Star); ((ColumnDefinition)Win.FindName(left)).Width = new GridLength(1 - part, GridUnitType.Star); }

    /// Choices side by side, for the picture settings on the Play page.
    void Seg(string host, string now, string[] values, string[] texts, Action<string> set)
    {
        var p = new StackPanel { Orientation = Orientation.Horizontal };
        for (int i = 0; i < values.Length; i++) { string v = values[i]; var b = new Button { Content = texts[i], Style = (Style)Application.Current.Resources["Seg"], Tag = (v == now).ToString() }; b.Click += delegate { Try(() => { set(v); Picture(); }); }; p.Children.Add(b); }
        F<Border>(host).Background = B("Raised"); F<Border>(host).CornerRadius = new CornerRadius(10); F<Border>(host).Padding = new Thickness(3); F<Border>(host).Child = p;
    }
    /// Who makes the extra pictures. ANR is a start option of its own that works through DLSS.
    internal void Maker(Setting maker, string v)
    {
        bool anr = v == "anr";
        if (anr != Parts.AnrOn) App.Put("fast", "LARP_ANR", anr ? "1" : "0");
        if (anr)
        {
            // One click does all it takes: extra pictures on, DLSS below it, and the files.
            var times = GameSettings.Find("frame_generation"); if ((GameSettings.Get(times) ?? "off") == "off") GameSettings.Set(times, "2x", Running);
            var up = GameSettings.Find("upscaler"); bool changed = GameSettings.Get(up) != "dlss"; if (changed) GameSettings.Set(up, "dlss", Running);
            if (Parts.AnrMissing && !App.Quiet && !Running && parts == null) { GetAnr(false); return; }
            if (changed) { Toast("ANR needs DLSS, so the upscaler is DLSS now."); return; }
        }
        else GameSettings.Set(maker, v, Running);
        if (Running) Toast("Used after a restart.");
    }
    /// The sizes worth a click: the usual ones of the screen's own shape, the screen's own, and the one in use.
    static string[] Sizes(string now)
    {
        int w = 0, h = 0; Native.ScreenSize(out w, out h);
        return PickSizes(w, h, now);
    }
    internal static string[] PickSizes(int w, int h, string now)
    {
        if (w < 1280 || h < 720) { w = 1920; h = 1080; }
        double shape = (double)w / h; Func<string, int[]> of = x => { var t = x.Split('x'); int a, b; return t.Length == 2 && int.TryParse(t[0], out a) && int.TryParse(t[1], out b) && b > 0 ? new[] { a, b } : null; };
        var all = GameSettings.Find("resolution").Choices.Where(x => { var t = of(x); return t != null && Math.Abs((double)t[0] / t[1] - shape) < 0.04 && t[0] <= w; }).OrderBy(x => of(x)[0]).ToList();
        var usual = all.Where(x => new[] { 720, 800, 1080, 1200, 1440, 1600, 2160, 2400 }.Contains(of(x)[1])).ToList();
        if (usual.Count < 2) usual = new[] { "1280x720", "1920x1080" }.Concat(usual).ToList(); // a shape of its own: ultrawide
        string own = w + "x" + h; if (!usual.Contains(own) && of(own) != null) usual.Add(own);
        if (of(now) != null && !usual.Contains(now)) usual.Add(now);
        return usual.Distinct().OrderBy(x => of(x)[0] * of(x)[1]).ToArray();
    }
    // The game keeps these four values and never looks at them, so they are not offered. A shared settings file may still name them.
    static readonly string[] Idle = { "desired_fps", "graphics_quality_preset", "texture_quality", "sharpen_intensity", "larp_anr" }; // ANR is picked with the other frame generators
    void Picture()
    {
        var times = GameSettings.Find("frame_generation"); var maker = GameSettings.Find("frame_generator"); var c = Hardware.Best(); string t = GameSettings.Get(times) ?? "off", m = Parts.AnrOn ? "anr" : GameSettings.Get(maker) ?? "", look = GameSettings.Look();
        bool anr = AnrFits || m == "anr";
        Seg("SegTimes", t, new[] { "off", "2x", "3x", "4x" }, new[] { "Off", "2x", "3x", "4x" }, v => { GameSettings.Set(times, v, Running); if ((v == "3x" || v == "4x") && m == "xess") Toast("XeSS is made for 2x on this kind of card. 3x and 4x can show black lines and ghosting" + (anr ? "; ANR suits them better." : ".") + (Running ? " Used after a restart." : "")); else if (Running) Toast("Used after a restart."); });
        Seg("SegMaker", m, new[] { "xess", "fsr", "dlss", "mvfg", "anr" }.Take(anr ? 5 : 4).ToArray(), new[] { "XeSS", "FSR", "DLSS", "MVFG", "ANR" }.Take(anr ? 5 : 4).ToArray(), v => Maker(maker, v));
        var window = GameSettings.Find("display_mode"); var size = GameSettings.Find("resolution"); var up = GameSettings.Find("upscaler"); var mode = GameSettings.Find("upscaler_mode");
        Action<Setting, string> put = (s, v) => { GameSettings.Set(s, v, Running); if (Running) Toast("Used after a restart."); };
        Seg("SegWindow", GameSettings.Get(window) ?? "borderless", new[] { "borderless", "windowed" }, new[] { "Full screen", "Window" }, v => put(window, v));
        string big = GameSettings.Get(size) ?? ""; var sizes = Sizes(big);
        Seg("SegSize", big, sizes, sizes.Select(x => x.Replace("x", " x ")).ToArray(), v => put(size, v));
        string upscaler = GameSettings.Get(up) ?? ""; bool rtx = c == null || c.Rtx; int skip = rtx || upscaler == "dlss" ? 0 : 1;
        Seg("SegUp", upscaler, new[] { "dlss", "fsr", "xess", "off" }.Skip(skip).ToArray(), new[] { "DLSS", "FSR", "XeSS", "Off" }.Skip(skip).ToArray(), v => { if (m == "anr" && v != "dlss") { Toast("ANR works only with DLSS. Pick another one at \"Made by\" first."); return; } put(up, v); });
        Seg("SegUpMode", GameSettings.Get(mode) ?? "", new[] { "performance", "balanced", "quality", "ultra quality", "native" }, new[] { "Performance", "Balanced", "Quality", "Ultra Quality", "Native" }, v => put(mode, v));
        var cap = GameSettings.Find("frame_rate"); string most = GameSettings.Get(cap) ?? "default"; if (most == "default") most = "30"; var caps = new List<string> { "30", "40", "60" }; if (Native.ScreenRate() > 100) caps.Add("120"); if (!caps.Contains(most)) caps.Add(most);
        Seg("SegCap", most, caps.ToArray(), caps.Select(x => x == "uncapped" ? "None" : x + " fps").ToArray(), v => put(cap, v));
        Seg("SegConsole", App.Console, new[] { "series-s", "series-x" }, new[] { "Series S", "Series X" }, v => { if (v == App.Console || !Closed()) return; if (v == "series-x" && c != null && c.Gb < 7.2 && !Ask("Series X uses far more video memory than Series S. With " + Math.Round(c.Gb) + " GB expect slow or missing textures and low frame rates.\n\nUse it anyway?")) return; App.Put("game", "console", v); Status(); Toast("The next start prepares the shaders for this console mode."); });
        bool best = c != null && Hardware.Mode(c) == App.Mode && look == "card" && App.Console == Hardware.Console(c); F<TextBlock>("AutoState").Text = c == null ? "No graphics card found." : best ? "In use: everything is set for your card." : "Picks the mode for your card and sets everything in it, the frame cap too.";
        F<Button>("AutoSet").IsEnabled = c != null && !best && !Running; F<Button>("AutoUndo").Visibility = before != null && !Running ? Visibility.Visible : Visibility.Collapsed;
        F<TextBlock>("PictureNote").Text = (look == null ? "These are your own settings. " : "") + (t == "off" ? "Only the pictures the game draws are shown." : m == "anr" ? "ANR makes the extra pictures with a small neural network, up to 6x. It is made by other people: if the picture flickers or the game stops, pick another one." : m == "mvfg" ? "MVFG runs on every card and makes 2x to 6x." : t != "2x" && (m == "fsr" || m == "xess" && !(c != null && c.Intel) || m == "dlss" && !(c != null && Regex.IsMatch(c.Name, @"RTX [45]\d\d\d"))) ? (m == "xess" ? "XeSS" : m == "fsr" ? "FSR" : "DLSS") + " makes no more than 2x on your card, so MVFG makes the " + t + "." : m == "xess" ? "XeSS moves smoothest. It costs a few frames more than FSR." : m == "fsr" ? "FSR is the lightest and runs on every card." : m == "dlss" ? (c != null && Regex.IsMatch(c.Name, @"RTX [45]\d\d\d") ? "DLSS runs on your card." : "DLSS frame generation needs an RTX 40 or newer card. On yours, FSR takes its place.") : "");
    }
    async void Refresh()
    {
        var all = await Task.Run(() => Session.List()); var last = all.FirstOrDefault(x => x.Fps.Count > 1);
        foreach (var e in App.Modes)
        {
            var x = all.FirstOrDefault(i => i.Mode == e && i.Fps.Count > 5);
            F<TextBlock>(e + "Info").Text = x == null ? "Not played yet" : string.Format(CultureInfo.InvariantCulture, "Last time {0:0.0} fps, more with frame generation", x.Average);
            F<Border>(e + "Best").Visibility = Hardware.Best() != null && Hardware.Mode(Hardware.Best()) == e ? Visibility.Visible : Visibility.Collapsed;
        }
        F<TextBlock>("ChartTitle").Text = last == null ? "Last session" : "Last session, " + last.Average.ToString("0.0", CultureInfo.InvariantCulture) + " fps average";
        F<TextBlock>("ChartNote").Text = last == null ? "Your frame rate shows up here after you play." : last.Title + ". Counted before frame generation; the dashed line is 15 fps.";
        foreach (var b in binds) b(); Picture(); chart.Fps = last == null ? new List<double>() : last.Fps; chart.InvalidateVisual();
    }

    // ---- pages -------------------------------------------------------------------
    void Settings()
    {
        if (!ready) return; string q = F<TextBox>("Search").Text.Trim();
        var list = (q == "" ? Catalog.Page(group) : Catalog.All.OrderBy(s => s.Place).Where(s => (s.Label + " " + s.Help + " " + s.Id + " " + s.Group + " " + s.Section).IndexOf(q, StringComparison.OrdinalIgnoreCase) >= 0)).Where(s => !Idle.Contains(s.Id));
        foreach (RadioButton x in F<StackPanel>("Chips").Children) x.IsChecked = q == "" && (string)x.Content == group; // a search looks through all pages
        string head = null; var rows = new List<Row>();
        foreach (var s in list) { string h = q != "" ? s.Group + ", " + s.Section.ToLowerInvariant() : group == Catalog.Often ? s.Group : s.Section; rows.Add(new Row(s, this) { Head = h == head ? null : h }); head = h; }
        F<ListBox>("Rows").ItemsSource = rows; if (rows.Count > 0) F<ListBox>("Rows").ScrollIntoView(rows[0]); F<TextBlock>("NoRows").Visibility = rows.Count == 0 ? Visibility.Visible : Visibility.Collapsed; SettingChanged();
    }
    /// ANR takes the place of DLSS frame generation, so it needs an RTX card.
    internal static bool AnrFits { get { var c = Hardware.Best(); return c != null && c.Rtx; } }
    /// One choice can change others (ANR brings DLSS and 2x), so every line shown looks again.
    internal void RowsAgain() { var rows = F<ListBox>("Rows").ItemsSource as IEnumerable<Row>; if (rows != null) foreach (var r in rows) r.Again(); }
    public void SettingChanged() { foreach (var b in binds) b(); F<TextBlock>("SettingsNote").Text = Running ? (GameSettings.Pending == 0 ? "The game is running. Changes here are used after a restart." : GameSettings.Pending + " changes are waiting. Press F10 in the game and choose Restart to use them.") : "Used the next time the game starts. The defaults suit your graphics card."; }

    /// What takes the next key or mouse button pressed in the window, after Set on the keyboard page.
    public Action<int> NextKey;
    public void Safely(Action f) { Try(f); }
    void Keys()
    {
        string path = App.KeysFile(App.Mode); bool there = File.Exists(path); NextKey = null;
        F<TextBlock>("KeysNote").Text = !there ? "The key file is missing. Standard keys makes a new one." : "The mouse turns the camera as soon as you move it. The left button shoots, the right one aims. Use Set and press a key, or type several keys with a comma between them. F9 and F10 belong to Potato.";
        F<Button>("KeysLayout").Content = there && KeyMap.Layout(IniFile.Load(path, false)) == "second" ? "Standard layout" : "Second layout"; F<ListBox>("KeyRows").ItemsSource = there ? KeyMap.Rows(IniFile.Load(path, false), this) : null;
    }

    string ModsDir { get { string p = App.Get("potato", "mods_folder", ""); if (p == "") p = App.Get("potato", "mods_last", ""); if (p == "") p = "mods"; return App.Full(p); } }
    void ModsSwitch(bool on) { string p = ModsDir; Directory.CreateDirectory(p); App.Config.Set("potato", "mods_last", p); App.Put("potato", "mods_folder", on ? p : ""); if (F<DockPanel>("PageMods").IsVisible) Mods(); }
    List<Plugin> plugins; string pluginsOf; bool modsBusy;
    /// Asks the pages of the mods, each once; `again` asks all of them anew.
    /// Asks the pages of the mods once when Potato opens, so a new version is seen without opening the tab. Nothing is changed by itself.
    void ModsAtStart() { Try(() => { if (Plugin.From == null && !Release.Wanted || plugins != null) return; string dir = ModsDir; plugins = Plugin.List(dir); pluginsOf = dir; if (plugins.Any(p => p.Page != null)) LookForMods(false); }); }
    void ModsBadge() { int n = plugins == null ? 0 : plugins.Count(p => p.Newer && p.Version != null); F<RadioButton>("NavMods").Content = n == 0 ? "Mods and add-ons" : "Mods and add-ons (" + n + " new)"; }
    void LookForMods(bool again)
    {
        if (modsBusy || plugins == null) return; var ask = plugins.Where(p => again || !p.Looked).ToList(); modsBusy = true; if (again) Mods();
        Task.Run(() => { foreach (var p in ask) p.Look(); }).ContinueWith(r => { modsBusy = false; ModsBadge(); if (F<DockPanel>("PageMods").IsVisible) Mods(); if (again) Toast(plugins.Any(p => p.Newer && p.Version != null) ? "Newer versions are out." : ask.Any(p => p.Wrong != null) ? "Some pages could not be read." : "Your mods are up to date."); }, TaskScheduler.FromCurrentSynchronizationContext());
    }
    /// Kerosene and the ViceHook that comes in its archive, for a mods folder without them.
    void GetKerosene()
    {
        if (!Closed() || modsBusy) return; string dir = ModsDir; Directory.CreateDirectory(dir); var p = new Plugin { Dir = dir, Name = "Kerosene.asi", On = true }; modsBusy = true; Mods();
        Task.Run(() => p.Look()).ContinueWith(r =>
        {
            modsBusy = false; Mods(); if (!p.CanGet) { Toast(p.Wrong ?? "Its page has no file that Potato can use."); return; }
            if (!Ask("Get Kerosene " + p.Newest + " with ViceHook (" + Files.Nice(p.Size) + ", github.com/" + p.Page + ")?\n\nIt is made by other people, not by Potato. Mods run code on your PC and can cause crashes. This also turns on Use mods.")) return;
            modsBusy = true; Mods(); string bad = null;
            Task.Run(() => { try { p.Get(x => { }); } catch (Exception e) { App.Log("ERROR plugin " + p.Name + ": " + e); bad = e.Message; } }).ContinueWith(q => { modsBusy = false; plugins = null; if (bad == null) ModsSwitch(true); Mods(); ModsBadge(); Toast(bad != null ? "Not installed. " + bad : "Kerosene is ready. F4 opens its menu in the game."); }, TaskScheduler.FromCurrentSynchronizationContext());
        }, TaskScheduler.FromCurrentSynchronizationContext());
    }
    void GetMods(List<Plugin> which)
    {
        if (!Closed() || modsBusy || which.Count == 0) return;
        if (!Ask("Update " + string.Join(", ", which.Select(p => p.Name + " to " + p.Newest + " (" + Files.Nice(p.Size) + ", github.com/" + p.Page + ")")) + "?\n\nMods are made by other people, not by Potato. The versions you have now are kept, and Undo update brings them back.")) return;
        modsBusy = true; Mods(); var bad = new List<string>();
        Task.Run(() => { foreach (var p in which) try { p.Get(x => { }); } catch (Exception e) { App.Log("ERROR plugin " + p.Name + ": " + e); bad.Add(p.Name + ": " + e.Message); } }).ContinueWith(r => { modsBusy = false; ModsBadge(); Mods(); Toast(bad.Count > 0 ? "Not updated, nothing was changed. " + bad[0] : which.Count == 1 ? which[0].Name + " is updated." : which.Count + " mods are updated."); }, TaskScheduler.FromCurrentSynchronizationContext());
    }
    void InstallFeaturedMod(Action install, string name)
    {
        if (!Closed() || modsBusy) return;
        if (!string.IsNullOrEmpty(App.Busy())) { Toast("Close the game or stop shader preparation first."); return; }
        modsBusy = true; Mods();
        Task.Run(install).ContinueWith(task =>
        {
            modsBusy = false; plugins = null; Mods();
            if (task.IsFaulted)
            {
                var error = task.Exception.GetBaseException();
                App.Log("ERROR installing " + name + ": " + error);
                Toast(name + " could not be installed. " + error.Message);
            }
            else Toast(name + " is installed. Enable it when you want to use it.");
        }, TaskScheduler.FromCurrentSynchronizationContext());
    }

    Border FeaturedModCard(string name, string note, string button, Action action)
    {
        var row = new DockPanel();
        var install = Btn(button, action, !modsBusy);
        install.Margin = new Thickness(16, 0, 0, 0);
        DockPanel.SetDock(install, Dock.Right);
        row.Children.Add(install);
        var words = new StackPanel();
        words.Children.Add(T(name, "H2"));
        words.Children.Add(T(note, "Note"));
        row.Children.Add(words);
        return Card(row);
    }

    void FeaturedModRows(StackPanel list, string dir)
    {
        string script = FeaturedMods.Guardian;
        bool enabled = File.Exists(script), installed = enabled || File.Exists(script + ".off");
        list.Children.Add(FeaturedModCard("Adaptive FPS Guardian",
            "Adjusts traffic and crowds when frametimes rise. Its default profile targets 8 GB cards.",
            !installed ? "Install with VISE" : enabled ? "Disable" : "Enable", () =>
            {
                if (!installed) { InstallFeaturedMod(FeaturedMods.InstallGuardian, "Adaptive FPS Guardian"); return; }
                if (!Closed() || !string.IsNullOrEmpty(App.Busy())) return;
                Try(() => { File.Move(enabled ? script : script + ".off", enabled ? script + ".off" : script); Mods(); });
            }));
        if (!plugins.Any(p => string.Equals(p.Name, FeaturedMods.Garage, StringComparison.OrdinalIgnoreCase)))
            list.Children.Add(FeaturedModCard("AllGarages99",
                "Optional garage capacity expansion for compatible game builds. Back up your save before enabling.",
                "Install", () => InstallFeaturedMod(() => FeaturedMods.InstallGarage(dir), "AllGarages99")));
    }

    void Mods()
    {
        foreach (var b in binds) b(); string dir = ModsDir; F<TextBox>("ModsPath").Text = App.Shown(dir); var list = F<StackPanel>("ModList"); list.Children.Clear();
        if (plugins == null || pluginsOf != dir || !plugins.Select(p => p.At).OrderBy(x => x).SequenceEqual(Plugin.List(dir).Select(p => p.At).OrderBy(x => x))) { plugins = Plugin.List(dir); pluginsOf = dir; }
        F<TextBlock>("ModsNote").Text = plugins.Count == 0 ? "No mods in this folder. Put .asi or .dll files there." : "Updates come from each mod's own page on GitHub. What an update replaces is kept in the folder mods-backup.";
        var check = F<Button>("ModsCheck"); check.Visibility = plugins.Count == 0 ? Visibility.Collapsed : Visibility.Visible; check.IsEnabled = !modsBusy; var due = plugins.Where(p => p.Newer && p.CanGet && p.Version != null).ToList(); check.Content = modsBusy ? "Working" : due.Count > 1 ? "Update all " + due.Count : "Check for updates";
        if (!plugins.Any(p => p.Name.Equals("Kerosene.asi", StringComparison.OrdinalIgnoreCase)))
        {
            var row = new DockPanel(); var get = Btn(modsBusy ? "Working" : "Get it", GetKerosene, !modsBusy); System.Windows.Automation.AutomationProperties.SetAutomationId(get, "GetKerosene"); get.VerticalAlignment = VerticalAlignment.Center; get.Margin = new Thickness(16, 0, 0, 0); DockPanel.SetDock(get, Dock.Right); row.Children.Add(get);
            var words = new StackPanel(); words.Children.Add(T("Kerosene with ViceHook", "H2")); words.Children.Add(T("A trainer and the script hook that other mods run on. Made by ACDevkit and 0x000NULL (MIT licence). Comes straight from its page on GitHub, always the newest version.", "Note")); row.Children.Add(words); list.Children.Add(Card(row));
        }
        FeaturedModRows(list, dir);
        foreach (var x in plugins)
        {
            var p = x; var c = new CheckBox { Content = p.Name, IsChecked = p.On };
            RoutedEventHandler h = delegate { if (!Closed() || modsBusy) { Mods(); return; } Try(() => { string from = p.At; bool on = c.IsChecked == true; File.Move(from, Path.Combine(dir, on ? p.Name : p.Name + ".off")); p.On = on; }); }; c.Checked += h; c.Unchecked += h;
            var box = new StackPanel(); box.Children.Add(c); var foot = new DockPanel(); var links = new StackPanel { Orientation = Orientation.Horizontal, VerticalAlignment = VerticalAlignment.Center }; DockPanel.SetDock(links, Dock.Right); foot.Children.Add(links); foot.Children.Add(T(p.About, "Note")); box.Children.Add(foot);
            Action<string, Action> link = (t, f) => { var b = Btn(t, f, !modsBusy); b.Style = (Style)Application.Current.Resources["Link"]; b.Margin = new Thickness(16, 0, 0, 0); links.Children.Add(b); };
            if (p.Newer) { if (p.CanGet) link("Update to " + p.Newest, () => GetMods(new List<Plugin> { p })); else link("Open its page", () => Try(() => Process.Start("https://github.com/" + p.Page + "/releases"))); }
            if (p.CanUndo) link("Undo update", () => { if (Closed() && Ask("Put back the version of " + p.Name + " from before the last update?")) Try(() => { p.Undo(); plugins = null; Mods(); Toast("The earlier version is back."); }); });
            if (!p.WithKerosene) link(p.Page == null ? "Set its page" : "Change page", () =>
            {
                links.Visibility = Visibility.Collapsed; var row = new DockPanel { Margin = new Thickness(0, 8, 0, 4) }; var t = new TextBox { Text = p.Page == null ? "" : "https://github.com/" + p.Page }; System.Windows.Automation.AutomationProperties.SetName(t, "GitHub page of " + p.Name);
                var save = Btn("Save", () => { if (!p.SetPage(t.Text)) { Toast("That is not a page on GitHub. It looks like github.com/owner/name."); return; } Mods(); LookForMods(false); }); save.Margin = new Thickness(8, 0, 0, 0); DockPanel.SetDock(save, Dock.Right); row.Children.Add(save); row.Children.Add(t); box.Children.Add(row); t.Focus();
            });
            list.Children.Add(Card(box));
        }
        if (Release.Wanted && !App.Quiet && !modsBusy && plugins.Any(p => !p.Looked && p.Page != null)) LookForMods(false);
        var tr = new CheckBox { Content = "Built-in trainer in the F10 menu", IsChecked = App.Get("fast", "LARP_TRAINER", "0") == "1" }; RoutedEventHandler th = delegate { App.Put("fast", "LARP_TRAINER", tr.IsChecked == true ? "1" : null); }; tr.Checked += th; tr.Unchecked += th; list.Children.Add(Card(tr));
    }

    void BringSaves(string from, string name)
    {
        if (!Closed()) return; if (from == null || !Saves.Any(from)) { Toast("There are no saves of this game in that folder."); return; }
        var theirs = Saves.LastSave(from); var ours = Saves.LastSave(App.SavesDir);
        if (Ask("Replace Potato's saves with the ones from " + name + "?\n\nThose were last saved " + (theirs == null ? "at an unknown time" : Files.Ago(theirs.Value)) + ". Potato's were last saved " + (ours == null ? "never" : Files.Ago(ours.Value)) + ".\n\nPotato's current saves are backed up first.")) Try(() => { Saves.Replace(from); SavesPage(); Toast("Saves replaced."); });
    }
    void SavesPage()
    {
        var t = Saves.LastSave(App.SavesDir); F<TextBlock>("SavesNote").Text = (t == null ? "No story save found yet." : "Last autosave " + Files.Ago(t.Value) + ".") + " Potato copies your saves at every start and keeps the newest " + Saves.Keep + ". Copies you make yourself are never removed.";
        var list = F<StackPanel>("SaveList"); list.Children.Clear();
        foreach (var s in Saves.List()) { var c = s; list.Children.Add(Line(c.Title, (c.Own ? "Your own copy, " : "") + c.Detail, null, "Restore", () => { if (Closed() && Ask("Go back to the saves from " + c.Title + "? Your current saves are backed up first.")) Try(() => { Saves.Replace(c.Path); SavesPage(); Toast("Saves restored."); }); })); }
    }

    void ShadersPage()
    {
        var host = F<StackPanel>("ShaderCards"); host.Children.Clear(); bool free = prepare == null && !Running; var p = new StackPanel(); var card = new Border { Style = (Style)Application.Current.Resources["Card"], Margin = new Thickness(0, 0, 10, 12), Child = p };
        if (prepare != null)
        {
            p.Children.Add(T((prepare.All ? "Compiling everything for " : "Preparing ") + (prepare.Mode == "fastest" ? "Ultra Performance" : "the modes with ray tracing"), "H2")); int at = Array.IndexOf(prepare.Queue, prepare.Mode) + 1;
            var n = T(prepare.Text + (prepare.Left == "" ? "" : ", " + prepare.Left) + (prepare.Queue.Length > 1 ? ". Part " + Math.Max(1, at) + " of " + prepare.Queue.Length + "." : "."), "Note"); n.Margin = new Thickness(0, 3, 0, 12); p.Children.Add(n);
            var bar = new Grid { Height = 8, Margin = new Thickness(0, 0, 0, 14) }; bar.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(Math.Max(0.002, prepare.Part), GridUnitType.Star) }); bar.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(Math.Max(0, 1 - prepare.Part), GridUnitType.Star) });
            var back = new Border { Background = B("Line"), CornerRadius = new CornerRadius(4) }; Grid.SetColumnSpan(back, 2); bar.Children.Add(back); bar.Children.Add(new Border { Background = B("Glow"), CornerRadius = new CornerRadius(4) }); p.Children.Add(bar);
            var st = Btn("Stop", () => prepare.Stop()); st.HorizontalAlignment = HorizontalAlignment.Left; p.Children.Add(st);
        }
        else
        {
            p.Children.Add(T("For " + App.Name(App.Mode), "H2")); var n = T("Prepare shaders does what the game really uses. Compile everything does every shader in the game, also for places you have not visited. That takes much longer, and the PC gets hot. You can stop at any time and continue later.", "Note"); n.Margin = new Thickness(0, 3, 0, 14); p.Children.Add(n);
            var order = new[] { App.Store(App.Mode) }; var w = new WrapPanel(); var one = Btn("Prepare shaders", () => Prepare(order, false), free); one.Style = (Style)Application.Current.Resources["Primary"]; w.Children.Add(one);
            var all = Btn("Compile everything", () => { if (Ask("Compile every shader in the game? This can take hours. Keep the laptop plugged in with room for air around it.")) Prepare(order, true); }, free); all.Margin = new Thickness(8, 0, 0, 0); w.Children.Add(all); p.Children.Add(w);
        }
        host.Children.Add(card);
        var c = Btn("Clear", () => { if (Closed() && Ask("Delete all prepared shaders? Saves and settings stay. Preparing them again takes a long time.")) Try(() => { Shaders.Clear(App.Mode); ShadersPage(); }); }, free);
        foreach (var m in App.Stores)
        {
            bool done = Shaders.Ready(m), full = Shaders.Ready(m, true), mine = m == App.Store(App.Mode);
            host.Children.Add(Line(m == "fastest" ? "Without ray tracing (Ultra Performance)" : "With ray tracing (all other modes)", (full ? "Everything is compiled." : done ? "Prepared." : "Not prepared yet.") + (mine ? "" : " Choose that mode first to prepare it."), full || done ? "Sprout" : "Skin", null, null));
        }
        var all_ = Line("Space on the drive", "Counting", null, c); host.Children.Add(all_);
        Task.Run(() => Shaders.Size(App.Mode)).ContinueWith(r => { var t = ((DockPanel)all_.Child).Children.OfType<StackPanel>().Last().Children.OfType<TextBlock>().Last(); t.Text = Files.Nice(r.Result) + " for all modes together. The list of what the game used has " + Shaders.Known(App.Mode).ToString("N0", CultureInfo.InvariantCulture) + " entries."; }, TaskScheduler.FromCurrentSynchronizationContext());
    }
    void Prepare(string[] modes, bool all)
    {
        if (prepare != null || Running) return; if (Shaders.Fresh(App.Mode)) { playAfter = false; Warn("Play once first. The game's first start prepares the shaders itself, and from then on it can be done from here."); return; }
        var x = new Shaders(); prepare = x; Warn(null);
        x.Changed += () => Win.Dispatcher.BeginInvoke(new Action(() => { if (prepare != x) return; Status(); if (F<ScrollViewer>("PageShaders").IsVisible) ShadersPage(); }));
        x.Ended += wrong => Win.Dispatcher.BeginInvoke(new Action(() =>
        {
            prepare = null; bool go = playAfter; if (wrong != null) playAfter = false; Status(); if (F<ScrollViewer>("PageShaders").IsVisible) ShadersPage();
            if (wrong == "") return; if (wrong != null) { Warn(wrong); return; } if (go) Play(); else Toast("Shaders are ready.");
        }));
        x.Start(modes, all); Status(); if (F<ScrollViewer>("PageShaders").IsVisible) ShadersPage();
    }

    // ---- one button for all that Potato can put right ------------------------------
    class Fix { public string Name; public Action Do; public string Admin; }
    /// What is not as it should be on this PC and can be put right from here, in the order it is done.
    List<Fix> Fixes()
    {
        var l = new List<Fix>(); var c = Hardware.Best(); if (c == null) return l;
        if (Hardware.Mode(c) != App.Mode || GameSettings.Look() != "card" || App.Console != Hardware.Console(c)) l.Add(new Fix { Name = "Set the mode and all settings for " + Plain(c) + " (your own settings are kept, Undo on the Play page brings them back)", Do = Automatic });
        string exe = App.EngineExe(App.Mode); bool fast; using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\DirectX\UserGpuPreferences")) fast = k != null && (k.GetValue(exe) as string ?? "").Contains("GpuPreference=2");
        if (!fast && Hardware.Found.Count > 1) l.Add(new Fix { Name = "Let Windows always run the game on the fast graphics card", Do = () => { using (var k = Microsoft.Win32.Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\DirectX\UserGpuPreferences")) k.SetValue(exe, "GpuPreference=2;"); } });
        const string key = @"HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers"; bool plan; using (var k = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\GraphicsDrivers")) plan = k == null || k.GetValue("HwSchMode") == null || Convert.ToInt32(k.GetValue("HwSchMode")) == 2;
        if (!plan) l.Add(new Fix { Name = "Turn on hardware-accelerated GPU scheduling", Admin = "reg add " + key + " /v HwSchMode /t REG_DWORD /d 2 /f" });
        if (c.Gb < 7.2 && Hardware.DriverTime() < 8) l.Add(new Fix { Name = "Give the graphics driver 10 seconds before Windows resets it, against crashes in heavy scenes", Admin = "reg add " + key + " /v TdrDelay /t REG_DWORD /d 10 /f" });
        if (Parts.Missing() != null && parts == null) l.Add(new Fix { Name = "Get the missing upscaling files", Do = () => GetParts(false) });
        else if (File.Exists(App.GameExe) && !Shaders.Ready(App.Mode) && !Shaders.Fresh(App.Mode)) l.Add(new Fix { Name = "Prepare the shaders", Do = () => Prepare(App.Stores, false) });
        return l;
    }
    void FixCard(StackPanel host)
    {
        var l = Fixes(); var s = new StackPanel(); s.Children.Add(T(l.Count == 0 ? "Everything is set" : l.Count == 1 ? "1 thing can be better" : l.Count + " things can be better", "H2"));
        var n = T(l.Count == 0 ? "Potato found nothing it could put right. A yellow dot below is something only you or Windows can change." : string.Join("\n", l.Select(f => "\u2022  " + f.Name)), "Note"); n.Margin = new Thickness(0, 5, 0, l.Count == 0 ? 0 : 13); s.Children.Add(n);
        if (l.Count > 0) { var b = new Button { Name = "FixAll", Content = "Fix everything", Style = (Style)Application.Current.Resources["Primary"], HorizontalAlignment = HorizontalAlignment.Left, IsEnabled = !Running && prepare == null && parts == null }; System.Windows.Automation.AutomationProperties.SetAutomationId(b, "FixAll"); b.Click += delegate { Try(FixAll); }; s.Children.Add(b); }
        var card = Card(s); card.Padding = new Thickness(20, 16, 20, 17); host.Children.Add(card);
    }
    void FixAll()
    {
        if (!Closed() || prepare != null || parts != null) return; var l = Fixes(); if (l.Count == 0) return; var admin = l.Where(f => f.Admin != null).ToList();
        if (!Ask("Potato does this now:\n\n" + string.Join("\n", l.Select(f => "- " + f.Name)) + (admin.Count == 0 ? "" : "\n\nWindows asks for administrator approval once. " + (admin.Count == 1 ? "That change counts" : "Those " + admin.Count + " changes count") + " after Windows has been restarted.") + "\n\nGo on?")) return;
        bool restart = false; string wrong = null; var last = l.Where(f => f.Do != null).Reverse().FirstOrDefault(f => f.Name.StartsWith("Get ") || f.Name.StartsWith("Prepare "));
        foreach (var f in l.Where(f => f.Do != null && f != last)) try { f.Do(); } catch (Exception e) { App.Log("ERROR fix: " + e); wrong = e.Message; }
        if (admin.Count > 0) try
        {
            using (var p = Process.Start(new ProcessStartInfo("cmd.exe", "/c " + string.Join(" && ", admin.Select(f => f.Admin))) { UseShellExecute = true, Verb = "runas", WindowStyle = ProcessWindowStyle.Hidden })) if (p != null) p.WaitForExit(20000);
            bool time = admin.Any(f => f.Admin.Contains("TdrDelay")); restart = !time || Hardware.DriverTime() == 10; if (time && restart) App.Put("potato", "driver_time", "1"); if (!restart) wrong = "Windows did not take the change.";
        }
        catch (System.ComponentModel.Win32Exception) { wrong = "Without the approval the Windows settings stay as they are."; }
        SystemPage(); Toast(wrong ?? (restart ? "Done. Restart Windows once, so everything counts." : "Done.")); if (last != null) last.Do();
    }

    void SystemPage()
    {
        var host = F<StackPanel>("Checks"); host.Children.Clear(); double ram, page; Native.Memory(out ram, out page); var c = Native.ReadCard(); var inv = CultureInfo.InvariantCulture;
        Action<string, string, bool, string, Action> add = (t, d, ok, b, f) => host.Children.Add(Line(t, d, ok ? "Sprout" : "Skin", b, f));
        var gpu = Hardware.Best(); FixCard(host); Head(host, "Graphics card");
        if (gpu == null) add("Graphics card", "Windows did not show a graphics card. Update its driver.", false, null, null);
        else { add(gpu.Name, Hardware.About(gpu), gpu.Gb >= 5.2 && gpu.RayTracing && gpu.MeshShaders, null, null); }
        if (c != null) { bool risky = c.Driver != null && c.Driver.StartsWith("621."); add("NVIDIA driver " + c.Driver, risky ? "Players report 616.92 and 617.42 as the most stable. Versions that start with 621 often crash or have frame generation problems." : "No known problem.", !risky, risky ? "NVIDIA's driver page" : null, () => Process.Start(DriverPage)); }
        if (gpu != null && gpu.Amd)
        {
            string v = Hardware.AmdDriver(); if (v != null) add("AMD driver " + v, "If crashes began with a new driver, go back to the one before. Potato has no list of good and bad AMD versions yet.", true, "AMD's driver page", () => Process.Start("https://www.amd.com/en/support/download/drivers.html"));
            bool safe = Radeon.Safe; add("Safer shaders for Radeon", (safe ? "On. " : "Off. ") + "They leave out a step that can make AMD's driver reset when the city loads (0x887A0005). It turns on by itself after such a crash. After a change the shaders are prepared again, once.", true, safe ? "Turn off" : "Turn on", () => { if (!Closed() || prepare != null) return; Radeon.Set(!safe); SystemPage(); Status(); });
        }
        Head(host, "Memory and drive"); add("Memory", ram.ToString("0", inv) + " GB of RAM.", ram > 15, null, null); add("Page file", page.ToString("0", inv) + " GB. The game wants 16 GB or more.", page >= 15, "Open Windows settings", () => Process.Start("SystemPropertiesPerformance.exe"));
        long free = Runner.FreeGb(App.Mode); add("Drive space", free + " GB free.", free >= 20, free >= 20 ? null : "Free up space", () => Process.Start("ms-settings:storagesense")); add("Free memory now", Native.FreeRam().ToString("0.0", inv) + " GB free. Using the most: " + Tools.Heavy() + ".", Native.FreeRam() >= 7, null, null); Head(host, "Files"); { bool there = File.Exists(App.GameExe); var gone = there ? GameFiles.Missing(false) : new List<string>(); var cut = there ? GameFiles.Short() : new List<string>(); add("Game files", !there ? "Not found. Choose the folder in Setup." : gone.Count > 0 ? "Missing: " + GameFiles.List(gone) + ". Copy the game again in full." : cut.Count > 0 ? "Smaller than they should be: " + GameFiles.List(cut) + ". The copy may not have finished." : "All game files are there.", there && gone.Count + cut.Count == 0, null, null); }
        { string e = App.Mode, home = App.EngineDir(e), run = App.RunDir(e); var miss = new[] { App.EngineExe(e), Path.Combine(run, @"D3D12\D3D12Core.dll"), App.ShaderDir(e) }.Where(f => !File.Exists(f) && !Directory.Exists(f)).Select(Path.GetFileName).ToList(); add("Engine files", miss.Count == 0 ? "All files are there." : "Missing: " + string.Join(", ", miss), miss.Count == 0, null, null); }
        { string miss = Parts.Missing(); add("Upscaling files", miss == null ? "All files for this card are there." : "Missing: " + miss + ".", miss == null, miss == null || parts != null ? null : "Get them", () => GetParts(false)); }
        var makers = FileMaker.All.Where(m => m.Here).ToList(); if (makers.Count > 0)
        {
            Head(host, "Graphics files of NVIDIA, AMD, Intel and others"); var due = makers.Where(m => m.Newer).ToList();
            host.Children.Add(Line(makersBusy != null ? makersBusy : "Updates", "From the makers' own pages on GitHub, checked before they are used. The version you have now is kept, so you can go back. Newer is not always better: if something looks wrong, go back.", null, makersBusy != null ? null : due.Count > 1 ? "Update all " + due.Count : "Check for updates", () => { if (due.Count > 1) GetMakers(due); else LookForMakers(true); }));
            foreach (var x in makers) { var m = x; add(m.Name, m.About, !m.Newer, makersBusy != null ? null : m.Newer ? "Update to " + m.Newest : m.Backup != null ? "Go back" : null, () => { if (m.Newer) GetMakers(new List<FileMaker> { m }); else if (Closed() && Ask("Go back to the version of " + m.Name + " from before the last update?")) Try(() => { m.Undo(); SystemPage(); Toast("The earlier version is back."); }); }); }
            if (Release.Wanted && !App.Quiet && makersBusy == null && makers.Any(m => !m.Looked)) LookForMakers(false);
        }
        Head(host, "Windows"); using (var k = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\GraphicsDrivers")) { bool on = k != null && Convert.ToInt32(k.GetValue("HwSchMode", 0)) == 2; add("Hardware-accelerated GPU scheduling", on ? "On." : "Off. Frame generation works better with it on. Windows has to restart after a change.", on, on ? null : "Open Windows settings", () => Process.Start("ms-settings:display-advancedgraphics")); }
        bool pref; using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\DirectX\UserGpuPreferences")) pref = k != null && (k.GetValue(App.EngineExe(App.Mode)) as string ?? "").Contains("GpuPreference=2");
        add("Graphics card choice", pref ? "Windows always runs the game on the fast card." : "Windows decides which graphics card to use.", pref, pref ? null : "Always use the fast card", () => { using (var k = Microsoft.Win32.Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\DirectX\UserGpuPreferences")) k.SetValue(App.EngineExe(App.Mode), "GpuPreference=2;"); SystemPage(); });
        int wait = Hardware.DriverTime(); bool ours = App.Get("potato", "driver_time", "") == "1" && wait == 10;
        bool boost = SmartBoost.Mode != "off"; add("Smart boost", (boost ? "On. " : "Off. ") + "While you play, the game goes before other programs, Windows runs at Best performance when plugged in, and known apps such as Discord, Spotify and game stores rest. Open browsers are asked to close, never forced, and stay closed. The rest is set back afterwards. The same switch is on the Play page.", true, boost ? "Turn off" : "Turn on", () => { F<CheckBox>("OptBoost").IsChecked = !boost; SystemPage(); });
        add("Time for the graphics driver", wait >= 8 ? "Windows gives the driver " + wait + " seconds before it resets it." : "Windows resets the driver when one piece of work takes over " + wait + " seconds. A small card can need longer in heavy scenes, and the reset closes the game (0x887A0005). 10 seconds can prevent that. Needs administrator approval and a restart of Windows.", true, ours ? "Back to 2 seconds" : wait >= 8 ? null : "Give it 10 seconds", () => Try(() =>
        {
            using (var p = Process.Start(new ProcessStartInfo("reg.exe", (ours ? "delete" : "add") + @" HKLM\SYSTEM\CurrentControlSet\Control\GraphicsDrivers /v TdrDelay " + (ours ? "" : "/t REG_DWORD /d 10 ") + "/f") { UseShellExecute = true, Verb = "runas", WindowStyle = ProcessWindowStyle.Hidden })) if (p != null) p.WaitForExit(15000);
            bool done = Hardware.DriverTime() == (ours ? 2 : 10); if (done) App.Put("potato", "driver_time", ours ? "" : "1"); SystemPage(); Toast(done ? "Changed. It counts after Windows has been restarted." : "Windows did not take the change.");
        }));
        if (c != null) add("NVIDIA shader memory", "Raising this can help when the game stops with a \"device lost\" error. Needs administrator approval.", true, "Set to 1 GB", () => Try(() => ShaderMemory()));
    }
    string makersBusy;
    void MakersDone(string said) { makersBusy = null; if (F<DockPanel>("PageSystem").IsVisible) SystemPage(); if (said != null) Toast(said); }
    void LookForMakers(bool again)
    {
        if (makersBusy != null) return; makersBusy = "Looking for updates"; if (again) SystemPage(); var ask = FileMaker.All.Where(m => m.Here && (again || !m.Looked)).ToList();
        Task.Run(() => { foreach (var m in ask) m.Look(); }).ContinueWith(r => MakersDone(!again ? null : ask.Any(m => m.Newer) ? "Newer versions are out." : ask.Any(m => m.Wrong != null) ? "Some pages could not be read." : "Your graphics files are up to date."), TaskScheduler.FromCurrentSynchronizationContext());
    }
    void GetMakers(List<FileMaker> which)
    {
        if (!Closed() || makersBusy != null || which.Count == 0) return;
        if (!Ask("Update " + string.Join(", ", which.Select(m => m.Name + " to " + m.Newest + " (" + Files.Nice(m.Size) + ")")) + "?\n\nThe files come from their makers' pages on GitHub and every one is checked. Getting them means you accept the makers' licences. The versions you have now are kept, and Go back brings them back.")) return;
        makersBusy = "Updating"; SystemPage(); var bad = new List<string>(); int last = -1;
        Task.Run(() => { foreach (var m in which) try { var y = m; m.Get(x => { int p = (int)(x * 100); if (p == last) return; last = p; Win.Dispatcher.BeginInvoke(new Action(() => { if (makersBusy != null) { makersBusy = "Updating " + y.Name + ", " + p + "%"; if (p % 5 == 0 && F<DockPanel>("PageSystem").IsVisible) SystemPage(); } })); }); } catch (Exception e) { App.Log("ERROR graphics files " + m.Name + ": " + e); bad.Add(m.Name + ": " + e.Message); } })
            .ContinueWith(r => MakersDone(bad.Count > 0 ? "Not updated, the earlier files are still used. " + bad[0] : which.Count == 1 ? which[0].Name + " is updated." : which.Count + " are updated."), TaskScheduler.FromCurrentSynchronizationContext());
    }
    /// All graphics cards of this PC, to choose the one the game runs on.
    bool cardsShown;
    static string Plain(Card c) { return c.Name.Replace("(R)", "").Replace("(TM)", "").Replace("NVIDIA ", "").Replace("GeForce ", "").Replace("AMD ", "").Replace(" Laptop GPU", " Laptop"); }
    void Cards()
    {
        var box = F<ComboBox>("CardPick"); var all = Hardware.Found; string mine = App.Get("potato", "card", "");
        cardsShown = false; box.ItemsSource = new[] { "Automatic" + (Hardware.Auto == null ? "" : " (" + Plain(Hardware.Auto) + ")") }.Concat(all.Select(c => Plain(c) + (c.BuiltIn ? ", built-in" : ", " + Math.Round(c.Gb) + " GB") + (c.Key.EndsWith(")") && c.Key != c.Id ? c.Key.Substring(c.Id.Length) : "") + (c.Asked && !c.MeshShaders ? ", cannot run the game" : ""))).ToList();
        box.SelectedIndex = mine == "" ? 0 : all.FindIndex(c => c.Key == mine) + 1; box.IsEnabled = !Running;
        F<TextBlock>("CardNote").Text = all.Count == 0 ? "Windows did not show a graphics card" : (all.Count == 1 ? "1 card" : all.Count + " cards") + " found in this PC" + (mine != "" && all.All(c => c.Key != mine) ? ". The one you chose is gone, so Potato chooses" : ""); cardsShown = true;
    }
    void PickCard()
    {
        if (!cardsShown) return; int i = F<ComboBox>("CardPick").SelectedIndex; if (i < 0) return; if (!Closed() || prepare != null) { Cards(); return; }
        var was = Hardware.Best(); Hardware.Choose(i == 0 ? null : Hardware.Found[i - 1]); var now = Hardware.Best(); App.Log("graphics card: " + (i == 0 ? "automatic" : now.Key));
        if (now != null && (was == null || was.Key != now.Key)) { FitCard(now); App.Put("potato", "fitted_card", now.Id); if (Parts.Missing() != null) GetParts(false); }
        Cards(); Status(); if (now != null && now.Asked && !now.MeshShaders) Toast(Plain(now) + " cannot run the game. Pick another card or Automatic.");
    }

    /// The first start on a PC fits the card without a question; later, when the player may have settings of their own, it asks.
    void FitCard(Card c, bool first = false)
    {
        if (!Closed() || prepare != null || !first && !Ask("Set Potato to fit this PC?\n\nCard: " + c.Name + ", " + Hardware.Size(c) + " settings\nMode: " + App.Name(Hardware.Mode(c)) + "\n\nYour current settings are kept in a backup file.")) return;
        Hardware.Fit(c); ready = false; F<RadioButton>("Use" + App.Mode).IsChecked = true; ready = true; Status(); SystemPage(); Toast("Potato now fits " + c.Name + ".");
    }
    void Logs() { var host = F<StackPanel>("LogList"); host.Children.Clear(); Task.Run(() => Session.List()).ContinueWith(r => { host.Children.Clear(); if (r.Result.Count == 0) host.Children.Add(T("Nothing here yet. Play once and come back.", "Note")); foreach (var s in r.Result) { var x = s; host.Children.Add(Line(x.Title, x.Detail, null, "Open log", () => Process.Start("notepad.exe", "\"" + x.Path + "\""))); } }, TaskScheduler.FromCurrentSynchronizationContext()); }

    void Setup()
    {
        var p = F<StackPanel>("SetupList"); p.Children.Clear(); Head(p, "Game");
        p.Children.Add(Line("Game folder", App.Shown(App.GameDir), File.Exists(App.GameExe) ? "Sprout" : "Beet", "Change", () => { var d = Folder("Choose the folder with game_scarlett_master.exe", App.GameDir); if (d == null) return; if (!File.Exists(Path.Combine(d, "game_scarlett_master.exe"))) { Toast("game_scarlett_master.exe is not in that folder."); return; } App.Put("potato", "game_folder", d); Setup(); Status(); }));
        Head(p, "Memory"); Pick(p, "Memory for streaming", "3072 is the lowest that kept autosave, the phone and the map working on a 4 GB card. When the game runs out it gets more for a while by itself.", "fast", "stream_budget", new[] { "3072", "3584", "4096", "auto" }, new[] { "3072 MB", "3584 MB", "4096 MB", "Automatic" });
        Pick(p, "Video memory limit", "The most video memory the game may use. Automatic takes what Windows allows, which is best for most cards. Lower it when you record or stream at the same time.", "game", "card_limit", new[] { "auto", "2816", "3072", "4096", "5120", "6144", "7168", "8192", "10240", "12288" }, new[] { "Automatic", "2816 MB", "3072 MB", "4096 MB", "5120 MB", "6144 MB", "7168 MB", "8192 MB", "10240 MB", "12288 MB" });
        Head(p, "While playing"); Pick(p, "Save backups to keep", "One is made every time the game starts.", "potato", "save_backups", new[] { "3", "5", "10", "20" }, new[] { "3", "5", "10", "20" }, "5");
        Pick(p, "Keep the frame rate up", "When the game itself falls below this, far and small things, grass and passers-by are thinned until the scene is light again. What is near stays as it is, and so does every setting you changed yourself. Automatic uses the number that suits the mode.", "game", "keep_fps", new[] { "auto", "0", "15", "18", "22", "25", "30" }, new[] { "Automatic", "Off", "15 fps", "18 fps", "22 fps", "25 fps", "30 fps" });
        Pick(p, "60 Hz while playing", "Sets the main screen to 60 Hz during the game, which evens out low frame rates on a fast screen. Potato puts it back afterwards.", "game", "screen_60hz", new[] { "0", "1" }, new[] { "Off", "On" }, "0");
        Head(p, "Potato"); Pick(p, "Look for updates", "When Potato opens it looks on its page on GitHub for a newer version and tells you. It sends nothing about you, and installs nothing by itself. You can also check yourself, or roll back to an earlier version, at the bottom left.", "potato", "check_updates", new[] { "1", "0" }, new[] { "On", "Off" }, "1");
        p.Children.Add(Line("Desktop shortcuts", "Makes two: the launcher, and one that goes straight into the game.", null, "Create", () => Try(() => { Shortcut("Potato", "", "Potato launcher"); Shortcut("Play (Potato)", "--play", "Straight into the game"); Toast("Two shortcuts are on your desktop."); })));
        p.Children.Add(Line("About", "Potato " + App.Version + ", made by Alyong for cards with 4 GB and tested on an RTX 3050 laptop. Other cards get settings that should suit them. The engine is open source under the GPL-3.0 licence. Its authors and terms are in the licences folder, which has to stay with Potato if you share it. The width of the first-person view is from Native First Person by 0xAuro. The Mods tab can get Kerosene by ACDevkit and ViceHook by 0x000NULL, both under the MIT licence.", null, "Open licences", () => Open(Path.Combine(App.Root, "licences"))));
    }
    void Head(StackPanel p, string text) { var t = T(text, "H2"); t.FontSize = 17; t.Margin = new Thickness(4, p.Children.Count == 0 ? 0 : 14, 0, 8); p.Children.Add(t); }
    static void Shortcut(string name, string args, string about) { dynamic sh = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell")); dynamic l = sh.CreateShortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), name + ".lnk")); l.TargetPath = Path.Combine(App.Root, "Potato.exe"); l.Arguments = args; l.WorkingDirectory = App.Root; l.Description = about; l.Save(); }
    void Pick(StackPanel p, string title, string about, string sec, string key, string[] values, string[] texts, string other = "auto")
    {
        var c = new ComboBox { Width = 180, VerticalAlignment = VerticalAlignment.Center }; System.Windows.Automation.AutomationProperties.SetName(c, title); string now = App.Get(sec, key, other); var v = values.ToList(); var t = texts.ToList(); if (!v.Contains(now)) { v.Add(now); t.Add(now); }
        c.ItemsSource = t; c.SelectedIndex = v.IndexOf(now); c.SelectionChanged += delegate { if (c.SelectedIndex >= 0) Try(() => App.Put(sec, key, v[c.SelectedIndex])); }; p.Children.Add(Line(title, about, null, c));
    }
    string AdvSection { get { return F<RadioButton>("AdvMode").IsChecked == true ? App.Mode : "fast"; } }
    void Advanced()
    {
        string e = AdvSection; F<ComboBox>("AdvName").ItemsSource = Catalog.Options["fast"];
        F<ListBox>("AdvRows").ItemsSource = App.Config.Items(e).Where(kv => kv.Key.Contains("_") && kv.Key == kv.Key.ToUpperInvariant()).Select(kv => new Pair { Label = kv.Key, Value = kv.Value, Changed = x => Try(() => App.Put(e, kv.Key, x)), ResetCommand = new Do(() => { App.Put(e, kv.Key, null); Advanced(); }) }).ToList();
    }

    public async void Shots(string dir)
    {
        Directory.CreateDirectory(dir); var root = F<Border>("Frame");
        foreach (var n in pages) { F<RadioButton>("Nav" + n).IsChecked = true; await Task.Delay(n == "Play" || n == "Logs" || n == "Shaders" ? 2500 : 700); Save(root, B("Soil"), Path.Combine(dir, n + ".png")); }
        F<RadioButton>("NavPlay").IsChecked = true; F<ScrollViewer>("PagePlay").ScrollToVerticalOffset(480); await Task.Delay(400); Save(root, B("Soil"), Path.Combine(dir, "Play middle.png")); F<ScrollViewer>("PagePlay").ScrollToEnd(); await Task.Delay(700); Save(root, B("Soil"), Path.Combine(dir, "Play end.png"));
        F<RadioButton>("NavSettings").IsChecked = true; foreach (var g in Catalog.Groups) { group = g; Settings(); await Task.Delay(300); Save(root, B("Soil"), Path.Combine(dir, "Settings " + g + ".png")); }
        F<TextBox>("Search").Text = "texture"; await Task.Delay(600); Save(root, B("Soil"), Path.Combine(dir, "Search.png"));
        Win.Close();
    }
    public static void Save(FrameworkElement e, Brush back, string file)
    {
        e.UpdateLayout(); var v = new DrawingVisual(); var r = new Rect(0, 0, e.ActualWidth, e.ActualHeight); using (var d = v.RenderOpen()) { d.DrawRectangle(back, null, r); d.DrawRectangle(new VisualBrush(e), null, r); }
        var b = new RenderTargetBitmap((int)r.Width, (int)r.Height, 96, 96, PixelFormats.Pbgra32); b.Render(v); var p = new PngBitmapEncoder(); p.Frames.Add(BitmapFrame.Create(b)); using (var f = File.Create(file)) p.Save(f);
    }

    // ---- small parts ---------------------------------------------------------------
    TextBlock T(string text, string style) { return new TextBlock { Text = text, Style = (Style)Application.Current.Resources[style] }; }
    Button Btn(string text, Action f, bool on = true) { var b = new Button { Content = text, IsEnabled = on }; b.Click += delegate { f(); }; return b; }
    Border Card(UIElement c) { return new Border { Style = (Style)Application.Current.Resources["Card"], Padding = new Thickness(18, 9, 18, 9), Margin = new Thickness(0, 0, 10, 7), Child = c }; }
    Border Line(string title, string detail, string dot, string button, Action f) { return Line(title, detail, dot, button == null ? null : new Button { Content = button, VerticalAlignment = VerticalAlignment.Center, Command = new Do(() => Try(f)) }); }
    Border Line(string title, string detail, string dot, FrameworkElement right)
    {
        var d = new DockPanel(); if (right != null) { DockPanel.SetDock(right, Dock.Right); right.Margin = new Thickness(16, 0, 0, 0); d.Children.Add(right); }
        if (dot != null) { var e = new System.Windows.Shapes.Ellipse { Width = 9, Height = 9, Fill = B(dot), Margin = new Thickness(0, 6, 13, 0), VerticalAlignment = VerticalAlignment.Top }; DockPanel.SetDock(e, Dock.Left); d.Children.Add(e); }
        var s = new StackPanel { VerticalAlignment = dot == null ? VerticalAlignment.Center : VerticalAlignment.Top }; s.Children.Add(new TextBlock { Text = title, FontSize = 15, TextWrapping = TextWrapping.Wrap }); var n = T(detail, "Note"); n.Margin = new Thickness(0, 2, 0, 0); s.Children.Add(n); d.Children.Add(s); var b = Card(d); b.Padding = new Thickness(18, 13, 18, 13); return b;
    }
}
