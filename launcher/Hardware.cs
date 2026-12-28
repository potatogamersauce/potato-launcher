// Potato - what this PC has, and the settings that fit it.
// The 4 GB settings in defaults\settings.ini are the base. Every other card gets those with a few changes, so there is one set to look after.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;

/// One graphics card, whoever made it.
class Card
{
    public string Name = "", Key = ""; public long Luid; public uint Vendor; public long Memory; public bool MeshShaders, RayTracing, Asked, BuiltIn;
    public double Gb { get { return Memory / 1073741824.0; } }
    public bool Nvidia { get { return Vendor == 0x10DE; } }
    public bool Amd { get { return Vendor == 0x1002 || Vendor == 0x1022; } }
    public bool Intel { get { return Vendor == 0x8086; } }
    public bool Rtx { get { return Nvidia && Name.IndexOf("RTX", StringComparison.OrdinalIgnoreCase) >= 0; } }
    /// Written to potato.ini, to notice another card later.
    public string Id { get { return Name + ", " + Math.Round(Gb).ToString("0", CultureInfo.InvariantCulture) + " GB"; } }
}

static class Hardware
{
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Desc { [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 128)] public string name; public uint vendor, device, sub, revision; public UIntPtr dedicated, system, shared; public long luid; public uint flags; }
    [DllImport("dxgi.dll")] static extern int CreateDXGIFactory1(ref Guid iid, out IntPtr factory);
    [DllImport("d3d12.dll")] static extern int D3D12CreateDevice(IntPtr adapter, int level, ref Guid iid, out IntPtr device);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int Enum1(IntPtr self, uint i, out IntPtr adapter);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int GetDesc1(IntPtr self, out Desc d);
    [UnmanagedFunctionPointer(CallingConvention.StdCall)] delegate int Feature(IntPtr self, int what, [In, Out] int[] data, int size);
    /// Function number n of a system object.
    static T Call<T>(IntPtr o, int n) { return (T)(object)Marshal.GetDelegateForFunctionPointer(Marshal.ReadIntPtr(Marshal.ReadIntPtr(o), n * IntPtr.Size), typeof(T)); }

    static Card best, auto; static bool looked; static readonly List<Card> all = new List<Card>();
    /// Every graphics card of this PC, in Windows' order, and the one Potato would take by itself.
    public static List<Card> Found { get { Best(); return all; } }
    public static Card Auto { get { Best(); return auto; } }
    /// Runs the game on this card from now on; null: Potato takes the best one. Kept by name, as Windows numbers the cards anew at each start.
    public static void Choose(Card c) { Best(); App.Put("potato", "card", c == null ? "" : c.Key); best = c ?? auto; }
    /// The chosen card for the engine, or "" when Potato chooses or the card is gone.
    public static string Chosen { get { var c = Best(); return c != null && c.Luid != 0 && c.Key == App.Get("potato", "card", "") ? c.Luid.ToString(CultureInfo.InvariantCulture) : ""; } }
    public static void Pretend(string t)
    {
        var p = t.Split(';'); bool rt = p.Length < 4 || p[3] == "1"; looked = true;
        if (p.Length > 4) Screen = int.Parse(p[4]); best = new Card { Name = p[0], Vendor = Convert.ToUInt32(p[1], 16), Memory = (long)(double.Parse(p[2], CultureInfo.InvariantCulture) * 1073741824.0), Asked = true, RayTracing = rt, MeshShaders = true }; auto = best; all.Clear(); all.Add(best);
    }
    /// The better of two cards for the game: one that can run it, then a card of its own before graphics built into the processor (those can be
    /// given as much memory in the BIOS, and won on laptops with two), then the one with more memory.
    public static bool Better(Card a, Card b) { return b == null || (a.MeshShaders != b.MeshShaders ? a.MeshShaders : a.BuiltIn != b.BuiltIn ? b.BuiltIn : a.Memory > b.Memory); }
    /// The card the game should run on. Null when Windows shows none.
    public static Card Best() { if (!looked) { looked = true; try { best = Find(); } catch (Exception e) { App.Log("graphics card check: " + e.Message); } } return best; }
    static Card Find()
    {
        var iid = new Guid("770aae78-f26f-4dba-a829-253c83d1b387"); IntPtr factory; if (CreateDXGIFactory1(ref iid, out factory) < 0) return null; Card card = null;
        try
        {
            var next = Call<Enum1>(factory, 12); IntPtr a;
            for (uint i = 0; next(factory, i, out a) >= 0; i++)
            {
                try
                {
                    Desc d; if (Call<GetDesc1>(a, 10)(a, out d) < 0 || (d.flags & 2) != 0) continue; // flag 2: a card made of software
                    var c = new Card { Name = d.name.Trim(), Vendor = d.vendor, Memory = (long)d.dedicated, Luid = d.luid }; if (all.Any(x => x.Luid == c.Luid)) continue;
                    int same = all.Count(x => x.Id == c.Id); c.Key = c.Id + (same == 0 ? "" : " (" + (same + 1) + ")"); Ask(a, c); all.Add(c); if (Better(c, card)) card = c;
                }
                finally { Marshal.Release(a); }
            }
            foreach (var c in all) if (!c.Asked && Regex.IsMatch(c.Name, @"\b(GTX|GT|MX|Quadro [KMP])\b|\bRX (4|5)\d\d\b|\bRX 5\d00|Radeon (VII|Vega)|Vega", RegexOptions.IgnoreCase)) c.Asked = true; // Windows did not answer, but none of these trace rays
        }
        finally { Marshal.Release(factory); }
        auto = card; string mine = App.Get("potato", "card", ""); return mine == "" ? card : all.FirstOrDefault(c => c.Key == mine) ?? card;
    }
    /// The two things the game needs that older cards lack, and whether the card shares the processor's memory.
    static void Ask(IntPtr adapter, Card card)
    {
        var iid = new Guid("189819f1-1db6-4b57-be54-1821339b85f7"); IntPtr dev; if (D3D12CreateDevice(adapter, 0xc000, ref iid, out dev) < 0) return;
        try { var q = Call<Feature>(dev, 13); var five = new int[3]; var seven = new int[2]; var build = new int[4]; card.BuiltIn = q(dev, 1, build, 16) >= 0 && build[2] != 0; card.Asked = true; card.RayTracing = q(dev, 27, five, 12) >= 0 && five[2] >= 11; card.MeshShaders = q(dev, 32, seven, 8) >= 0 && seven[0] >= 10; }
        finally { Marshal.Release(dev); }
    }

    /// About how fast a card draws, as a multiple of the RTX 3050 Laptop all settings were measured on. From published comparisons
    /// of the cards, not from tests with this game; what is still too heavy, the engine's guard thins while playing.
    static readonly string[] Speeds = {
        "RTX 5090=8; RTX 5080=5.5; RTX 5070 Ti=4.8; RTX 5070=3.9; RTX 5060 Ti=2.8; RTX 5060=2.4; RTX 5050=1.7",
        "RTX 4090=6.3; RTX 4080=4.9; RTX 4070 Ti=3.9; RTX 4070 SUPER=3.7; RTX 4070=3.2; RTX 4060 Ti=2.4; RTX 4060=1.95; RTX 4050=1.8",
        "RTX 3090=3.8; RTX 3080=3.3; RTX 3070 Ti=2.7; RTX 3070=2.5; RTX 3060 Ti=2.2; RTX 3060=1.7; RTX 3050=1.3",
        "RTX 2080 Ti=2.5; RTX 2080=2; RTX 2070=1.7; RTX 2060=1.4; GTX 1080 Ti=2.2; GTX 1080=1.7; GTX 1070=1.4; GTX 1060=0.9; GTX 1660=1.1; GTX 1650=0.7",
        "RX 9070=4.2; RX 9060=2.3; RX 7900=4.2; RX 7800=2.8; RX 7700=2.4; RX 7600=1.6; RX 6950=3.4; RX 6900=3; RX 6800=2.6; RX 6750=2.1; RX 6700=1.9; RX 6650=1.5; RX 6600=1.3; RX 6550=0.8; RX 6500=0.8; RX 6400=0.55; RX 6300=0.5; RX 5700=1.6; RX 5600=1.4; RX 5500=0.8",
        "Arc B580=1.9; Arc B570=1.7; Arc A770=1.6; Arc A750=1.5; Arc A580=1.3" };
    static double Speed(Card c)
    {
        string name = System.Text.RegularExpressions.Regex.Replace(c.Name, @"\((R|TM)\)|\s+", m => m.Value.Trim() == "" ? " " : ""); bool laptop = name.IndexOf("Laptop", StringComparison.OrdinalIgnoreCase) >= 0 || name.IndexOf("Max-Q", StringComparison.OrdinalIgnoreCase) >= 0 || System.Text.RegularExpressions.Regex.IsMatch(name, @"RX \d{4}(M|S)\b");
        foreach (var x in Speeds.SelectMany(l => l.Split(';')).Select(x => x.Trim().Split('='))) // Ti and Super stand before the plain card
            if (name.IndexOf(x[0], StringComparison.OrdinalIgnoreCase) >= 0) { double v = double.Parse(x[1], CultureInfo.InvariantCulture); return laptop ? v * (v > 3 ? 0.65 : 0.78) : v; }
        return c.Gb < 7.2 ? 1.4 : c.Gb < 11 ? 2 : c.Gb < 15 ? 2.4 : 3.2; // a card not in the list
    }
    /// The monitor's height for --card, else 0 to look.
    public static int Screen; static int ScreenHeight() { return Screen > 0 ? Screen : Native.ScreenHeight(); }

    // ---- settings for a card -----------------------------------------------------
    public static string Size(Card c) { double g = c.Gb; return g < 3.3 ? "2 GB" : g < 5.2 ? "4 GB" : g < 7.2 ? "6 GB" : g < 11 ? "8 GB" : "12 GB"; }

    /// The game's darkened edges turn a dim road black: off in Performance for every card (the user's choice, 2026-12-28),
    /// and in all modes without ray tracing, where less light reaches the ground.
    public static bool DarkEdges(Card c, string mode) { return mode == "performance" || c != null && c.Asked && !c.RayTracing; }

    /// What differs from the 4 GB settings, by the names in settings.ini.
    public static Dictionary<string, string> Changes(Card c, string mode)
    {
        var d = new Dictionary<string, string>(); Action<string> put = t => { foreach (var x in t.Split(';')) { int i = x.IndexOf('='); d[x.Substring(0, i).Trim()] = x.Substring(i + 1).Trim(); } };
        const string small = "resolution=1280x720; upscaler_mode=performance; crowd_density=25%; traffic_density=25%; decal_quality=low; deepsurface_quality=low";
        // DLSS needs an RTX card. XeSS runs best on Intel's own cards and FSR runs on all of them.
        d["upscaler"] = c.Rtx ? "dlss" : c.Intel ? "xess" : "fsr"; if (!c.Nvidia) d["reflex"] = "off";
        // DLSS starts from 1280x720 at quality (defaults/settings.ini), the user's choice: 18 % faster than 1664x936 at quality. The others sharpen less.
        if (!c.Rtx) put("resolution=1280x720; upscaler_mode=quality; upscaler_sharpening=0.4");
        // The picture's size follows how fast the card is, the textures how much memory it has, and neither goes past the monitor.
        double speed = Speed(c);
        put("distance_blur=off"); put("distance_haze=off"); // experimental: only for who picks them
        if (DarkEdges(c, mode)) put("vignette=off"); // it grows with speed and made the road behind a fast car black at night
        if (mode == "performance")
        {
            put("crowd_density=50%; traffic_density=50%");
            if (c.Gb < 3.3) put(small); else if (c.Gb > 7.2) put("texture_detail=full; crowd_density=75%; traffic_density=75%"); else if (c.Gb > 5.2) put("texture_detail=1 level down");
            if (c.Gb > 5.2 && speed >= 1.6) put("resolution=1920x1080; upscaler_mode=balanced; upscaler_sharpening=0.4");
            return d;
        }
        // All modes but Performance: the game's own camera effects and a softer sharpening, the user's choice (2026-12-28); at 20 fps none of them cost a measurable part of a frame.
        put("depth_of_field=default; motion_blur=default; chromatic_aberration=default; film_grain=default"); if (!DarkEdges(c, mode)) put("vignette=default"); if (c.Rtx) put("upscaler_sharpening=0.2");
        if (mode != "high" && mode != "ultra")
        {
            // Performance Quality: at 4 GB the settings of defaults/settings.ini as they were measured. More memory gives sharper textures, a faster
            // card a bigger picture, so it never looks worse than Performance. Estimated from the cards' speed, not tried on them.
            // Measured on a 4 GB RTX laptop, driving at 22 m/s (2026-12-28): 1280x720 ultra quality 16.1 fps, 1600x900 quality 15.0, 1920x1080 quality 12.7; textures one level finer cost no frames.
            if (c.Rtx) put("upscaler_mode=ultra quality; texture_detail=1 level down");
            if (c.Gb < 3.3) put(small); else if (c.Gb > 7.2) put("texture_detail=full; crowd_density=75%; traffic_density=75%"); else if (c.Gb > 5.2) put("texture_detail=1 level down");
            if (c.Gb > 5.2 && speed >= 1.6) put("resolution=1920x1080; upscaler_mode=quality; upscaler_sharpening=" + (c.Rtx ? "0.2" : "0.4"));
            return d;
        }
        d["texture_upgrades_a_frame"] = "40"; // the other two modes are for cards at 15 to 25 frames, which need more a frame (defaults/settings.ini)
        put(speed < 1.5 ? "resolution=1920x1080; upscaler_mode=performance" : speed < 2.1 ? "resolution=1920x1080; upscaler_mode=balanced" : speed < 3 || c.Gb < 7.2 ? "resolution=1920x1080; upscaler_mode=quality"
            : speed < 4.4 || c.Gb < 11 ? "resolution=2560x1440; upscaler_mode=balanced" : speed < 6 || c.Gb < 15 ? "resolution=2560x1440; upscaler_mode=quality" : "resolution=3840x2160; upscaler_mode=performance");
        d["upscaler_sharpening"] = c.Rtx ? "0.2" : "0.4"; int high = ScreenHeight();
        if (high > 0 && high < 1440 && d["resolution"] != "1920x1080") put("resolution=1920x1080; upscaler_mode=quality");
        else if (high > 0 && high < 2160 && d["resolution"] == "3840x2160") put("resolution=2560x1440; upscaler_mode=quality");
        // The names have to hold (the user, 2026-12-28): Quality never upscales from less than "balanced", Ultra Quality a step finer than Quality would.
        d["upscaler_mode"] = d["upscaler_mode"] == "performance" ? "balanced" : mode == "ultra" ? "quality" : d["upscaler_mode"]; if (d["resolution"] == "1920x1080" && c.Gb > 5.2 && speed >= 1.6) d["upscaler_mode"] = "quality"; // Performance Quality has that on these cards
        if (mode == "high") { put("texture_detail=1 level down; crowd_density=75%; traffic_density=75%; vehicle_hd_count=2"); if (c.Gb > 7.2) put("texture_detail=full; people_texture_limit=medium; people_props_texture_limit=medium; vehicle_texture_limit=medium; weapon_texture_limit=medium; directional_shadow_quality=medium; particle_quality=medium"); return d; }
        put("texture_detail=full; crowd_density=85%; traffic_density=85%; object_detail_distance=0.75; grass_lod=0.75; vehicle_hd_count=3; " + All("medium"));
        if (c.Gb >= 11 && speed >= 3)
        {
            put("object_detail_distance=1; grass_lod=1; vehicle_hd_count=4; decal_quality=high; " + All("high")); if (speed >= 4.4) put("rt_dynamic_shadows=on; rt_lod_light_shadows=on");
            if (Environment.ProcessorCount >= 16) put("crowd_density=100%; traffic_density=100%"); // people and cars are the processor's work
        }
        else if (c.Gb >= 11) put("texture_quality=high; people_texture_limit=high; people_props_texture_limit=high; vehicle_texture_limit=high; weapon_texture_limit=high"); // much memory on a slower card: sharp textures, the rest as with 8 GB
        d["rt_directional_shadows"] = "low"; // above low the shade of leaves becomes one solid patch and hair can glow in the sun, for 6 % fewer frames (measured by the port Suspect on an RTX 3070)
        return d;
    }
    /// What a preset changes on top of the settings for the card.
    public static Dictionary<string, string> Preset(Card c, string kind)
    {
        var d = new Dictionary<string, string>(); bool small = c.Gb < 5.2;
        if (kind == "faster") { if (small) d["resolution"] = "1280x720"; d["upscaler_mode"] = "performance"; d["crowd_density"] = "25%"; d["traffic_density"] = "25%"; d["object_detail_distance"] = "0.5"; if (!small) d["texture_detail"] = "1 level down"; }
        if (kind == "sharper") { d["resolution"] = small ? "1600x900" : c.Gb < 11 ? "2560x1440" : "3840x2160"; d["upscaler_mode"] = small ? "quality" : "balanced"; }
        return d;
    }
    static string All(string q)
    {
        return string.Join("; ", "bvh_quality rt_directional_shadows rt_local_shadows texture_quality people_texture_limit people_props_texture_limit shadow_soft_shadows subsurface_scatter_quality hair_gpu_memory_budget local_shadow_quality reflection_quality directional_shadow_quality particle_quality vehicle_texture_limit weapon_texture_limit".Split(' ').Select(k => k + "=" + q));
    }
    /// The mode that suits the card. A GTX card has no ray tracing the game can use, whatever its memory.
    /// AMD's 4 GB cards (RX 6400 to 6550M) and graphics built into a processor reach the PC's memory over few lanes: Performance.
    /// The others by memory, the user's ladder (2026-12-28): RTX 4 to 6 GB Performance Quality, 8 GB Quality, 12 GB and more Ultra Quality;
    /// AMD's 8 to 12 GB Performance Quality, 16 GB Quality, RX 7900 and 9070 Ultra Quality. Cards too slow for their step (such as an
    /// RTX 3050 8 GB or 3060 12 GB) start one lower. AMD's cards trace rays slower.
    public static string Mode(Card c)
    {
        if (c.Asked && !c.RayTracing || c.BuiltIn || c.Gb < (c.Nvidia ? 3.3 : 5.2)) return "performance";
        double speed = Speed(c) * (c.Amd ? 0.75 : 1); if (c.Gb >= 11 && speed >= 3) return "ultra";
        return c.Gb >= (c.Nvidia ? 7.2 : 15) && speed >= 1.5 && !c.Intel ? "high" : "balanced";
    }
    /// What stands against a mode on this card, or null.
    public static string Against(Card c, string mode)
    {
        if (mode != "performance" && c.Asked && !c.RayTracing) return "This card has no ray tracing the game can use, so it is left out in every mode.";
        double needs = mode == "high" ? 7.2 : mode == "ultra" ? 11 : 0; return c.Gb >= needs ? null : App.Name(mode) + " is made for cards with " + (mode == "high" ? "8" : "12") + " GB or more. With " + Math.Round(c.Gb) + " GB expect low frame rates.";
    }

    /// Puts the settings for this card in place. The old ones are kept as a backup.
    public static void Fit(Card c)
    {
        App.Config.Set("potato", "mode", Mode(c)); GameSettings.Restore(); GameSettings.ForgetModes(); int threads = Environment.ProcessorCount;
        // 3072 is tried and tested on 4 GB. From 6 GB on the engine works the size out itself, from the memory that is free.
        App.Config.Set("fast", "stream_budget", c.Gb < 5.2 ? "3072" : "auto");
        App.Config.Set("fast", "LARP_DSTORAGE_WORKERS", Between(threads / 3, 2, 8));
        App.Config.Set("fast", "LARP_PRESENT_QUEUE", c.Nvidia ? "1" : ""); // empty: the engine decides, as this was only measured on NVIDIA cards
        App.Config.Set("potato", "fitted_card", c.Id); App.Config.Save(); App.Log("settings fitted to " + c.Id);
    }
    static string Between(int n, int low, int high) { return Math.Max(low, Math.Min(high, n)).ToString(CultureInfo.InvariantCulture); }
    /// True when Potato's settings were made for another card. What it comes with is made for an RTX card with 4 GB.
    public static bool Moved()
    {
        var c = Best(); if (c == null) return false; string was = App.Get("potato", "fitted_card", "");
        if (was != "") return was != c.Id;
        if (!c.Rtx || Size(c) != "4 GB" || c.Asked && !c.RayTracing) return true;
        App.Put("potato", "fitted_card", c.Id); return false;
    }
    /// The seconds Windows gives the graphics driver before it resets it: 2 unless set otherwise.
    public static int DriverTime() { using (var k = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\GraphicsDrivers")) { var v = k == null ? null : k.GetValue("TdrDelay"); return v is int ? (int)v : 2; } }
    /// The version of AMD's driver as AMD names it (such as 25.11.1), else Windows' number. Null without one.
    public static string AmdDriver()
    {
        try
        {
            using (var all = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}"))
                foreach (var n in all.GetSubKeyNames().Where(x => Regex.IsMatch(x, @"^\d{4}$")))
                    using (var k = all.OpenSubKey(n)) { if (k == null || ((k.GetValue("MatchingDeviceId") as string) ?? "").IndexOf("ven_1002", StringComparison.OrdinalIgnoreCase) < 0) continue; string v = k.GetValue("RadeonSoftwareVersion") as string ?? k.GetValue("DriverVersion") as string; if (!string.IsNullOrEmpty(v)) return v; }
        }
        catch (Exception e) { App.Log("AMD driver: " + e.Message); }
        return null;
    }
    public static string About(Card c)
    {
        string s = c.Gb.ToString("0.0", CultureInfo.InvariantCulture) + " GB of video memory. ";
        if (c.Asked && !c.MeshShaders) return s + "It has no mesh shaders, which the game needs, so the game will probably not run on it.";
        if (c.Asked && !c.RayTracing) return s + "It has no ray tracing the game can use, so it is left out in every mode. Performance suits it best.";
        return s + (c.Gb < 5.2 ? "The game is made for 8 GB or more, so expect low frame rates in busy streets." : c.Gb < 7.2 ? "Enough for the game with careful settings." : "Enough for higher settings.");
    }
}
