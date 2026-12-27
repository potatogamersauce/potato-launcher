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
    const string Unset = "Game default";
    readonly Setting s; readonly Launcher ui; readonly Dictionary<string, string> shown = new Dictionary<string, string>();
    public List<string> Choices { get; private set; }
    public Row(Setting s, Launcher ui)
    {
        this.s = s; this.ui = ui; Choices = new List<string> { Unset }; shown[Unset] = null;
        foreach (var c in s.Choices) Add(c, Nice(c));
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
    public string Label { get { return s.Label; } }
    public string Help { get { return s.Help; } }
    public string Value
    {
        get { return Text(GameSettings.Get(s)); }
        set
        {
            if (value == null || !shown.ContainsKey(value) || value == Value) return;
            GameSettings.Set(s, shown[value], ui.Running); foreach (var p in new[] { "Value", "ResetText", "ResetShown" }) Tell(p); ui.SettingChanged();
        }
    }
    public string Tags { get { return GameSettings.Overruled(s) ? "Set in Advanced, so this choice is not used." : ""; } }
    public Visibility TagsShown { get { return Tags == "" ? Visibility.Collapsed : Visibility.Visible; } }
    string Def { get { return GameSettings.Default(s); } }
    public string ResetText { get { return Def == null ? "Use the game default" : "Use the setting for your card: " + Nice(Def); } }
    public Visibility ResetShown { get { return string.Equals(Def, GameSettings.Get(s), StringComparison.OrdinalIgnoreCase) ? Visibility.Collapsed : Visibility.Visible; } }
    public ICommand ResetCommand { get { return new Do(() => { if (Def != null && !shown.Values.Contains(Def, StringComparer.OrdinalIgnoreCase)) Add(Def, Nice(Def)); Value = Text(Def); }); } }
    public event PropertyChangedEventHandler PropertyChanged;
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

class Launcher
{
    public readonly Window Win; public Runner Game; readonly Chart chart; readonly string[] pages = { "Play", "Settings", "Keys", "Mods", "Saves", "Shaders", "System", "Logs", "Setup", "Advanced" };
    readonly bool direct; bool again, ready; string group = "Display"; Shaders prepare; Parts parts; bool playAfter; readonly DispatcherTimer toast = new DispatcherTimer { Interval = TimeSpan.FromSeconds(5) }, tick = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) }; int ticks;
    public bool Running { get { return Game != null; } }
    T F<T>(string n) where T : class { return Win.FindName(n) as T; }
    Brush B(string k) { return (Brush)Application.Current.Resources[k]; }
    /// The dusk picture, drawn for Potato. The start screen in the game shows the same one.
    public static ImageBrush Art() { return new ImageBrush(Image("dusk.jpg")) { Stretch = Stretch.UniformToFill, AlignmentY = AlignmentY.Center }; }
    public static ImageSource Image(string res) { var b = new BitmapImage(); b.BeginInit(); b.StreamSource = App.Resource(res); b.CacheOption = BitmapCacheOption.OnLoad; b.EndInit(); b.Freeze(); return b; }

    public Launcher(bool direct)
    {
        this.direct = direct; Win = (Window)XamlReader.Load(App.Resource("main.xaml")); Win.Icon = Image("potato.png"); F<Image>("Logo").Source = Image("potato.png"); F<TextBlock>("RailVersion").Text = "Version " + App.Version; F<Border>("Hero").Background = Art();
        chart = new Chart { Ink = B("Skin"), Line = B("Line"), Muted = B("Muted") }; F<Border>("ChartHost").Child = chart;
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
        Wire(); ready = true; Status(); Refresh(); Release.Tidy(); if (Release.From != null || !App.Quiet && Release.Wanted) Win.Loaded += delegate { LookForUpdate(false); };
        if (!App.Quiet && !direct) Win.Loaded += delegate { Win.Dispatcher.BeginInvoke(new Action(() => Try(() => { if (Hardware.Moved()) { FitCard(Hardware.Best()); App.Put("potato", "fitted_card", Hardware.Best().Id); } if (Parts.Missing() != null) GetParts(false); })), DispatcherPriority.Background); };
    }
    public void Toast(string t) { F<TextBlock>("ToastText").Text = t; F<Border>("Toast").Visibility = Visibility.Visible; toast.Stop(); toast.Start(); }
    public void Warn(string t) { F<TextBlock>("WarnText").Text = t; F<Border>("Warn").Visibility = t == null ? Visibility.Collapsed : Visibility.Visible; if (t != null) { App.Log("notice: " + t); F<RadioButton>("NavPlay").IsChecked = true; } }
    bool Ask(string t) { return MessageBox.Show(Win, t, "Potato", MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.No) == MessageBoxResult.Yes; }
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
        F<Button>("Play").Click += delegate { if (Running) { var w = Game.Window; if (w != IntPtr.Zero) Native.SetForegroundWindow(w); } else Play(); };
        F<Button>("Restart").Click += delegate { if (Ask("Restart the game? " + LastSaveText())) End(true); };
        F<Button>("Quit").Click += delegate { if (Ask("Quit the game? " + LastSaveText())) End(false); };
        foreach (var box in new[] { "OptUltimate", "AddUltimate" }) Bind(box, () => App.Get("potato", "ultimate_edition", "1") == "1", on => App.Put("potato", "ultimate_edition", on ? "1" : "0"));
        foreach (var box in new[] { "OptVice", "AddVice" }) Bind(box, () => App.Get("potato", "vice_city_pack", "1") == "1", on => App.Put("potato", "vice_city_pack", on ? "1" : "0"));
        var rain = GameSettings.Find("rain_fix"); Bind("OptRain", () => GameSettings.Get(rain) != "off", on => { GameSettings.Set(rain, on ? "on" : "off", Running); if (Running) Toast("Used after a restart. In the game, F10 changes it at once."); });
        Bind("OptMods", () => App.Get("potato", "mods_folder", "") != "", on => ModsSwitch(on)); Bind("ModsOn", () => App.Get("potato", "mods_folder", "") != "", on => ModsSwitch(on));
        Bind("OptIntro", () => App.Get("game", "skip_intro", "1") == "1", on => App.Put("game", "skip_intro", on ? "1" : "0"));
        var hud = GameSettings.Find("perf_overlay"); Bind("OptHud", () => (GameSettings.Get(hud) ?? "0") != "0", on => GameSettings.Set(hud, on ? "mini" : "0", Running));

        foreach (var g in Catalog.Groups) { var c = new RadioButton { Content = g, GroupName = "grp", Style = (Style)Application.Current.Resources["Chip"], IsChecked = g == group }; string n = g; c.Checked += delegate { group = n; F<TextBox>("Search").Text = ""; Settings(); }; F<WrapPanel>("Chips").Children.Add(c); }
        F<TextBox>("Search").TextChanged += delegate { F<TextBlock>("SearchHint").Visibility = F<TextBox>("Search").Text == "" ? Visibility.Visible : Visibility.Collapsed; Settings(); };
        F<Button>("Reset").Click += delegate { if (Closed() && Ask("Go back to the settings Potato has for your graphics card? Your current settings are kept in a backup file.")) Try(() => { GameSettings.Restore(); Settings(); Toast("The settings for your card are back."); }); };
        F<Button>("Import").Click += delegate { if (!Closed()) return; var d = new Microsoft.Win32.OpenFileDialog { Title = "Choose a settings file", Filter = "Settings (*.ini)|*.ini", InitialDirectory = SetsFolder() }; if (d.ShowDialog(Win) == true) Try(() => Bring(d.FileName)); };
        F<Button>("Export").Click += delegate { var d = new Microsoft.Win32.SaveFileDialog { Title = "Save your settings as a file", Filter = "Settings (*.ini)|*.ini", FileName = "Potato settings " + App.Name(App.Mode) + ".ini", InitialDirectory = SetsFolder() }; if (d.ShowDialog(Win) == true) Try(() => { GameSettings.Export(d.FileName); Toast("Settings saved. You can share the file: it has no folders or names of this PC in it."); }); };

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
    /// ANR is a closed beta of others that runs through OptiScaler: fetched only after a yes. True: play on without it.
    bool GetAnr()
    {
        if (!Ask("Get ANR frame generation " + Parts.AnrVersion + " now?\n\nYou switched it on in the settings. It is a test version by other people (apex-compute) that makes extra pictures with a small neural network. It brings its own OptiScaler (GPL-3.0). Potato gets it from its page on GitHub, about 12 MB, and checks the file.\n\nIt can flicker or stop the game. If that happens, switch it off again.\n\nNo: play without it, and the setting goes off.")) { App.Config.Set("fast", "LARP_ANR", "0"); Refresh(); return true; }
        var x = parts = new Parts { Anr = true }; Warn(null); F<RadioButton>("NavPlay").IsChecked = true;
        x.Changed += () => Win.Dispatcher.BeginInvoke(new Action(() => { if (parts == x) Status(); }));
        x.Ended += wrong => Win.Dispatcher.BeginInvoke(new Action(() => { parts = null; Status(); if (!string.IsNullOrEmpty(wrong)) Warn(wrong); else if (wrong == null) Play(); }));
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
    void Over(string problem)
    {
        bool mods = Game != null && Game.ModsSuspected; again |= Game != null && Game.Again; Game = null; Try(GameSettings.ApplyPending);
        if (again) { Play(false); again = false; if (Game != null) return; }
        if (direct && problem == null) { Win.Close(); return; }
        Status(); Refresh(); Win.Show(); Win.WindowState = WindowState.Normal; Win.Activate(); if (problem == null) return;
        Warn(problem + " Details are on the Sessions page."); if (App.Quiet) return;
        if (!mods) { if (Ask(problem + "\n\nStart the game again?")) Play(false); return; }
        if (Ask(problem + "\n\nStart the game again without mods, this one time? If it does not crash then, a mod is the cause. Your mods stay installed.")) { Runner.NoMods = true; Play(false); if (Game == null) Runner.NoMods = false; }
    }
    /// Closes the game the normal way and starts it again when asked.
    public void End(bool restart) { if (!Running) return; again = restart; App.Log(restart ? "restart asked" : "quit asked"); var g = Game; if (!g.Close()) { g.Kill(); return; }
        // Should the game not go by itself, it is closed for it: Quit has to quit.
        var late = new DispatcherTimer { Interval = TimeSpan.FromSeconds(20) }; late.Tick += delegate { late.Stop(); if (Game == g && Running) { App.Log("still open after 20 s: closed for it"); g.Kill(); } }; late.Start(); }
    public void Force() { if (Running) { App.Log("forced to close"); Game.Kill(); } }

    void Status()
    {
        var t = Saves.LastSave(App.SavesDir); var card = Hardware.Best(); string m = Running ? Game.Mode : App.Mode; bool loading = Running && !Game.Live.Loaded;
        F<TextBlock>("PlayTitle").Text = loading ? "Starting the game" : Running ? "Playing in " + App.Name(Game.Mode) : prepare != null ? "Preparing shaders" : parts != null ? "Getting files" : !File.Exists(App.GameExe) ? "Almost ready" : "Ready to play";
        string s = !File.Exists(App.GameExe) ? "Choose your game folder in Setup." : Running ? "Everything runs. Changes you make here are used after a restart." : Shaders.Ready(m) ? "Everything is prepared for " + App.Name(m) + "." : "The first start in " + App.Name(m) + " prepares shaders. Later starts are quick."; double part = 0;
        if (loading) { int most = Game.Live.ShadersMost, left = Game.Live.ShadersLeft; s = most > 0 && left > 0 ? "Loading shaders, " + left.ToString("N0", CultureInfo.InvariantCulture) + " left." : "The game window opens in a moment."; part = most > 0 ? 1 - (double)left / most : 0; }
        else if (parts != null) { s = parts.Text + ". Straight from the maker, checked before it is used."; part = parts.Part; }
        else if (prepare != null) { s = App.Name(prepare.Mode ?? App.Mode) + ": " + prepare.Text + (prepare.Left == "" ? "" : ", " + prepare.Left) + (playAfter ? ". The game starts when this is done." : "."); part = prepare.Part; }
        F<TextBlock>("PlayState").Text = s; F<TextBlock>("PlayText").Text = Running ? "Back to the game" : "Play"; F<Grid>("LoadBar").Visibility = loading || prepare != null || parts != null ? Visibility.Visible : Visibility.Collapsed; Part("LoadDone", "LoadLeft", part);
        F<TextBlock>("PillCard").Text = card == null ? "No graphics card found" : card.Name.Replace("NVIDIA ", "").Replace("GeForce ", "").Replace(" Laptop GPU", " Laptop") + ", " + Hardware.Size(card) + " settings"; F<TextBlock>("PillShaders").Text = Shaders.Ready(m) ? "Shaders ready" : "Shaders not prepared"; F<TextBlock>("PillSave").Text = t == null ? "No autosave yet" : "Autosave " + Files.Ago(t.Value);
        F<StackPanel>("RunningRow").Visibility = Running ? Visibility.Visible : Visibility.Collapsed; foreach (var x in App.Modes) F<RadioButton>("Use" + x).IsEnabled = !Running && !playAfter;
        F<TextBlock>("RailCard").Text = card == null ? "Potato" : card.Name.Replace("NVIDIA ", "").Replace("GeForce ", "").Replace(" Laptop GPU", " Laptop"); F<TextBlock>("RailState").Text = Running ? "Game is running" : prepare != null ? "Preparing shaders" : "Version " + App.Version + ", made by Alyong";
    }
    void Part(string done, string left, double part) { part = Math.Max(0, Math.Min(1, part)); ((ColumnDefinition)Win.FindName(done)).Width = new GridLength(part, GridUnitType.Star); ((ColumnDefinition)Win.FindName(left)).Width = new GridLength(1 - part, GridUnitType.Star); }

    /// Choices side by side, for the picture settings on the Play page.
    void Seg(string host, string now, string[] values, string[] texts, Action<string> set)
    {
        var p = new StackPanel { Orientation = Orientation.Horizontal };
        for (int i = 0; i < values.Length; i++) { string v = values[i]; var b = new Button { Content = texts[i], Style = (Style)Application.Current.Resources["Seg"], Tag = (v == now).ToString() }; b.Click += delegate { Try(() => { set(v); Picture(); }); }; p.Children.Add(b); }
        F<Border>(host).Background = B("Raised"); F<Border>(host).CornerRadius = new CornerRadius(10); F<Border>(host).Padding = new Thickness(3); F<Border>(host).Child = p;
    }
    // The game keeps these four values and never looks at them, so they are not offered. A shared settings file may still name them.
    static readonly string[] Idle = { "desired_fps", "graphics_quality_preset", "texture_quality", "sharpen_intensity" };
    void Picture()
    {
        var times = GameSettings.Find("frame_generation"); var maker = GameSettings.Find("frame_generator"); var c = Hardware.Best(); string t = GameSettings.Get(times) ?? "off", m = GameSettings.Get(maker) ?? "", look = GameSettings.Look();
        Seg("SegLook", look, new[] { "faster", "card", "sharper" }, new[] { "Faster", "Balanced", "Sharper" }, v => { if (v == look || !Closed()) return; if (look == null && !Ask("This replaces your own picture settings. They are kept in a backup file, which Settings can load again.")) return; GameSettings.Restore(v == "card" ? null : v); Toast("The picture settings were changed."); });
        Seg("SegTimes", t, new[] { "off", "2x", "3x", "4x" }, new[] { "Off", "2x", "3x", "4x" }, v => { GameSettings.Set(times, v, Running); if (Running) Toast("Used after a restart."); });
        Seg("SegMaker", m, new[] { "xess", "fsr", "dlss", "mvfg" }, new[] { "XeSS", "FSR", "DLSS", "MVFG" }, v => { GameSettings.Set(maker, v, Running); if (Running) Toast("Used after a restart."); });
        F<TextBlock>("PictureNote").Text = (look == null ? "These are your own settings. " : "") + (t == "off" ? "Only the pictures the game draws are shown." : m == "mvfg" ? "MVFG runs on every card and makes 2x to 6x." : t != "2x" && (m == "fsr" || m == "xess" && !(c != null && c.Intel) || m == "dlss" && !(c != null && Regex.IsMatch(c.Name, @"RTX [45]\d\d\d"))) ? (m == "xess" ? "XeSS" : m == "fsr" ? "FSR" : "DLSS") + " makes no more than 2x on your card, so MVFG makes the " + t + "." : m == "xess" ? "XeSS moves smoothest. It costs a few frames more than FSR." : m == "fsr" ? "FSR is the lightest and runs on every card." : m == "dlss" ? (c != null && Regex.IsMatch(c.Name, @"RTX [45]\d\d\d") ? "DLSS runs on your card." : "DLSS frame generation needs an RTX 40 or newer card. On yours, FSR takes its place.") : "");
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
        var list = Catalog.All.Where(s => !Idle.Contains(s.Id)).Where(s => q == "" ? s.Group == group : (s.Label + " " + s.Help + " " + s.Id).IndexOf(q, StringComparison.OrdinalIgnoreCase) >= 0);
        F<ListBox>("Rows").ItemsSource = list.Select(s => new Row(s, this)).ToList(); SettingChanged();
    }
    public void SettingChanged() { foreach (var b in binds) b(); F<TextBlock>("SettingsNote").Text = Running ? (GameSettings.Pending == 0 ? "The game is running. Changes here are used after a restart." : GameSettings.Pending + " changes are waiting. Press F10 in the game and choose Restart to use them.") : "Used the next time the game starts. The defaults suit your graphics card."; }

    void Keys()
    {
        string path = App.KeysFile(App.Mode);
        F<TextBlock>("KeysNote").Text = !File.Exists(path) ? "The key file is missing: " + path : "The mouse turns the camera as soon as you move it. The left button shoots, the right one aims. Separate several keys with a comma; F9 and F10 belong to Potato. Set the layout to classic for the standard keys.";
        if (!File.Exists(path)) { F<ListBox>("KeyRows").ItemsSource = null; return; }
        var f = IniFile.Load(path, false); F<ListBox>("KeyRows").ItemsSource = f.Items(null).Select(kv => new Pair { Label = KeyWords(kv.Key), Value = kv.Value, Changed = x => Try(() => { f.Set(null, kv.Key, x, true); f.Save(); }) }).ToList();
    }
    /// The file names keys after the engine's old layout ("sprint" is the button that jumps): said here as what they do.
    static readonly Dictionary<string, string> keyWords = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase) { { "profile", "Layout" }, { "move_up", "Forward (accelerate)" }, { "move_down", "Back (brake, reverse)" }, { "move_left", "Left" }, { "move_right", "Right" }, { "walk", "Walk slowly (hold)" }, { "sprint", "Jump, climb" }, { "jump", "Reload, melee" }, { "crouch", "Sprint" }, { "reload", "Crouch" }, { "enter_vehicle", "Interact, enter or leave a vehicle" }, { "interact", "Detonate, partner menu (one more key)" }, { "weapon_wheel", "Weapons (hold), put away (tap)" }, { "cover", "Cover" }, { "look_behind", "Look behind" }, { "focus", "Special ability" }, { "confirm", "Confirm in menus" }, { "cancel", "Back in menus" }, { "view", "Map" }, { "menu", "Pause menu" }, { "pause", "Pause menu (one more key)" }, { "map", "Pause menu (a third key)" }, { "dpad_up", "Phone" }, { "dpad_down", "Radar, quick navigation (hold)" }, { "dpad_left", "Radio on foot" }, { "dpad_right", "Detonate, partner menu (hold)" }, { "aim_key", "Aim (beside the right mouse button)" }, { "shoot_key", "Shoot (beside the left mouse button)" }, { "handbrake", "Handbrake" }, { "right_stick_mouse", "Mouse as the right stick (hold)" }, { "horn", "Horn" }, { "radio_wheel", "Radio and vehicle menu" }, { "headlights", "Headlights" }, { "first_person_view", "First-person view" }, { "left_stick_drag", "Puzzles: left stick (hold, move the mouse)" }, { "right_stick_drag", "Puzzles: right stick (hold, move the mouse)" }, { "flight_throttle_up", "Aircraft: faster, climb" }, { "flight_throttle_down", "Aircraft: slower, descend" }, { "flight_yaw_left", "Aircraft: turn left" }, { "flight_yaw_right", "Aircraft: turn right" }, { "flight_pitch_down", "Aircraft: nose down" }, { "flight_pitch_up", "Aircraft: nose up" }, { "flight_roll_left", "Aircraft: roll left" }, { "flight_roll_right", "Aircraft: roll right" }, { "flight_fire", "Aircraft: fire" }, { "flight_gear", "Aircraft: landing gear" }, { "lmb_melee", "Left mouse button punches when unarmed" }, { "keyboard_driving", "Drive with the move keys" }, { "sensitivity", "Mouse sensitivity" }, { "invert_y", "Turn the mouse upside down" }, { "wheel_invert", "Turn the scroll wheel round" }, { "vehicle_auto_center", "Camera turns back behind the vehicle" }, { "enabled", "Keyboard and mouse on" } };
    static string KeyWords(string k) { string w; return keyWords.TryGetValue(k, out w) ? w : Words(k); }
    static string Words(string k) { k = Regex.Replace(k.Replace('_', ' '), "(?<=[a-z])(?=[A-Z])", " ").ToLowerInvariant(); return char.ToUpperInvariant(k[0]) + k.Substring(1); }

    string ModsDir { get { string p = App.Get("potato", "mods_folder", ""); if (p == "") p = App.Get("potato", "mods_last", ""); if (p == "") p = "mods"; return App.Full(p); } }
    void ModsSwitch(bool on) { string p = ModsDir; Directory.CreateDirectory(p); App.Config.Set("potato", "mods_last", p); App.Put("potato", "mods_folder", on ? p : ""); if (F<DockPanel>("PageMods").IsVisible) Mods(); }
    void Mods()
    {
        foreach (var b in binds) b(); string dir = ModsDir; F<TextBox>("ModsPath").Text = App.Shown(dir); var list = F<StackPanel>("ModList"); list.Children.Clear();
        Func<string, bool> mod = f => Regex.IsMatch(f, @"\.(asi|dll)(\.off)?$", RegexOptions.IgnoreCase); var files = Directory.Exists(dir) ? Directory.GetFiles(dir).Where(mod).ToList() : new List<string>();
        F<TextBlock>("ModsNote").Text = files.Count == 0 ? "No mods in this folder. Put .asi or .dll files there." : "A mod that is off gets \".off\" added to its file name.";
        foreach (var f in files)
        {
            string on = Regex.Replace(f, @"\.off$", "", RegexOptions.IgnoreCase); var c = new CheckBox { Content = Path.GetFileName(on), IsChecked = on == f };
            RoutedEventHandler h = delegate { if (!Closed()) { Mods(); return; } Try(() => { if (c.IsChecked == true) File.Move(on + ".off", on); else File.Move(on, on + ".off"); }); }; c.Checked += h; c.Unchecked += h; list.Children.Add(Card(c));
        }
        var tr = new CheckBox { Content = "Built-in trainer in the F10 menu", IsChecked = App.Get("fast", "LARP_TRAINER", "0") == "1", Margin = new Thickness(18, 14, 28, 0) }; RoutedEventHandler th = delegate { App.Put("fast", "LARP_TRAINER", tr.IsChecked == true ? "1" : null); }; tr.Checked += th; tr.Unchecked += th; list.Children.Add(tr);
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
        var host = F<StackPanel>("ShaderCards"); host.Children.Clear(); bool free = prepare == null && !Running; var p = new StackPanel(); var card = new Border { Style = (Style)Application.Current.Resources["Card"], Margin = new Thickness(0, 0, 0, 12), Child = p };
        if (prepare != null)
        {
            p.Children.Add(T((prepare.All ? "Compiling everything for " : "Preparing ") + (prepare.Mode == "performance" ? "Performance" : "the modes with ray tracing"), "H2")); int at = Array.IndexOf(prepare.Queue, prepare.Mode) + 1;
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
            host.Children.Add(Line(m == "performance" ? "Performance" : "Performance Quality, Quality and Ultra Quality", (full ? "Everything is compiled." : done ? "Prepared." : "Not prepared yet.") + (mine ? "" : " Choose that mode first to prepare it."), full || done ? "Sprout" : "Skin", null, null));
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

    void SystemPage()
    {
        var host = F<StackPanel>("Checks"); host.Children.Clear(); double ram, page; Native.Memory(out ram, out page); var c = Native.ReadCard(); var inv = CultureInfo.InvariantCulture;
        Action<string, string, bool, string, Action> add = (t, d, ok, b, f) => host.Children.Add(Line(t, d, ok ? "Sprout" : "Skin", b, f));
        var gpu = Hardware.Best();
        if (gpu == null) add("Graphics card", "Windows did not show a graphics card. Update its driver.", false, null, null);
        else { add(gpu.Name, Hardware.About(gpu), gpu.Gb >= 5.2 && gpu.RayTracing && gpu.MeshShaders, null, null); add("Settings for this card", "Sets the picture, the mode and the memory limits to what suits a card with " + Hardware.Size(gpu) + " and this processor. Your current settings are backed up first.", true, "Fit to this PC", () => FitCard(gpu)); }
        if (c != null) { bool risky = c.Driver != null && c.Driver.StartsWith("621."); add("NVIDIA driver " + c.Driver, risky ? "Players report 616.92 and 617.42 as the most stable. Versions that start with 621 often crash or have frame generation problems." : "No known problem.", !risky, null, null); }
        add("Memory", ram.ToString("0", inv) + " GB of RAM.", ram > 15, null, null); add("Page file", page.ToString("0", inv) + " GB. The game wants 16 GB or more.", page >= 15, "Open Windows settings", () => Process.Start("SystemPropertiesPerformance.exe"));
        long free = Runner.FreeGb(App.Mode); add("Drive space", free + " GB free.", free >= 20, free >= 20 ? null : "Free up space", () => Process.Start("ms-settings:storagesense")); add("Free memory now", Native.FreeRam().ToString("0.0", inv) + " GB free. Using the most: " + Tools.Heavy() + ".", Native.FreeRam() >= 7, null, null); { bool there = File.Exists(App.GameExe); var gone = there ? GameFiles.Missing(false) : new List<string>(); var cut = there ? GameFiles.Short() : new List<string>(); add("Game files", !there ? "Not found. Choose the folder in Setup." : gone.Count > 0 ? "Missing: " + GameFiles.List(gone) + ". Copy the game again in full." : cut.Count > 0 ? "Smaller than they should be: " + GameFiles.List(cut) + ". The copy may not have finished." : "All game files are there.", there && gone.Count + cut.Count == 0, null, null); }
        { string e = App.Mode, home = App.EngineDir(e), run = App.RunDir(e); var miss = new[] { App.EngineExe(e), Path.Combine(run, @"D3D12\D3D12Core.dll"), App.ShaderDir(e) }.Where(f => !File.Exists(f) && !Directory.Exists(f)).Select(Path.GetFileName).ToList(); add("Engine files", miss.Count == 0 ? "All files are there." : "Missing: " + string.Join(", ", miss), miss.Count == 0, null, null); }
        { string miss = Parts.Missing(); add("Upscaling files", miss == null ? "All files for this card are there." : "Missing: " + miss + ".", miss == null, miss == null || parts != null ? null : "Get them", () => GetParts(false)); }
        using (var k = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\GraphicsDrivers")) { bool on = k != null && Convert.ToInt32(k.GetValue("HwSchMode", 0)) == 2; add("Hardware-accelerated GPU scheduling", on ? "On." : "Off. Frame generation works better with it on. Windows has to restart after a change.", on, on ? null : "Open Windows settings", () => Process.Start("ms-settings:display-advancedgraphics")); }
        bool pref; using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(@"Software\Microsoft\DirectX\UserGpuPreferences")) pref = k != null && (k.GetValue(App.EngineExe(App.Mode)) as string ?? "").Contains("GpuPreference=2");
        add("Graphics card choice", pref ? "Windows always runs the game on the fast card." : "Windows decides which graphics card to use.", pref, pref ? null : "Always use the fast card", () => { using (var k = Microsoft.Win32.Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\DirectX\UserGpuPreferences")) k.SetValue(App.EngineExe(App.Mode), "GpuPreference=2;"); SystemPage(); });
        if (c != null) add("NVIDIA shader memory", "Raising this can help when the game stops with a \"device lost\" error. Needs administrator approval.", true, "Set to 1 GB", () => Try(() => ShaderMemory()));
    }
    void FitCard(Card c)
    {
        if (!Closed() || prepare != null || !Ask("Set Potato to fit this PC?\n\nCard: " + c.Name + ", " + Hardware.Size(c) + " settings\nMode: " + App.Name(Hardware.Mode(c)) + "\n\nYour current settings are kept in a backup file.")) return;
        Hardware.Fit(c); ready = false; F<RadioButton>("Use" + App.Mode).IsChecked = true; ready = true; Status(); SystemPage(); Toast("Potato now fits " + c.Name + ".");
    }
    void Logs() { var host = F<StackPanel>("LogList"); host.Children.Clear(); Task.Run(() => Session.List()).ContinueWith(r => { host.Children.Clear(); if (r.Result.Count == 0) host.Children.Add(T("Nothing here yet. Play once and come back.", "Note")); foreach (var s in r.Result) { var x = s; host.Children.Add(Line(x.Title, x.Detail, null, "Open log", () => Process.Start("notepad.exe", "\"" + x.Path + "\""))); } }, TaskScheduler.FromCurrentSynchronizationContext()); }

    void Setup()
    {
        var p = F<StackPanel>("SetupList"); p.Children.Clear();
        p.Children.Add(Line("Game folder", App.Shown(App.GameDir), File.Exists(App.GameExe) ? "Sprout" : "Beet", "Change", () => { var d = Folder("Choose the folder with game_scarlett_master.exe", App.GameDir); if (d == null) return; if (!File.Exists(Path.Combine(d, "game_scarlett_master.exe"))) { Toast("game_scarlett_master.exe is not in that folder."); return; } App.Put("potato", "game_folder", d); Setup(); Status(); }));
        Pick(p, "Console mode", "Series S is made for less memory. Series X needs far more than 4 GB.", "game", "console", new[] { "series-s", "series-x" }, new[] { "Series S", "Series X" });
        Pick(p, "Memory for streaming", "3072 is the lowest that kept autosave, the phone and the map working on a 4 GB card. When the game runs out it gets more for a while by itself.", "fast", "stream_budget", new[] { "3072", "3584", "4096", "auto" }, new[] { "3072 MB", "3584 MB", "4096 MB", "Automatic" });
        Pick(p, "Video memory limit", "The most video memory the game may use. Automatic takes what Windows allows, which is best for most cards. Lower it when you record or stream at the same time.", "game", "card_limit", new[] { "auto", "2816", "3072", "4096", "5120", "6144", "7168", "8192", "10240", "12288" }, new[] { "Automatic", "2816 MB", "3072 MB", "4096 MB", "5120 MB", "6144 MB", "7168 MB", "8192 MB", "10240 MB", "12288 MB" });
        Pick(p, "Save backups to keep", "One is made every time the game starts.", "potato", "save_backups", new[] { "3", "5", "10", "20" }, new[] { "3", "5", "10", "20" });
        Pick(p, "Keep the frame rate up", "When the game itself falls below this, far and small things, grass and passers-by are thinned until the scene is light again. What is near stays as it is, and so does every setting you changed yourself. Automatic uses the number that suits the mode.", "game", "keep_fps", new[] { "auto", "0", "15", "18", "22", "25", "30" }, new[] { "Automatic", "Off", "15 fps", "18 fps", "22 fps", "25 fps", "30 fps" });
        Pick(p, "60 Hz while playing", "Sets the main screen to 60 Hz during the game, which evens out low frame rates on a fast screen. Potato puts it back afterwards.", "game", "screen_60hz", new[] { "0", "1" }, new[] { "Off", "On" });
        Pick(p, "Look for updates", "When Potato opens it looks on its page on GitHub for a newer version and tells you. It sends nothing about you, and installs nothing by itself. You can also check yourself, or roll back to an earlier version, at the bottom left.", "potato", "check_updates", new[] { "1", "0" }, new[] { "On", "Off" });
        p.Children.Add(Line("Desktop shortcuts", "Makes two: the launcher, and one that goes straight into the game.", null, "Create", () => Try(() => { Shortcut("Potato", "", "Potato launcher"); Shortcut("Play (Potato)", "--play", "Straight into the game"); Toast("Two shortcuts are on your desktop."); })));
        p.Children.Add(Line("About", "Potato " + App.Version + ", made by Alyong for cards with 4 GB and tested on an RTX 3050 laptop. Other cards get settings that should suit them. The engine is open source under the GPL-3.0 licence. Its authors and terms are in the licences folder, which has to stay with Potato if you share it.", null, "Open licences", () => Open(Path.Combine(App.Root, "licences"))));
    }
    static void Shortcut(string name, string args, string about) { dynamic sh = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell")); dynamic l = sh.CreateShortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), name + ".lnk")); l.TargetPath = Path.Combine(App.Root, "Potato.exe"); l.Arguments = args; l.WorkingDirectory = App.Root; l.Description = about; l.Save(); }
    void Pick(StackPanel p, string title, string about, string sec, string key, string[] values, string[] texts)
    {
        var c = new ComboBox { Width = 180, VerticalAlignment = VerticalAlignment.Center }; System.Windows.Automation.AutomationProperties.SetName(c, title); string now = App.Get(sec, key, "auto"); var v = values.ToList(); var t = texts.ToList(); if (!v.Contains(now)) { v.Add(now); t.Add(now); }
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
        F<RadioButton>("NavSettings").IsChecked = true; F<TextBox>("Search").Text = "texture"; await Task.Delay(600); Save(root, B("Soil"), Path.Combine(dir, "Search.png"));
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
        var s = new StackPanel { VerticalAlignment = VerticalAlignment.Center }; s.Children.Add(new TextBlock { Text = title, FontSize = 15, TextWrapping = TextWrapping.Wrap }); var n = T(detail, "Note"); n.Margin = new Thickness(0, 2, 0, 0); s.Children.Add(n); d.Children.Add(s); var b = Card(d); b.Padding = new Thickness(18, 13, 18, 13); return b;
    }
}
