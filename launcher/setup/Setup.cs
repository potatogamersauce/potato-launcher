// Potato - the installer, and the uninstaller when it carries no files of its own.
//   Potato-Setup.exe                                  asks where to install
//   Potato-Setup.exe --silent --to=folder [--game=folder] [--no-links]
//   Uninstall.exe [--silent] [--cache]                removes what was installed; saves, settings and mods stay
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.IO.Compression;
using System.Linq;
using System.Reflection;
using System.Threading;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Imaging;

[assembly: AssemblyTitle("Potato Setup")]
[assembly: AssemblyProduct("Potato")]
[assembly: AssemblyCompany("Alyong")]
[assembly: AssemblyDescription("Installs Potato, an Xbox Series compatibility launcher")]
[assembly: AssemblyFileVersion("6.0.1.0")]
[assembly: AssemblyVersion("6.0.1.0")]

static class Setup
{
    const string Version = "6.0.1", GameFile = "game_scarlett_master.exe", ListFile = "installed-files.txt", Key = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\Potato";
    /// The player's own files: an update leaves them as they are.
    static readonly string[] own = { "potato.ini", "controls.ini" };
    static Stream Res(string n) { return Assembly.GetExecutingAssembly().GetManifestResourceStream(n); }

    [STAThread]
    static int Main(string[] args)
    {
        Func<string, string> opt = k => { var a = args.FirstOrDefault(x => x.StartsWith("--" + k + "=")); return a == null ? null : a.Substring(k.Length + 3).Trim('"'); };
        bool silent = args.Contains("--silent"), pack; using (var s = Res("files.zip")) pack = s != null;
        try
        {
            if (!pack) return Uninstall(silent, args.Contains("--cache"), opt("root"));
            if (!silent) { new Application().Run(new Wizard()); return 0; }
            // An update that the launcher started: it waits for the launcher to go, and opens it again.
            int pid; if (int.TryParse(opt("wait") ?? "", out pid)) try { using (var p = Process.GetProcessById(pid)) p.WaitForExit(30000); } catch (ArgumentException) { }
            Install(opt("to"), opt("game"), !args.Contains("--no-links"), delegate { }); if (args.Contains("--open")) Process.Start(new ProcessStartInfo(Path.Combine(opt("to"), "Potato.exe")) { WorkingDirectory = opt("to") }); return 0;
        }
        catch (Exception e) { if (silent && !args.Contains("--open")) Console.Error.WriteLine(e.Message); else MessageBox.Show(e.Message, "Potato", MessageBoxButton.OK, MessageBoxImage.Warning); return 1; }
    }

    /// The fixed drive with the most room, as the prepared shaders and textures take up to 20 GB.
    public static string Suggested() { var d = DriveInfo.GetDrives().Where(x => { try { return x.DriveType == DriveType.Fixed && x.IsReady; } catch { return false; } }).OrderByDescending(x => x.AvailableFreeSpace).FirstOrDefault(); return Path.Combine(d == null ? @"C:\" : d.Name, "Games", "Potato"); }
    public static bool HasGame(string dir) { try { return dir != null && dir != "" && File.Exists(Path.Combine(dir, GameFile)); } catch { return false; } }
    /// What stands against a folder, or null.
    public static string Against(string to)
    {
        if (string.IsNullOrWhiteSpace(to) || !Path.IsPathRooted(to)) return "Choose a folder to install in.";
        to = Path.GetFullPath(to); if (Path.GetPathRoot(to).TrimEnd('\\') == to.TrimEnd('\\')) return "Choose a folder, not a whole drive.";
        if (Directory.Exists(to) && !File.Exists(Path.Combine(to, "Potato.exe")) && Directory.EnumerateFileSystemEntries(to).Any()) return "That folder already holds other files. Choose an empty or a new one.";
        return null;
    }

    public static void Install(string to, string game, bool links, Action<double> at)
    {
        string no = Against(to); if (no != null) throw new InvalidOperationException(no); to = Path.GetFullPath(to).TrimEnd('\\');
        if (Process.GetProcessesByName("Potato").Concat(Process.GetProcessesByName("larp")).Concat(Process.GetProcessesByName("PotatoNative")).Any(p => { try { return p.MainModule.FileName.StartsWith(to + "\\", StringComparison.OrdinalIgnoreCase); } catch { return false; } })) throw new InvalidOperationException("Potato is running from that folder. Close it first.");
        Directory.CreateDirectory(to); string list = Path.Combine(to, ListFile); var before = File.Exists(list) ? File.ReadAllLines(list) : new string[0]; var now = new List<string>();
        using (var s = Res("files.zip")) using (var z = new ZipArchive(s))
        {
            var all = z.Entries.Where(e => !e.FullName.EndsWith("/")).ToList(); long total = all.Sum(e => e.Length), done = 0;
            foreach (var e in all)
            {
                string name = e.FullName.Replace('/', '\\'), file = Path.GetFullPath(Path.Combine(to, name)); if (!file.StartsWith(to + "\\", StringComparison.OrdinalIgnoreCase)) throw new InvalidDataException("A file in the installer has a bad name.");
                if (!(own.Contains(name) && File.Exists(file)) && !Same(e, file))
                {
                    Directory.CreateDirectory(Path.GetDirectoryName(file)); string t = file + ".new"; e.ExtractToFile(t, true); File.Delete(file); File.Move(t, file);
                }
                now.Add(name); done += e.Length; at((double)done / total);
            }
        }
        foreach (var old in before.Except(now, StringComparer.OrdinalIgnoreCase)) Remove(to, old); // files of an earlier version that are gone
        File.WriteAllLines(list, now);
        try
        {
            string fast = Path.Combine(to, "engines", "fast"), bin = Path.Combine(to, "bin");
            if (File.Exists(Path.Combine(fast, "larp.exe")) && !Directory.Exists(bin))
                using (var jp = Process.Start(new ProcessStartInfo("cmd.exe", "/c mklink /J \"" + bin + "\" \"" + fast + "\"") { CreateNoWindow = true, UseShellExecute = false }))
                    if (jp != null) jp.WaitForExit(5000);
        }
        catch { }
        if (HasGame(game)) { string ini = Path.Combine(to, "potato.ini"); var l = File.ReadAllLines(ini).ToList(); int i = l.FindIndex(x => x.StartsWith("game_folder")); if (i >= 0) { l[i] = "game_folder = " + Path.GetFullPath(game); File.WriteAllLines(ini, l); } }
        if (links) { Link(to, Environment.SpecialFolder.DesktopDirectory); Link(to, Environment.SpecialFolder.Programs); }
        using (var k = Microsoft.Win32.Registry.CurrentUser.CreateSubKey(Key))
        {
            k.SetValue("DisplayName", "Potato"); k.SetValue("Publisher", "Alyong"); k.SetValue("DisplayVersion", Version); k.SetValue("DisplayIcon", Path.Combine(to, "Potato.exe")); k.SetValue("InstallLocation", to);
            k.SetValue("UninstallString", "\"" + Path.Combine(to, "Uninstall.exe") + "\""); k.SetValue("NoModify", 1); k.SetValue("NoRepair", 1);
        }
    }
    /// A file that is the same already stays untouched, its date too: the engine takes a new date of some files for a change and
    /// would make all shaders again.
    static bool Same(ZipArchiveEntry e, string file)
    {
        if (!File.Exists(file) || new FileInfo(file).Length != e.Length) return false; byte[] a = new byte[1 << 16], b = new byte[1 << 16];
        using (var x = new BufferedStream(e.Open(), 1 << 16)) using (var y = File.OpenRead(file)) while (true)
        {
            int n = 0, k; while (n < a.Length && (k = x.Read(a, n, a.Length - n)) > 0) n += k; int m = 0; while (m < n && (k = y.Read(b, m, n - m)) > 0) m += k;
            if (m != n) return false; for (int i = 0; i < n; i++) if (a[i] != b[i]) return false; if (n < a.Length) return true;
        }
    }
    static string LinkFile(Environment.SpecialFolder where) { return Path.Combine(Environment.GetFolderPath(where), "Potato.lnk"); }
    static void Link(string to, Environment.SpecialFolder where) { dynamic sh = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell")); dynamic l = sh.CreateShortcut(LinkFile(where)); l.TargetPath = Path.Combine(to, "Potato.exe"); l.WorkingDirectory = to; l.Description = "Potato launcher"; l.Save(); }
    /// Deletes one installed file and the folders it leaves empty. Never anything outside the folder.
    static void Remove(string root, string name)
    {
        string f = Path.GetFullPath(Path.Combine(root, name)); if (!f.StartsWith(root + "\\", StringComparison.OrdinalIgnoreCase)) return; if (File.Exists(f)) File.Delete(f);
        for (var d = Path.GetDirectoryName(f); d.Length > root.Length && Directory.Exists(d) && !Directory.EnumerateFileSystemEntries(d).Any(); d = Path.GetDirectoryName(d)) Directory.Delete(d);
    }

    static int Uninstall(bool silent, bool cache, string root)
    {
        string me = Assembly.GetExecutingAssembly().Location;
        if (root == null)
        {
            // A program cannot delete itself, so a copy in the temporary folder does the work.
            root = Path.GetDirectoryName(me); if (!File.Exists(Path.Combine(root, ListFile))) throw new FileNotFoundException(ListFile + " is missing, so it is not known what was installed. Nothing was removed.");
            if (!silent)
            {
                if (MessageBox.Show("Remove Potato from this PC?\n\n" + root + "\n\nYour saves, settings, save copies and mods stay in that folder.", "Potato", MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.No) != MessageBoxResult.Yes) return 0;
                cache = MessageBox.Show("Also delete the prepared shaders and textures? They can take many GB, and Potato can make them again.", "Potato", MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.Yes) == MessageBoxResult.Yes;
            }
            string copy = Path.Combine(Path.GetTempPath(), "Potato-uninstall-" + Guid.NewGuid().ToString("N").Substring(0, 8) + ".exe"); File.Copy(me, copy);
            var p = Process.Start(new ProcessStartInfo(copy, (silent ? "--silent " : "") + (cache ? "--cache " : "") + "\"--root=" + root + "\"") { UseShellExecute = false }); return 0;
        }
        root = Path.GetFullPath(root).TrimEnd('\\'); string list = Path.Combine(root, ListFile); if (!File.Exists(list)) throw new FileNotFoundException(ListFile + " is missing. Nothing was removed.");
        if (Process.GetProcessesByName("Potato").Concat(Process.GetProcessesByName("larp")).Concat(Process.GetProcessesByName("PotatoNative")).Any(p => { try { return p.MainModule.FileName.StartsWith(root + "\\", StringComparison.OrdinalIgnoreCase); } catch { return false; } })) throw new InvalidOperationException("Potato is still running. Close it, then try again.");
        var names = File.ReadAllLines(list); Thread.Sleep(700); // the first program has to be gone
        foreach (var n in names.Where(n => !own.Contains(n))) for (int t = 0; ; t++) try { Remove(root, n); break; } catch (Exception) { if (t > 8) throw; Thread.Sleep(400); }
        string c = Path.Combine(root, "cache"); if (cache && Directory.Exists(c) && (File.GetAttributes(c) & FileAttributes.ReparsePoint) == 0) Directory.Delete(c, true);
        File.Delete(list); foreach (var w in new[] { Environment.SpecialFolder.DesktopDirectory, Environment.SpecialFolder.Programs }) if (Points(LinkFile(w), root)) File.Delete(LinkFile(w));
        using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(Key)) if (k != null && !string.Equals(k.GetValue("InstallLocation") as string, root, StringComparison.OrdinalIgnoreCase)) names = null;
        if (names != null) Microsoft.Win32.Registry.CurrentUser.DeleteSubKeyTree(Key, false);
        if (!silent) MessageBox.Show("Potato was removed. Your saves and settings are still in:\n" + root, "Potato"); return 0;
    }
    static bool Points(string link, string root) { if (!File.Exists(link)) return false; dynamic sh = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell")); string t = sh.CreateShortcut(link).TargetPath; return t.StartsWith(root + "\\", StringComparison.OrdinalIgnoreCase); }

    class Wizard : Window
    {
        readonly TextBox to = new TextBox(), game = new TextBox(); readonly TextBlock note = new TextBlock(), title = new TextBlock(); readonly CheckBox links = new CheckBox { Content = "Shortcuts on the desktop and in the Start menu", IsChecked = true };
        readonly Button go = new Button { Content = "Install", MinWidth = 170, Height = 46 }; readonly StackPanel form = new StackPanel(); readonly ProgressBar bar = new ProgressBar { Height = 8, Maximum = 1, Visibility = Visibility.Collapsed, Margin = new Thickness(0, 18, 0, 0) }; bool busy, done;
        public Wizard()
        {
            Resources = (ResourceDictionary)XamlReader.Load(Res("theme.xaml")); Title = "Potato Setup"; Width = 720; SizeToContent = SizeToContent.Height; ResizeMode = ResizeMode.CanMinimize; WindowStartupLocation = WindowStartupLocation.CenterScreen; Background = (Brush)Resources["Soil"];
            var icon = new BitmapImage(); icon.BeginInit(); icon.StreamSource = Res("potato.png"); icon.CacheOption = BitmapCacheOption.OnLoad; icon.EndInit(); Icon = icon;
            var art = new BitmapImage(); art.BeginInit(); art.StreamSource = Res("dusk.jpg"); art.CacheOption = BitmapCacheOption.OnLoad; art.EndInit();
            var all = new StackPanel(); Content = all; all.Children.Add(new Border { Height = 170, Background = new ImageBrush(art) { Stretch = Stretch.UniformToFill, AlignmentY = AlignmentY.Top } }); var p = new StackPanel { Margin = new Thickness(34, 24, 34, 30) }; all.Children.Add(p);
            title.Text = "Install Potato " + Version; title.Style = (Style)Resources["H1"]; p.Children.Add(title); note.Style = (Style)Resources["Note"]; note.TextWrapping = TextWrapping.Wrap; note.Margin = new Thickness(0, 6, 0, 18); p.Children.Add(note); p.Children.Add(form);
            note.Text = "A launcher and engine for playing your own copy of an Xbox Series game on a PC. It needs a card with mesh shaders and up to 20 GB of room for prepared shaders and textures. The game itself is not included.";
            string was = null; using (var k = Microsoft.Win32.Registry.CurrentUser.OpenSubKey(Key)) was = k == null ? null : k.GetValue("InstallLocation") as string; to.Text = was != null && File.Exists(Path.Combine(was, "Potato.exe")) ? was : Suggested();
            Field("Install in", to, "Choose where to install Potato", true); Field("Game folder, with " + GameFile + " (can be chosen later)", game, "Choose the folder with " + GameFile, false); form.Children.Add(links);
            form.Children.Add(new TextBlock { Text = "Made by Alyong. Potato is free software under the GPL-3.0 licence. Its source code and the names of the authors come with it. It is not made or approved by the makers of the game.", Style = (Style)Resources["Note"], TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 8, 0, 0) });
            p.Children.Add(bar); go.Style = (Style)Resources["Primary"]; go.HorizontalAlignment = HorizontalAlignment.Left; go.Margin = new Thickness(0, 20, 0, 0); p.Children.Add(go); to.TextChanged += delegate { Look(); }; Look();
            go.Click += delegate { if (done) { Process.Start(new ProcessStartInfo(Path.Combine(to.Text, "Potato.exe")) { WorkingDirectory = to.Text }); Close(); } else Begin(); }; Closing += (o, e) => e.Cancel = busy;
        }
        void Look() { if (!done) go.Content = File.Exists(Path.Combine(Safe(to.Text), "Potato.exe")) ? "Update" : "Install"; }
        static string Safe(string t) { try { return Path.GetFullPath(t); } catch { return @"C:\none"; } }
        void Field(string label, TextBox box, string ask, bool target)
        {
            form.Children.Add(new TextBlock { Text = label, Foreground = (Brush)Resources["Text"], Margin = new Thickness(0, 0, 0, 5) }); var d = new DockPanel { Margin = new Thickness(0, 0, 0, 14) }; var b = new Button { Content = "Change", Margin = new Thickness(8, 0, 0, 0) }; DockPanel.SetDock(b, Dock.Right); d.Children.Add(b); d.Children.Add(box); form.Children.Add(d); System.Windows.Automation.AutomationProperties.SetName(box, label);
            b.Click += delegate { using (var f = new System.Windows.Forms.FolderBrowserDialog { Description = ask }) if (f.ShowDialog() == System.Windows.Forms.DialogResult.OK) box.Text = target && !File.Exists(Path.Combine(f.SelectedPath, "Potato.exe")) && !f.SelectedPath.EndsWith("Potato") ? Path.Combine(f.SelectedPath, "Potato") : f.SelectedPath; };
        }
        void Say(string t) { MessageBox.Show(this, t, "Potato", MessageBoxButton.OK, MessageBoxImage.Information); }
        void Begin()
        {
            string dir = to.Text.Trim(), g = game.Text.Trim(), no = Against(dir); if (no == null && g != "" && !HasGame(g)) no = GameFile + " is not in the game folder you chose."; if (no != null) { Say(no); return; }
            long free = new DriveInfo(Path.GetPathRoot(Path.GetFullPath(dir))).AvailableFreeSpace >> 30; if (free < 20 && MessageBox.Show(this, "Only " + free + " GB is free on that drive, and Potato can use up to 20 GB. Install anyway?", "Potato", MessageBoxButton.YesNo, MessageBoxImage.Question, MessageBoxResult.No) != MessageBoxResult.Yes) return;
            busy = true; bool l = links.IsChecked == true; form.IsEnabled = go.IsEnabled = false; bar.Visibility = Visibility.Visible; int shown = -1;
            new Thread(() =>
            {
                string wrong = null; try { Install(dir, g, l, x => { int n = (int)(x * 200); if (n == shown) return; shown = n; Dispatcher.BeginInvoke(new Action(() => bar.Value = x)); }); } catch (Exception e) { wrong = e.Message; }
                Dispatcher.BeginInvoke(new Action(() =>
                {
                    busy = false; go.IsEnabled = true; if (wrong != null) { form.IsEnabled = true; bar.Visibility = Visibility.Collapsed; Say(wrong); return; }
                    done = true; form.Visibility = bar.Visibility = Visibility.Collapsed; title.Text = "Potato is ready"; note.Text = "Open it, let it fit itself to your graphics card, and prepare the shaders before the first game."; go.Content = "Open Potato";
                }));
            }) { IsBackground = true }.Start();
        }
    }
}
