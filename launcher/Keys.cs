// Potato - the keyboard and mouse page: what each key of controls.ini does, by section, and setting one by pressing it.
using System;
using System.Collections.Generic;
using System.ComponentModel;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;
using System.Windows;
using System.Windows.Input;

static class KeyMap
{
    /// section|name in the file=what it does|... The file names keys after the engine's old layout ("sprint" is the button that jumps).
    static readonly string[] sections = {
        "Mouse|enabled=Keyboard and mouse on|sensitivity=Mouse sensitivity|invert_y=Turn the mouse upside down|wheel_invert=Turn the scroll wheel round|aim_key=Aim (beside the right mouse button)|shoot_key=Shoot (beside the left mouse button)|lmb_melee=Left mouse button punches when unarmed",
        "On foot|move_up=Forward (accelerate)|move_down=Back (brake, reverse)|move_left=Left|move_right=Right|crouch=Sprint|walk=Walk slowly (hold)|sprint=Jump, climb|reload=Crouch|cover=Cover|jump=Reload, melee|weapon_wheel=Weapons (hold), put away (tap)|enter_vehicle=Interact, enter or leave a vehicle|look_behind=Look behind|focus=Special ability|first_person_view=First-person view",
        "Phone, map and menus|dpad_up=Phone|dpad_down=Radar, quick navigation (hold)|dpad_left=Radio on foot|dpad_right=Detonate, partner menu (hold)|interact=Detonate, partner menu (one more key)|view=Map|menu=Pause menu|pause=Pause menu (one more key)|map=Pause menu (a third key)|confirm=Confirm in menus|cancel=Back in menus",
        "Driving|keyboard_driving=Drive with the move keys|vehicle_auto_center=Camera turns back behind the vehicle (controller only)|handbrake=Handbrake|horn=Horn / nitro|radio_wheel=Radio and vehicle menu|headlights=Headlights",
        "Minigames|left_stick_drag=Mouse as the left stick (hold)|right_stick_drag=Mouse as the right stick (hold; most minigames need no key)|right_stick_mouse=Mouse as the right stick (hold), springs back",
        "Aircraft|flight_throttle_up=Faster, climb|flight_throttle_down=Slower, descend|flight_yaw_left=Turn left|flight_yaw_right=Turn right|flight_pitch_down=Nose down|flight_pitch_up=Nose up|flight_roll_left=Roll left|flight_roll_right=Roll right|flight_fire=Fire|flight_gear=Landing gear" };
    /// The standard keys, as the engine has them (gameinput/mouse.rs, CLASSIC_PRESET).
    const string standard = "keyboard_driving=1;vehicle_auto_center=1;sensitivity=1.00;enabled=1;invert_y=0;wheel_invert=0;move_up=W;move_down=S;move_left=A;move_right=D;walk=B;sprint=SPACE;jump=R;crouch=SHIFT;reload=CTRL;enter_vehicle=F, E;interact=none;weapon_wheel=TAB;cover=Q, MOUSE3;look_behind=C;focus=CAPSLOCK;confirm=ENTER;cancel=BACKSPACE;view=M;first_person_view=V;menu=ESC;pause=P;map=none;dpad_up=UP, T;dpad_down=DOWN, Z;dpad_left=LEFT;dpad_right=RIGHT, ALT, G;aim_key=none;shoot_key=none;handbrake=SPACE;right_stick_mouse=none;horn=E;radio_wheel=Q;headlights=H;left_stick_drag=MOUSE4;right_stick_drag=N, MOUSE5;flight_throttle_up=W, NUMADD;flight_throttle_down=S, NUMSUBTRACT;flight_yaw_left=A, NUM7;flight_yaw_right=D, NUM9;flight_pitch_down=NUM8, I;flight_pitch_up=NUM5, K;flight_roll_left=NUM4, J;flight_roll_right=NUM6, L;flight_fire=SPACE, NUM0, MOUSE1;flight_gear=G";
    public static readonly Dictionary<string, string> Standard = standard.Split(';').Select(x => x.Split('=')).ToDictionary(x => x[0], x => x[1], StringComparer.OrdinalIgnoreCase);
    /// The other layout, for players who know it from elsewhere: the standard keys but for these.
    public static readonly Dictionary<string, string> Second = Other("horn=N;dpad_right=RIGHT, G;right_stick_mouse=ALT;right_stick_drag=MOUSE5");
    static Dictionary<string, string> Other(string changes) { var d = new Dictionary<string, string>(Standard, StringComparer.OrdinalIgnoreCase); foreach (var x in changes.Split(';').Select(x => x.Split('='))) d[x[0]] = x[1]; return d; }
    static bool Has(IniFile f, Dictionary<string, string> keys) { return keys.Where(x => IsKey(x.Key)).All(x => string.Equals(f.Get(null, x.Key) ?? Standard[x.Key], x.Value, StringComparison.OrdinalIgnoreCase)); }
    /// Which layout the file has: standard, second or own.
    public static string Layout(IniFile f) { return Has(f, Standard) ? "standard" : Has(f, Second) ? "second" : "own"; }
    static readonly HashSet<string> switches = new HashSet<string>(StringComparer.OrdinalIgnoreCase) { "enabled", "invert_y", "wheel_invert", "keyboard_driving", "vehicle_auto_center", "lmb_melee" };
    public static bool IsSwitch(string k) { return switches.Contains(k); }
    public static bool IsKey(string k) { return !IsSwitch(k) && k != "sensitivity"; }

    /// The name the file has for a key, by its Windows number. The engine reads the same names.
    static readonly Dictionary<int, string> names = Names();
    static Dictionary<int, string> Names()
    {
        var d = new Dictionary<int, string>(); for (int i = '0'; i <= '9'; i++) d[i] = ((char)i).ToString(); for (int i = 'A'; i <= 'Z'; i++) d[i] = ((char)i).ToString();
        for (int i = 1; i <= 12; i++) d[0x6F + i] = "F" + i; for (int i = 0; i <= 9; i++) d[0x60 + i] = "NUM" + i;
        foreach (var x in "1=MOUSE1 2=MOUSE2 4=MOUSE3 5=MOUSE4 6=MOUSE5 20=SPACE 10=SHIFT A0=SHIFT A1=RSHIFT 11=CTRL A2=CTRL A3=RCTRL 12=ALT A4=ALT A5=RALT 9=TAB D=ENTER 1B=ESC 8=BACKSPACE 26=UP 28=DOWN 25=LEFT 27=RIGHT 14=CAPSLOCK 2D=INSERT 2E=DELETE 24=HOME 23=END 21=PAGEUP 22=PAGEDOWN 6A=NUMMULTIPLY 6B=NUMADD 6D=NUMSUBTRACT 6E=NUMDECIMAL 6F=NUMDIVIDE BD=MINUS BB=EQUALS BC=COMMA BE=PERIOD BF=SLASH BA=SEMICOLON DB=LBRACKET DD=RBRACKET DC=BACKSLASH C0=GRAVE DE=QUOTE".Split(' ')) { int i = x.IndexOf('='); d[Convert.ToInt32(x.Substring(0, i), 16)] = x.Substring(i + 1); }
        return d;
    }
    public static string Name(int vk) { string n; return names.TryGetValue(vk, out n) ? n : null; }
    static readonly HashSet<string> also = new HashSet<string>("LSHIFT LCTRL LALT CONTROL SPACEBAR RETURN ESCAPE BACK CAPS INS DEL PGUP PGDN LMB RMB MMB XBUTTON1 XBUTTON2 NONE UNBOUND".Split(' '));
    /// What is typed, in the file's form, or null with what is wrong.
    public static string Read(string k, string typed, out string wrong)
    {
        wrong = null; typed = (typed ?? "").Trim();
        if (k == "sensitivity") { double s; if (double.TryParse(typed.Replace(',', '.'), System.Globalization.NumberStyles.Float, System.Globalization.CultureInfo.InvariantCulture, out s) && s >= 0.05 && s <= 10) return s.ToString("0.00", System.Globalization.CultureInfo.InvariantCulture); wrong = "The sensitivity is a number from 0.05 to 10."; return null; }
        if (typed == "") return "none"; var all = new List<string>();
        foreach (var x in typed.Split(',').Select(x => x.Trim().ToUpperInvariant()).Where(x => x != ""))
        {
            if (x == "F9" || x == "F10") { wrong = x + " belongs to Potato's own menu. Pick another key."; return null; }
            if (!names.ContainsValue(x) && !also.Contains(x)) { wrong = "Potato does not know the key \"" + x + "\". Use Set and press the key."; return null; }
            if (!all.Contains(x)) all.Add(x);
        }
        if (all.Count > 1) all.RemoveAll(x => x == "NONE" || x == "UNBOUND"); return all.Count == 0 || all[0] == "NONE" || all[0] == "UNBOUND" ? "none" : string.Join(", ", all);
    }

    /// The rows of the page: what the file has, in sections; a name of the file no section knows comes last.
    public static List<KeyRow> Rows(IniFile f, Launcher ui)
    {
        var has = f.Items(null).Select(x => x.Key).Where(k => !k.Equals("profile", StringComparison.OrdinalIgnoreCase)).ToList(); var rows = new List<KeyRow>();
        foreach (var s in sections)
        {
            var x = s.Split('|'); string head = x[0];
            foreach (var e in x.Skip(1)) { int i = e.IndexOf('='); string k = e.Substring(0, i); if (has.RemoveAll(h => h.Equals(k, StringComparison.OrdinalIgnoreCase)) == 0 && !Standard.ContainsKey(k)) continue; rows.Add(new KeyRow(f, k, e.Substring(i + 1), x[0], ui) { Head = head }); head = null; }
        }
        string more = "More"; foreach (var k in has.Distinct(StringComparer.OrdinalIgnoreCase)) { string w = Regex.Replace(k.Replace('_', ' '), "(?<=[a-z])(?=[A-Z])", " ").ToLowerInvariant(); rows.Add(new KeyRow(f, k, char.ToUpperInvariant(w[0]) + w.Substring(1), "More", ui) { Head = more }); more = null; }
        foreach (var r in rows) r.All = rows; return rows;
    }
    /// All keys as the layout has them; switches and the mouse's speed stay.
    public static void Use(string path, bool second) { var f = IniFile.Load(path, false); foreach (var x in second ? Second : Standard) if (IsKey(x.Key)) f.Set("", x.Key, x.Value, true); f.Set("", "profile", second ? "custom" : "classic", true); f.Save(); }
    /// All keys back to the standard ones.
    public static void Reset(string path) { var f = IniFile.Load(path, false); foreach (var x in Standard) f.Set("", x.Key, x.Value, true); f.Set("", "profile", "classic", true); f.Save(); }
    /// Imports `control.ini` (singular) into `controls.ini` if present and newer (or if `controls.ini` is missing).
    public static bool SyncControlIni(string controlsPath)
    {
        try
        {
            string dir = Path.GetDirectoryName(controlsPath) ?? App.Root;
            string[] candidates = { Path.Combine(dir, "control.ini"), Path.Combine(App.Root, "engines", "fast", "controls.ini"), Path.Combine(App.DataDir, "control.ini"), Path.Combine(App.TitleDir, "control.ini") };
            foreach (var src in candidates)
            {
                if (!File.Exists(src)) continue;
                if (!File.Exists(controlsPath) || File.GetLastWriteTimeUtc(src) > File.GetLastWriteTimeUtc(controlsPath))
                {
                    File.Copy(src, controlsPath, true);
                    App.Log("synced " + src + " -> " + controlsPath);
                    return true;
                }
            }
        }
        catch (Exception e) { App.Log("control.ini sync: " + e.Message); }
        return false;
    }
}

/// Deterministic hotkey conflict resolver: enabled mods take priority over engine/launcher shortcuts.
/// Conflicting engine hotkeys are remapped to the first free function key, persisted in potato.ini [hotkeys],
/// and restored automatically when the conflicting mod is disabled or removed.
static class ModHotkeys
{
    public const string DefaultOverlay = "F9", DefaultMenu = "F10", DefaultNotice = "F11";
    static readonly string[] Candidates = { "F8", "F12", "F6", "F5", "F4", "F3", "INSERT", "HOME" };
    /// The keys a mod has where its own file leaves them to it.
    static readonly Dictionary<string, string> Usual = new Dictionary<string, string>(StringComparer.OrdinalIgnoreCase) { { "Kerosene|menu_key", "F4" }, { "Kerosene|first_person_key", "F7" } };
    /// What can be picked for a mod's key.
    public static readonly string[] Picks = { "auto", "none", "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12", "INSERT", "HOME", "END", "DELETE", "PAGE UP", "PAGE DOWN" };
    /// One key in a mod's own settings file.
    public class ModKey
    {
        public string Mod, File, Name, Value;
        public string Label { get { string w = Regex.Replace(Name, @"_?(hot)?key$|^(hot)?key_?", "", RegexOptions.IgnoreCase).Replace('_', ' ').Trim(); return w == "" ? "Hotkey" : char.ToUpperInvariant(w[0]) + w.Substring(1); } }
        /// The key it comes to, or null where only the mod knows.
        public string Real { get { string u; if (Value.Equals("auto", StringComparison.OrdinalIgnoreCase)) return Usual.TryGetValue(Mod + "|" + Name, out u) ? u : null; return Value.Equals("none", StringComparison.OrdinalIgnoreCase) ? null : Value.ToUpperInvariant(); } }
    }
    static readonly Regex KeyLine = new Regex(@"^(\s*)((?:[A-Za-z]\w*_)?(?:hot)?key(?:_\w+)?|toggle|menu)(\s*[=:]\s*""?)([^"";#\r\n]*?)(""?\s*(?:[;#].*)?)$", RegexOptions.IgnoreCase);
    static readonly Regex KeyValue = new Regex(@"^(auto|none|F(1[0-2]|[1-9])|INSERT|INS|HOME|END|DELETE|DEL|PGUP|PGDN|PAGE ?UP|PAGE ?DOWN|PAUSE|SCROLL LOCK|NUM ?\S)$", RegexOptions.IgnoreCase);
    /// The mods' own files: beside them, and in the folder that has a mod's name. Files of a mod that is off are left out.
    static IEnumerable<string[]> Files_(string dir)
    {
        Func<string, bool> ini = f => { string x = Path.GetExtension(f).ToLowerInvariant(); return (x == ".ini" || x == ".cfg" || x == ".toml") && new FileInfo(f).Length <= 256 * 1024; };
        Func<string, bool> off = n => (File.Exists(Path.Combine(dir, n + ".asi.off")) || File.Exists(Path.Combine(dir, n + ".dll.off"))) && !File.Exists(Path.Combine(dir, n + ".asi")) && !File.Exists(Path.Combine(dir, n + ".dll"));
        foreach (var f in Directory.GetFiles(dir).Where(ini)) { string n = Path.GetFileNameWithoutExtension(f); if (!off(n)) yield return new[] { n, f }; }
        foreach (var d in Directory.GetDirectories(dir))
        {
            string n = Path.GetFileName(d); if (off(n)) continue;
            foreach (var f in Directory.GetFiles(d).Where(ini)) { string x = Path.GetFileNameWithoutExtension(f).ToLowerInvariant(); if (x == "settings" || x == "config" || x == "keys" || x == "hotkeys" || x == n.ToLowerInvariant()) yield return new[] { n, f }; }
        }
    }
    public static List<ModKey> Keys(string dir)
    {
        var all = new List<ModKey>(); if (string.IsNullOrEmpty(dir) || !Directory.Exists(dir)) return all;
        try
        {
            foreach (var f in Files_(dir)) foreach (var line in File.ReadAllLines(f[1]))
            {
                var m = KeyLine.Match(line); if (!m.Success || !KeyValue.IsMatch(m.Groups[4].Value.Trim())) continue;
                all.Add(new ModKey { Mod = f[0], File = f[1], Name = m.Groups[2].Value, Value = m.Groups[4].Value.Trim() });
            }
        }
        catch (Exception e) { App.Log("mod hotkey scan: " + e.Message); }
        return all;
    }
    /// Writes another key into the mod's own file; everything else in it stays as it is. The file as it was before the first change is kept beside it.
    public static void Change(ModKey k, string value)
    {
        string text = File.ReadAllText(k.File); var bytes = File.ReadAllBytes(k.File); bool bom = bytes.Length > 2 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF;
        string nl = text.Contains("\r\n") ? "\r\n" : "\n"; var lines = text.Split(new[] { nl }, StringSplitOptions.None); bool done = false;
        for (int i = 0; i < lines.Length && !done; i++)
        {
            var m = KeyLine.Match(lines[i]); if (!m.Success || !m.Groups[2].Value.Equals(k.Name, StringComparison.OrdinalIgnoreCase) || !KeyValue.IsMatch(m.Groups[4].Value.Trim())) continue;
            lines[i] = m.Groups[1].Value + m.Groups[2].Value + m.Groups[3].Value + value + m.Groups[5].Value; done = true;
        }
        if (!done) throw new InvalidOperationException("The mod's file no longer has this key.");
        string kept = k.File + ".before-potato"; if (!File.Exists(kept)) File.Copy(k.File, kept);
        File.WriteAllText(k.File, string.Join(nl, lines), new System.Text.UTF8Encoding(bom)); k.Value = value;
    }
    public class Result { public string Overlay = DefaultOverlay, Menu = DefaultMenu, Notice = DefaultNotice; public List<string> Remapped = new List<string>(); }

    /// The keys that mods have, and what Kerosene takes by itself when it has no file yet.
    public static HashSet<string> ScanModKeys(string modsDir)
    {
        var all = Keys(modsDir); var used = new HashSet<string>(all.Select(k => k.Real).Where(x => x != null), StringComparer.OrdinalIgnoreCase);
        if (!string.IsNullOrEmpty(modsDir) && File.Exists(Path.Combine(modsDir, "Kerosene.asi")) && !all.Any(k => k.Mod.Equals("Kerosene", StringComparison.OrdinalIgnoreCase))) foreach (var x in Usual.Where(x => x.Key.StartsWith("Kerosene|"))) used.Add(x.Value);
        return used;
    }

    public static Result ResolveKeys(HashSet<string> modKeys, string overlay = null, string menu = null)
    {
        var r = new Result();
        var taken = new HashSet<string>(modKeys, StringComparer.OrdinalIgnoreCase);
        Func<string, string, string> pick = (name, wanted) =>
        {
            if (!taken.Contains(wanted)) { taken.Add(wanted); return wanted; }
            foreach (var alt in Candidates)
            {
                if (!taken.Contains(alt)) { taken.Add(alt); r.Remapped.Add(name + ":" + wanted + "->" + alt); return alt; }
            }
            return wanted;
        };
        r.Overlay = pick("overlay", overlay ?? DefaultOverlay);
        r.Menu = pick("menu", menu ?? DefaultMenu);
        r.Notice = pick("notice", DefaultNotice);
        return r;
    }

    public static Result Resolve(string modsDir, IniFile config)
    {
        var r = ResolveKeys(ScanModKeys(modsDir), config == null ? null : config.Get("hotkeys", "overlay_wanted"), config == null ? null : config.Get("hotkeys", "menu_wanted")); // the player's own choice, unless a mod has that key
        if (config != null)
        {
            config.Set("hotkeys", "overlay", r.Overlay == DefaultOverlay ? null : r.Overlay);
            config.Set("hotkeys", "menu", r.Menu == DefaultMenu ? null : r.Menu);
            config.Set("hotkeys", "notice", r.Notice == DefaultNotice ? null : r.Notice);
            if (config.Path != null) config.Save();
        }
        if (r.Remapped.Count > 0) App.Log("hotkey conflict resolved (mod priority): " + string.Join(", ", r.Remapped));
        return r;
    }

    public static int RunSelfTest()
    {
        int fail = 0;
        var a = ResolveKeys(new HashSet<string>(new[] { "F9" }, StringComparer.OrdinalIgnoreCase));
        if (a.Overlay == "F9" || a.Menu != "F10") { Console.Error.WriteLine("FAIL: F9 conflict should remap overlay only, got " + a.Overlay + "/" + a.Menu); fail++; }
        var b = ResolveKeys(new HashSet<string>(new[] { "F9", "F10", "F8" }, StringComparer.OrdinalIgnoreCase));
        if (b.Overlay == "F9" || b.Menu == "F10" || b.Overlay == b.Menu || b.Overlay == "F8" || b.Menu == "F8") { Console.Error.WriteLine("FAIL: multi-conflict remap invalid: " + b.Overlay + "/" + b.Menu); fail++; }
        var c = ResolveKeys(new HashSet<string>(StringComparer.OrdinalIgnoreCase));
        if (c.Overlay != "F9" || c.Menu != "F10" || c.Notice != "F11") { Console.Error.WriteLine("FAIL: removing mod must restore defaults, got " + c.Overlay + "/" + c.Menu + "/" + c.Notice); fail++; }
        var w = ResolveKeys(new HashSet<string>(StringComparer.OrdinalIgnoreCase), "F8", "INSERT"); if (w.Overlay != "F8" || w.Menu != "INSERT") { Console.Error.WriteLine("FAIL: the player's own keys are not kept: " + w.Overlay + "/" + w.Menu); fail++; }
        string t = Path.Combine(Path.GetTempPath(), "potato-keys-" + Guid.NewGuid().ToString("N"));
        try
        {
            Directory.CreateDirectory(Path.Combine(t, "Kerosene")); string ini = Path.Combine(t, "Kerosene", "settings.ini"); File.WriteAllText(ini, "# Hotkeys (menu_key, x):\nmenu_key=auto\nkeybind.1=F5|none|0\nclean_key=none ; off\n"); File.WriteAllText(Path.Combine(t, "Other.ini"), "[keys]\r\nreload_key = Insert\r\n");
            var k = Keys(t); var at = k.FirstOrDefault(x => x.Name == "menu_key"); if (k.Count != 3 || at == null || at.Real != "F4" || !ScanModKeys(t).SetEquals(new[] { "F4", "INSERT" })) { Console.Error.WriteLine("FAIL: mods' keys are not found: " + string.Join(", ", k.Select(x => x.Mod + "." + x.Name + "=" + x.Value))); fail++; }
            else { Change(at, "F10"); if (File.ReadAllText(ini) != "# Hotkeys (menu_key, x):\nmenu_key=F10\nkeybind.1=F5|none|0\nclean_key=none ; off\n" || ResolveKeys(ScanModKeys(t)).Menu == "F10") { Console.Error.WriteLine("FAIL: a mod's key is not changed cleanly"); fail++; } }
        }
        finally { try { Directory.Delete(t, true); } catch (IOException) { } }
        Console.WriteLine(fail == 0 ? "PASS: ModHotkey conflict resolution self-test succeeded." : "FAIL: ModHotkey self-test failed (" + fail + ").");
        return fail;
    }
}

/// A line of the page: a switch, or a key that can be typed or pressed.
class KeyRow : INotifyPropertyChanged
{
    readonly IniFile file; readonly Launcher ui; public readonly string Key, Section; public List<KeyRow> All; bool waits;
    public KeyRow(IniFile f, string key, string label, string section, Launcher ui) { file = f; Key = key; Label = label; Section = section; this.ui = ui; }
    public string Label { get; private set; }
    public string Head { get; set; } public Visibility HeadShown { get { return Head == null ? Visibility.Collapsed : Visibility.Visible; } }
    string Now { get { string v = file.Get(null, Key), s; return v ?? (KeyMap.Standard.TryGetValue(Key, out s) ? s : ""); } }
    public Visibility SwitchShown { get { return KeyMap.IsSwitch(Key) ? Visibility.Visible : Visibility.Collapsed; } }
    public Visibility TextShown { get { return KeyMap.IsSwitch(Key) ? Visibility.Collapsed : Visibility.Visible; } }
    public Visibility SetShown { get { return KeyMap.IsKey(Key) ? Visibility.Visible : Visibility.Collapsed; } }
    public bool On { get { return Now != "0" && !Now.Equals("off", StringComparison.OrdinalIgnoreCase) && !Now.Equals("false", StringComparison.OrdinalIgnoreCase); } set { if (value != On) Save(value ? "1" : "0"); } }
    public string Value
    {
        get { return waits ? "Press a key or mouse button" : Now.Equals("none", StringComparison.OrdinalIgnoreCase) ? "" : Now; }
        set { if (waits || value == Value) return; string wrong, v = KeyMap.Read(Key, value, out wrong); if (v == null) { ui.Toast(wrong); Win(() => Tell("Value")); return; } Save(v); }
    }
    static void Win(Action f) { System.Windows.Threading.Dispatcher.CurrentDispatcher.BeginInvoke(f); }
    void Save(string v)
    {
        file.Set("", Key, v, true); bool std = KeyMap.Standard.Where(x => KeyMap.IsKey(x.Key)).All(x => string.Equals(file.Get(null, x.Key) ?? x.Value, x.Value, StringComparison.OrdinalIgnoreCase));
        file.Set("", "profile", std ? "classic" : "custom", true); // as the engine itself names an edited layout
        ui.Safely(file.Save); foreach (var r in All) r.Refresh(); if (ui.Running) ui.Toast("Used after a restart. In the game, F10 has the keys as well.");
    }
    public void Refresh() { foreach (var p in new[] { "Value", "On", "Tags", "TagsShown", "ResetShown", "SetText" }) Tell(p); }
    static IEnumerable<string> Split(string v) { return v.Split(',').Select(x => x.Trim().ToUpperInvariant()).Where(x => x != "" && x != "NONE"); }
    /// Other things of the same section on the same key.
    public string Tags { get { if (!KeyMap.IsKey(Key) || All == null) return ""; var mine = Split(Now).ToList(); var o = All.Where(r => r != this && r.Section == Section && KeyMap.IsKey(r.Key) && Split(r.Now).Any(mine.Contains)).Select(r => r.Label).ToList(); return o.Count == 0 ? "" : "The same key also does: " + string.Join("; ", o) + "."; } }
    public Visibility TagsShown { get { return Tags == "" ? Visibility.Collapsed : Visibility.Visible; } }
    string Std { get { string s; return KeyMap.Standard.TryGetValue(Key, out s) ? s : null; } }
    public Visibility ResetShown { get { return Std == null || string.Equals(Std, Now, StringComparison.OrdinalIgnoreCase) ? Visibility.Collapsed : Visibility.Visible; } }
    public ICommand ResetCommand { get { return new Do(() => { if (Std != null) Save(Std); }); } }
    public string SetText { get { return waits ? "Cancel" : "Set"; } }
    public ICommand SetCommand { get { return new Do(() => { if (waits) { Wait(false); return; } foreach (var r in All) r.Wait(false); Wait(true); ui.NextKey = Pressed; }); } }
    void Wait(bool on) { if (waits == on) return; waits = on; if (!on) ui.NextKey = null; Tell("Value"); Tell("SetText"); }
    /// The next key or mouse button after Set.
    public void Pressed(int vk)
    {
        Wait(false); string n = KeyMap.Name(vk), wrong; if (n == null) { ui.Toast("The game cannot use that key. Pick another one."); return; }
        string v = KeyMap.Read(Key, n, out wrong); if (v == null) { ui.Toast(wrong); return; } if (v != Now) Save(v); else Refresh();
    }
    public event PropertyChangedEventHandler PropertyChanged; void Tell(string n) { var h = PropertyChanged; if (h != null) h(this, new PropertyChangedEventArgs(n)); }
}
