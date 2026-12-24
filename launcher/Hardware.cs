// Potato - what this PC has, and the settings that fit it.
// The 4 GB settings in defaults\settings.ini are the base. Every other card gets those with a few changes, so there is one set to look after.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;

/// One graphics card, whoever made it.
class Card
{
    public string Name = ""; public uint Vendor; public long Memory; public bool MeshShaders, RayTracing, Asked;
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

    static Card best; static bool looked;
    public static void Pretend(string t)
    {
        var p = t.Split(';'); bool rt = p.Length < 4 || p[3] == "1"; looked = true;
        best = new Card { Name = p[0], Vendor = Convert.ToUInt32(p[1], 16), Memory = (long)(double.Parse(p[2], CultureInfo.InvariantCulture) * 1073741824.0), Asked = true, RayTracing = rt, MeshShaders = true };
    }
    /// The card the game should run on: the one with the most memory of its own. Null when Windows shows none.
    public static Card Best() { if (!looked) { looked = true; try { best = Find(); } catch (Exception e) { App.Log("graphics card check: " + e.Message); } } return best; }
    static Card Find()
    {
        var iid = new Guid("770aae78-f26f-4dba-a829-253c83d1b387"); IntPtr factory, use = IntPtr.Zero; if (CreateDXGIFactory1(ref iid, out factory) < 0) return null; Card card = null;
        try
        {
            var next = Call<Enum1>(factory, 12); IntPtr a;
            for (uint i = 0; next(factory, i, out a) >= 0; i++)
            {
                Desc d; bool take = Call<GetDesc1>(a, 10)(a, out d) >= 0 && (d.flags & 2) == 0 && (card == null || (long)d.dedicated > card.Memory); // flag 2: a card made of software
                if (!take) { Marshal.Release(a); continue; }
                if (use != IntPtr.Zero) Marshal.Release(use);
                use = a; card = new Card { Name = d.name.Trim(), Vendor = d.vendor, Memory = (long)d.dedicated };
            }
            if (card != null) Ask(use, card);
        }
        finally { if (use != IntPtr.Zero) Marshal.Release(use); Marshal.Release(factory); }
        return card;
    }
    /// The two things the game needs that older cards lack.
    static void Ask(IntPtr adapter, Card card)
    {
        var iid = new Guid("189819f1-1db6-4b57-be54-1821339b85f7"); IntPtr dev; if (D3D12CreateDevice(adapter, 0xc000, ref iid, out dev) < 0) return;
        try { var q = Call<Feature>(dev, 13); var five = new int[3]; var seven = new int[2]; card.Asked = true; card.RayTracing = q(dev, 27, five, 12) >= 0 && five[2] >= 11; card.MeshShaders = q(dev, 32, seven, 8) >= 0 && seven[0] >= 10; }
        finally { Marshal.Release(dev); }
    }

    // ---- settings for a card -----------------------------------------------------
    public static string Size(Card c) { double g = c.Gb; return g < 3.3 ? "2 GB" : g < 5.2 ? "4 GB" : g < 7.2 ? "6 GB" : g < 11 ? "8 GB" : "12 GB"; }

    /// What differs from the 4 GB settings, by the names in settings.ini.
    public static Dictionary<string, string> Changes(Card c, string mode)
    {
        var d = new Dictionary<string, string>(); Action<string> put = t => { foreach (var x in t.Split(';')) { int i = x.IndexOf('='); d[x.Substring(0, i).Trim()] = x.Substring(i + 1).Trim(); } };
        const string small = "upscaler_mode=performance; crowd_density=25%; traffic_density=25%; decal_quality=low; deepsurface_quality=low";
        // DLSS needs an RTX card. XeSS runs best on Intel's own cards and FSR runs on all of them.
        d["upscaler"] = c.Rtx ? "dlss" : c.Intel ? "xess" : "fsr"; if (!c.Nvidia) d["reflex"] = "off";
        // Each mode is made for a group of cards. Performance also runs on big cards, which then get sharper textures.
        if (mode == "performance") { if (c.Gb < 3.3) put(small); else if (c.Gb > 7.2) put("texture_detail=full; crowd_density=75%; traffic_density=65%"); else if (c.Gb > 5.2) put("texture_detail=1 level down"); return d; }
        switch (mode == "high" ? "6 GB" : mode == "ultra" ? c.Gb < 11 ? "8 GB" : "12 GB" : "")
        {
            case "6 GB": put("resolution=1920x1080; upscaler_mode=balanced; texture_detail=1 level down; crowd_density=50%; traffic_density=50%; vehicle_hd_count=2"); break;
            case "8 GB": put("resolution=1920x1080; upscaler_mode=quality; texture_detail=full; crowd_density=75%; traffic_density=65%; object_detail_distance=0.75; grass_lod=0.75; vehicle_hd_count=3; " + All("medium")); break;
            case "12 GB": put("resolution=2560x1440; upscaler_mode=quality; texture_detail=full; crowd_density=100%; traffic_density=100%; object_detail_distance=1; grass_lod=1; vehicle_hd_count=4; rt_dynamic_shadows=on; rt_lod_light_shadows=on; decal_quality=high; " + All("high")); break;
        }
        return d;
    }
    /// What a preset changes on top of the settings for the card.
    public static Dictionary<string, string> Preset(Card c, string kind)
    {
        var d = new Dictionary<string, string>(); bool small = c.Gb < 5.2;
        if (kind == "faster") { d["upscaler_mode"] = "performance"; d["crowd_density"] = "25%"; d["traffic_density"] = "25%"; d["object_detail_distance"] = "0.5"; if (!small) d["texture_detail"] = "1 level down"; }
        if (kind == "sharper") { d["resolution"] = small ? "1664x936" : c.Gb < 11 ? "2560x1440" : "3840x2160"; d["upscaler_mode"] = small ? "quality" : "balanced"; }
        return d;
    }
    static string All(string q)
    {
        return string.Join("; ", "bvh_quality rt_directional_shadows rt_local_shadows texture_quality people_texture_limit people_props_texture_limit shadow_soft_shadows subsurface_scatter_quality hair_gpu_memory_budget local_shadow_quality reflection_quality volumetrics_quality directional_shadow_quality particle_quality vehicle_texture_limit weapon_texture_limit".Split(' ').Select(k => k + "=" + q));
    }
    /// The mode that suits the card. A GTX card has no ray tracing the game can use, whatever its memory.
    public static string Mode(Card c) { return c.Asked && !c.RayTracing || c.Gb < 3.3 ? "performance" : c.Gb < 5.2 ? "balanced" : c.Gb < 7.2 ? "high" : "ultra"; }
    /// What stands against a mode on this card, or null.
    public static string Against(Card c, string mode)
    {
        if (mode != "performance" && c.Asked && !c.RayTracing) return "This card has no ray tracing the game can use, so it is left out in every mode.";
        double needs = mode == "high" ? 5.2 : mode == "ultra" ? 7.2 : 0; return c.Gb >= needs ? null : App.Name(mode) + " is made for cards with " + (mode == "high" ? "6" : "8") + " GB or more. With " + Math.Round(c.Gb) + " GB expect low frame rates.";
    }

    /// Puts the settings for this card in place. The old ones are kept as a backup.
    public static void Fit(Card c)
    {
        App.Config.Set("potato", "mode", Mode(c)); GameSettings.Restore(); int threads = Environment.ProcessorCount;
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
    public static string About(Card c)
    {
        string s = c.Gb.ToString("0.0", CultureInfo.InvariantCulture) + " GB of video memory. ";
        if (c.Asked && !c.MeshShaders) return s + "It has no mesh shaders, which the game needs, so the game will probably not run on it.";
        if (c.Asked && !c.RayTracing) return s + "It has no ray tracing the game can use, so Performance is the mode for it.";
        return s + (c.Gb < 5.2 ? "The game is made for 8 GB or more, so expect low frame rates in busy streets." : c.Gb < 7.2 ? "Enough for the game with careful settings." : "Enough for higher settings.");
    }
}
