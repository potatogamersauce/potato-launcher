// Potato - program start.
//   Potato.exe            opens the launcher
//   Potato.exe --play     goes straight into the game
// Also: --mode=performance|balanced|high|ultra and --set:section.key=value for one run, --check prints what would be started,
// --page=Name opens a page, --shots=folder saves a picture of every page and closes, --no-backup, --quiet.
using System;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Threading;

[assembly: AssemblyTitle("Potato")]
[assembly: AssemblyCompany("Alyong")]
[assembly: AssemblyFileVersion("6.0.1.0")]
[assembly: AssemblyProduct("Potato")]
[assembly: AssemblyDescription("Console game launcher tuned for 4 GB graphics cards")]
[assembly: AssemblyVersion("6.0.1.0")]

static class Program
{
    [STAThread]
    static int Main(string[] args)
    {
        App.Root = AppDomain.CurrentDomain.BaseDirectory.TrimEnd('\\'); App.Quiet = args.Contains("--quiet"); bool check = args.Contains("--check"), created;
        using (var one = new Mutex(true, "Potato-5-starter", out created))
        using (var show = new EventWaitHandle(false, EventResetMode.AutoReset, "Potato-5-show"))
        {
            if (!created && !check && !args.Any(a => a.StartsWith("--shots=") || a.StartsWith("--engine="))) { show.Set(); return 0; } // a second start brings the first one to the front
            try
            {
                string ini = Path.Combine(App.Root, "potato.ini"); if (!File.Exists(ini)) throw new FileNotFoundException("potato.ini is missing. It must be next to Potato.exe.");
                App.Config = IniFile.Load(ini, true); Directory.CreateDirectory(App.LogsDir); bool once = false;
                foreach (var a in args)
                {
                    if (a.StartsWith("--set:"))
                    {
                        int eq = a.IndexOf('='), dot = a.IndexOf('.'); if (dot < 7 || eq < dot + 2) throw new FormatException("Potato cannot read this option:\n" + a);
                        App.Config.Set(a.Substring(6, dot - 6), a.Substring(dot + 1, eq - dot - 1), a.Substring(eq + 1)); once = true;
                    }
                    if (a.StartsWith("--updates=")) Release.From = a.Substring(10);
                    if (a.StartsWith("--store=")) ModStore.Offline = a.Substring(8);
                    if (a.StartsWith("--mode=")) { App.Config.Set("potato", "mode", a.Substring(7)); once = true; }
                    if (a.StartsWith("--engine=") && Regex.IsMatch(a.Substring(9), "^[a-z0-9-]+$")) { App.Trial = a.Substring(9); once = true; }
                    if (a.StartsWith("--native=") && Regex.IsMatch(a.Substring(9), "^native-[a-z0-9-]+$")) { App.NativeTrial = a.Substring(9); App.Config.Set("potato", "engine", "native"); once = true; }
                    if (a.StartsWith("--card=")) { Hardware.Pretend(a.Substring(7)); once = true; } // tries the settings of another card: name;maker;GB;ray tracing
                }
                if (once) App.Config.Path = Path.Combine(App.LogsDir, "one-run.ini"); // options for one run never reach potato.ini
                App.Upgrade(); if (System.Diagnostics.Process.GetProcessesByName("larp").Length == 0) SmartBoost.PowerBack(); // Potato was ended during a game
                Catalog.Load(); GameSettings.Load();
                if (args.Contains("--fit") && once && Hardware.Best() != null) Hardware.Fit(Hardware.Best());
                var bring = args.FirstOrDefault(a => a.StartsWith("--import=")); if (bring != null) { var left = new System.Collections.Generic.List<string>(); int n = GameSettings.Import(bring.Substring(9), left); App.Log("import: " + n + (left.Count == 0 ? "" : ", left out: " + string.Join(", ", left))); return n > 0 ? 0 : 1; }
                var give = args.FirstOrDefault(a => a.StartsWith("--export-save=")); if (give != null) { Saves.Export(give.Substring(14)); return 0; }
                var take = args.FirstOrDefault(a => a.StartsWith("--import-save=")); if (take != null) { try { Saves.Replace(Saves.Open(take.Substring(14))); } finally { Saves.Tidy(); } return 0; }
                var share = args.FirstOrDefault(a => a.StartsWith("--export=")); if (share != null) { GameSettings.Export(share.Substring(9)); return 0; }
                var bringMod = args.FirstOrDefault(a => a.StartsWith("--install-mod=")); if (bringMod != null) { string mf = bringMod.Substring(14), mt = Path.GetFileNameWithoutExtension(mf); ModInstall.Install(mf, App.Full("mods"), "file-" + mt.ToLowerInvariant(), mt, "", "a file"); return 0; }
                var outMod = args.FirstOrDefault(a => a.StartsWith("--remove-mod=")); if (outMod != null) { var mr = ModInstall.Find("file-" + outMod.Substring(13).ToLowerInvariant()); if (mr == null) return 1; ModInstall.Remove(mr); return 0; }
                if (check) return Check();
                if (args.Contains("--test-profiles")) return Hardware.RunProfileTests() + ModHotkeys.RunSelfTest() + ModInstall.SelfTest();
                var prepare = args.FirstOrDefault(a => a == "--prepare" || a.StartsWith("--prepare=")); if (prepare != null) return Prepare(prepare == "--prepare" ? App.Stores : prepare.Substring(10).Split(','));
                return Run(args, show);
            }
            catch (Exception e)
            {
                App.Log("ERROR " + e); if (App.Quiet || check) Console.Error.WriteLine(e.Message); else MessageBox.Show("Potato could not start.\n\n" + e.Message, "Potato", MessageBoxButton.OK, MessageBoxImage.Warning);
                return 1;
            }
        }
    }
    static int Check()
    {
        string e = App.Mode, wrong = Runner.Problem(e); var c = Hardware.Best(); if (c != null) Console.WriteLine("card    " + c.Id + ", mesh shaders " + c.MeshShaders + ", ray tracing " + c.RayTracing + ", " + Hardware.Size(c) + " settings"); Console.WriteLine("mode    " + e + "\ncommand " + Runner.Command(e)); if (wrong != null) Console.WriteLine("problem " + wrong.Replace("\n", " "));
        foreach (var kv in Runner.Options(e).Where(k => k.Key.StartsWith("LARP_")).OrderBy(k => k.Key)) Console.WriteLine("  " + kv.Key + "=" + kv.Value);
        return 0;
    }
    /// Prepares shaders without opening the launcher. Potato.exe --prepare, or for some modes only: --prepare=balanced,performance
    static int Prepare(string[] modes)
    {
        var done = new ManualResetEvent(false); string wrong = null; var s = new Shaders();
        s.Ended += e => { wrong = e; done.Set(); }; s.Start(App.Modes.Where(m => modes.Contains(m) && Runner.Problem(m) == null).OrderBy(m => m != App.Store(App.Mode)), false); done.WaitOne();
        App.Log("shaders prepared" + (wrong == null ? "" : ", problem: " + wrong)); return wrong == null ? 0 : 1;
    }
    static int Run(string[] args, EventWaitHandle show)
    {
        AppDomain.CurrentDomain.UnhandledException += (o, e) => App.Log("ERROR " + e.ExceptionObject);
        SynchronizationContext.SetSynchronizationContext(new DispatcherSynchronizationContext(Dispatcher.CurrentDispatcher)); // so work done in the background reports back to this thread
        // Potato is drawn by the processor, so it takes no video memory away from the game.
        RenderOptions.ProcessRenderMode = RenderMode.SoftwareOnly;
        var app = new Application { ShutdownMode = ShutdownMode.OnMainWindowClose };
        app.Resources = (ResourceDictionary)XamlReader.Load(App.Resource("theme.xaml"));
        app.DispatcherUnhandledException += (o, e) => { App.Log("ERROR " + e.Exception); e.Handled = true; };
        bool play = args.Contains("--play"); var ui = new Launcher(play); app.MainWindow = ui.Win;
        new Thread(() => { while (true) { show.WaitOne(); ui.Win.Dispatcher.BeginInvoke(new Action(() => { ui.Win.Show(); ui.Win.WindowState = WindowState.Normal; ui.Win.Activate(); })); } }) { IsBackground = true }.Start();
        var page = args.FirstOrDefault(a => a.StartsWith("--page=")); if (page != null) { var nav = ui.Win.FindName("Nav" + page.Substring(7)) as System.Windows.Controls.RadioButton; if (nav != null) nav.IsChecked = true; }
        if (play) ui.Win.Dispatcher.BeginInvoke(new Action(() => ui.Play(!args.Contains("--no-backup"))));
        var shots = args.FirstOrDefault(a => a.StartsWith("--shots=")); if (shots != null) ui.Win.Loaded += delegate { ui.Shots(shots.Substring(8)); };
        return app.Run(ui.Win);
    }
}
