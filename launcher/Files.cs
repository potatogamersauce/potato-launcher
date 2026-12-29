using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text.RegularExpressions;

/// The files the game cannot run without, with their sizes. An incomplete copy stops the game at a check of its own, with
/// nothing on the screen that names the file.
static class GameFiles
{
    static readonly string[] All =
    {
        "anim.rpf=4407626384",
        "appdata0.rpf=8880",
        "audio.rpf=28543454672",
        "common.rpf=6642192",
        "data.rpf=481544304",
        "data/ttdb/graphics/ttdb_graphics.ttpf=34411776",
        "data/ttdb/interiors/ttdb_interiors_0_3.ttpf=883202048",
        "data/ttdb/interiors/ttdb_interiors_1_3.ttpf=898113536",
        "data/ttdb/interiors/ttdb_interiors_2_3.ttpf=881431552",
        "data/ttdb/interiors/ttdb_interiors_3_3.ttpf=900875008",
        "data/ttdb/lighting/lighting.ttpf=151531776",
        "data/ttdb/maps/ttdb_maps_0_7.ttpf=1765679616",
        "data/ttdb/maps/ttdb_maps_1_7.ttpf=1746187776",
        "data/ttdb/maps/ttdb_maps_2_7.ttpf=1818806528",
        "data/ttdb/maps/ttdb_maps_3_7.ttpf=1787349760",
        "data/ttdb/maps/ttdb_maps_4_7.ttpf=1791670784",
        "data/ttdb/maps/ttdb_maps_5_7.ttpf=1840029440",
        "data/ttdb/maps/ttdb_maps_6_7.ttpf=1745923072",
        "data/ttdb/maps/ttdb_maps_7_7.ttpf=1755748608",
        "data/ttdb/peds/decorations_0_3.ttpf=494316032",
        "data/ttdb/peds/decorations_1_3.ttpf=510001152",
        "data/ttdb/peds/decorations_2_3.ttpf=491507456",
        "data/ttdb/peds/decorations_3_3.ttpf=497391360",
        "data/ttdb/peds/peds_loose.ttpf=135676160",
        "data/ttdb/peds/ttdb_peds_0_3.ttpf=953116416",
        "data/ttdb/peds/ttdb_peds_1_3.ttpf=965556736",
        "data/ttdb/peds/ttdb_peds_2_3.ttpf=937699072",
        "data/ttdb/peds/ttdb_peds_3_3.ttpf=957291520",
        "data/ttdb/props/octa_imposters.ttpf=983620352",
        "data/ttdb/props/ttdb_props_0_3.ttpf=1304458240",
        "data/ttdb/props/ttdb_props_1_3.ttpf=1256908800",
        "data/ttdb/props/ttdb_props_2_3.ttpf=1239990784",
        "data/ttdb/props/ttdb_props_3_3.ttpf=1328911616",
        "data/ttdb/terrain/ttdb_terrain_0_7.ttpf=2775084288",
        "data/ttdb/terrain/ttdb_terrain_1_7.ttpf=2739444480",
        "data/ttdb/terrain/ttdb_terrain_2_7.ttpf=2780145920",
        "data/ttdb/terrain/ttdb_terrain_3_7.ttpf=2718679808",
        "data/ttdb/terrain/ttdb_terrain_4_7.ttpf=2741339648",
        "data/ttdb/terrain/ttdb_terrain_5_7.ttpf=2674379008",
        "data/ttdb/terrain/ttdb_terrain_6_7.ttpf=2688808960",
        "data/ttdb/terrain/ttdb_terrain_7_7.ttpf=2828296704",
        "data/ttdb/terrain/ttdb_terrain_image_based_0_1.ttpf=1946070528",
        "data/ttdb/terrain/ttdb_terrain_image_based_1_1.ttpf=1890978048",
        "data/ttdb/ui/platform.ttpf=222976",
        "data/ttdb/ui/ttdb_ui.ttpf=845115648",
        "data/ttdb/vehicles/ttdb_vehicles.ttpf=195418624",
        "data/ttdb/vehicles/ttdb_vehicles_loose_0_1.ttpf=838474496",
        "data/ttdb/vehicles/ttdb_vehicles_loose_1_1.ttpf=890206208",
        "data/ttdb/vfx/ttdb_vfx.ttpf=238897664",
        "data/ttdb/weapons/ttdb_weapons.ttpf=1421518080",
        "data/ttdb/weapons/weapon_liveries.ttpf=739758848",
        "levels.rpf=76155065056",
        "movies.rpf=8832481776",
        "navmeshes.rpf=6707512496",
        "pack/core_bvh4/core_bvh4.rpf=8297921520",
        "pack/core_licenses/core_licenses_data.rpf=13536",
        "pack/core_restofworld/core_restofworld.rpf=1295760752",
        "pack/core_restofworld/data/ttdb/peds/ttdb_peds.ttpf=24529408",
        "pack/core_restofworld/data/ttdb/props/ttdb_props.ttpf=35286784",
        "pack/core_restofworld/data/ttdb/textures_loose.ttpf=21081856",
        "pack/core_restofworld/data/ttdb/ui/ttdb_ui.ttpf=4729600",
        "pack/core_restofworld/data/ttdb/vfx/ttdb_vfx.ttpf=3129600",
        "pack/core_restofworld001/core_restofworld001.rpf=791984",
        "pack/core_restofworld001/data/ttdb/ui/ttdb_ui.ttpf=38656",
        "pack/shared_minigame000/data/ttdb/maps/ttdb_maps.ttpf=193522176",
        "pack/shared_minigame000/data/ttdb/terrain/ttdb_terrain_image_based.ttpf=1427712",
        "pack/shared_minigame000/shared_minigame000.rpf=810581008",
        "pack/shared_minigame000_bvh4/shared_minigame000_bvh4.rpf=61987040",
        "pack/story000/data/ttdb/maps/ttdb_maps.ttpf=697378560",
        "pack/story000/data/ttdb/terrain/ttdb_terrain_image_based.ttpf=222333440",
        "pack/story000/data/ttdb/vfx/ttdb_vfx.ttpf=3357184",
        "pack/story000/story000.rpf=20022508672",
        "pack/story000/story000_script.rpf=78023728",
        "pack/story000_bvh4/story000_bvh4.rpf=5632",
        "pack/story000_restofworld/story000_restofworld.rpf=198354992",
        "packs.rpf=4798213264",
        "script.rpf=4358960",
        "shaders.rpf=411695600",
        "textures.rpf=192585024",
    };
    static string At(string f) { return Path.Combine(App.GameDir, f.Substring(0, f.LastIndexOf('=')).Replace('/', '\\')); }
    static string Name(string f) { return f.Substring(0, f.LastIndexOf('=')); }
    /// The files that are not there at all; with sure, only those the game never starts without, so that a start is not refused for the rest.
    public static List<string> Missing(bool sure) { return All.Where(f => !File.Exists(At(f)) && (!sure || f.IndexOf('/') < 0 || f.Contains("ttdb_graphics"))).Select(Name).ToList(); }
    /// The files that are there and smaller than they should be: a copy or download that did not finish. A bigger one can be a mod.
    public static List<string> Short() { return All.Where(f => { var i = new FileInfo(At(f)); return i.Exists && i.Length < long.Parse(f.Substring(f.LastIndexOf('=') + 1)); }).Select(Name).ToList(); }
    /// "a, b and 3 more"
    public static string List(List<string> l, int most = 4) { return string.Join(", ", l.Take(most)) + (l.Count > most ? " and " + (l.Count - most) + " more" : ""); }
}

/// What a code the game ended with means, and what helps, in plain words.
static class Reasons
{
    /// The places in the game where it stops itself, and why.
    static readonly Dictionary<string, string> Known = new Dictionary<string, string>
    {
        { "3e42541", "A texture file in the game folder is missing or damaged. Copy the game again in full, then look at Game files on the System check page." },
        { "2237178", "The file appdata0.rpf in the game folder is missing or renamed. Copy the game again in full." }, { "2237320", "The file appdata0.rpf in the game folder is missing or renamed. Copy the game again in full." },
        { "1ce6e13", "A file in the game folder is damaged. Copy the game again in full, and take out changed game files." }, { "29defb1", "A file in the game folder is damaged. Copy the game again in full, and take out changed game files." },
        { "247af2d", "The game did not accept the picture size. Choose another resolution in Settings, such as 1920x1080." },
        { "4dcbc9d", "The game found no sound device. Connect speakers or headphones and make them the default in Windows." },
        { "2215c35", "The game waited too long for the graphics card or the drive. Close other programs, and keep the game on an SSD." }, { "23cf683", "The game waited too long for the graphics card or the drive. Close other programs, and keep the game on an SSD." },
        { "2279daa", "The game ran out of its memory for streaming. A higher \"Memory for streaming\" in Settings can help." },
    };
    /// For a code and the place it happened in (either may say nothing); null when there is nothing sure to say.
    public static string Of(uint code, string where, string log)
    {
        if (code == 0x4E) return Card(log);
        var gone = code == 0x80000003 || code >= 0xC0000000 ? GameFiles.Missing(false) : new List<string>();
        if (gone.Count > 0) return "The game folder is not complete. Missing: " + GameFiles.List(gone) + ". Copy the game again in full.";
        if (code >= 0x887A0005 && code <= 0x887A0007 || code == 0x887A0020) return Lost();
        if (where != null) { var m = Regex.Match(where, @"([0-9a-fA-F]{6,})\)?$"); string s; if (m.Success && Known.TryGetValue(m.Groups[1].Value.TrimStart('0').ToLowerInvariant(), out s)) return s; }
        return null;
    }
    static IEnumerable<string> Lines(string log)
    {
        using (var f = new FileStream(log, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete)) using (var r = new StreamReader(f))
            for (string l = r.ReadLine(); l != null; l = r.ReadLine()) yield return Regex.Replace(l, @"\x1b\[[0-9;]*m", "");
    }
    /// The engine uses the first card that can do what the game needs. A fast card with an old driver is passed over, and the
    /// graphics built into the processor cannot run the game.
    static string Card(string log)
    {
        string used = null, passed = null;
        try
        {
            foreach (var l in Lines(log).Take(4000))
            {
                var m = Regex.Match(l, "adapter=\"?([^\"=]+?)\"? vendor="); if (!m.Success) continue;
                if (l.Contains("selected high-performance adapter")) used = m.Groups[1].Value; else if (l.Contains("skipping adapter") && passed == null) passed = m.Groups[1].Value;
            }
        }
        catch (IOException) { } catch (UnauthorizedAccessException) { }
        if (passed != null) return "The driver of the " + passed + " is too old for the game, so " + (used == null ? "no card" : "the " + used) + " was used instead. Update the driver of the " + passed + ", then start again.";
        return (used == null ? "The graphics card" : "The " + used) + " lacks functions the game needs (mesh shaders). It needs a GTX 16, RTX, RX 6000 or Arc card or newer. On a laptop with two graphics cards, turn on \"Always use the fast card\" on the System check page and update the driver.";
    }
    static string Lost()
    {
        var c = Hardware.Best(); var live = c != null && c.Nvidia ? Native.ReadCard() : null; int mb = 0; try { mb = c != null && c.Nvidia ? Tools.ShaderMemory() : 0; } catch (Exception e) { App.Log("shader memory: " + e.Message); }
        return "Windows restarted the graphics driver, and the game cannot go on after that. " + Advice(c != null && c.Nvidia, c == null ? 0 : c.Gb, live == null ? null : live.Driver, Hardware.DriverTime(), mb);
    }
    /// What is still open on this PC, the most likely cause first. Only that: a long list of everything helps nobody.
    public static string Advice(bool nvidia, double gb, string driver, int seconds, int shaderMb)
    {
        var l = new List<string>();
        if (nvidia && driver != null && driver.StartsWith("621.")) l.Add("Your NVIDIA driver " + driver + " is the most likely cause: of the PCs that sent reports, about one in three crashed inside a 621 driver, and far fewer with 617. Install 617.42 from NVIDIA's page.");
        if (seconds < 8) l.Add("On the System check page, press \"Give it 10 seconds\" and restart Windows.");
        if (shaderMb > 0 && shaderMb < 1024) l.Add("On the System check page, press \"Set to 1 GB\" for NVIDIA shader memory.");
        l.Add("Turn off overclocking and undervolting of the card.");
        if (gb > 0 && gb < 5.2) l.Add("The card has little memory: close browsers and recorders, or turn on Smart boost.");
        if (l.Count < 4) l.Add("Make the Windows page file larger (40 GB or more; one player reports that this ended it).");
        return string.Join(" ", l.Take(4).Select((x, i) => (i + 1) + ") " + x));
    }
}
