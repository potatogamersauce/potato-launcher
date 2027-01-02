// Potato - settings, saves, sessions and starting the game.
// Potato does not change the game files. It sets the options of its engine programs, prepares shaders and starts the game.
using System;
using System.Collections;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Text.RegularExpressions;
using System.Threading;
using System.Web.Script.Serialization;

static class App
{
    public const string TitleId = "7952987A";
    public static string Root, Version = "6.0.1";
    public static IniFile Config;      // potato.ini
    public static bool Quiet;

    public static string Full(string p) { return Path.GetFullPath(Path.IsPathRooted(p) ? p : Path.Combine(Root, p)); }
    public static string Get(string s, string k, string or) { var v = Config.Get(s, k); return v ?? or; }
    public static void Put(string s, string k, string v) { Config.Set(s, k, v); Config.Save(); }

    /// The five modes. They share one engine; what differs is ray tracing and the settings that go with a card. "fastest" is shown as Ultra Performance.
    public static readonly string[] Modes = { "fastest", "performance", "balanced", "high", "ultra" };
    public static string Mode { get { var m = Get("potato", "mode", "balanced").ToLowerInvariant(); return Modes.Contains(m) ? m : "balanced"; } }
    /// The modes share one store of shaders. Those for light and shadow differ by ray tracing, so there are two sets to prepare.
    public static string[] Stores { get { return NoRays("balanced") ? new[] { "fastest" } : NoRays(Mode) ? new[] { "balanced", "fastest" } : new[] { "balanced" }; } }
    public static string Store(string mode) { return NoRays(mode) ? "fastest" : "balanced"; }
    /// auto: Ultra Performance has no ray tracing. on: Performance has none either. off: every mode has it where the card can do it.
    public static string SoftwareRt { get { string v = Get("game", "SoftwareRTMode", "auto").Trim().ToLowerInvariant(); return v == "on" || v == "off" ? v : "auto"; } }
    /// Whether every ray misses in this mode: always on a card that cannot trace rays and always in Ultra Performance
    /// (unless SoftwareRTMode=off). Performance, Balanced, Quality, and Ultra Quality keep Hardware RT ON for all
    /// RT-capable GPUs (including RTX 3050 Laptop 4 GB), unless the user sets SoftwareRTMode=on.
    public static bool NoRays(string mode)
    {
        var c = Hardware.Best();
        if (c != null && c.Asked && !c.RayTracing) return true;
        if (mode == "fastest") return SoftwareRt != "off" || c == null || !c.Asked;
        return mode == "performance" && SoftwareRt == "on";
    }
    /// From 5.0.9 on there are five modes. Performance without ray tracing became Ultra Performance, and Performance Quality is called
    /// Balanced. Nobody's settings change: the files the modes kept only get their new names.
    static void FiveModes(string m)
    {
        var c = Hardware.Best(); bool none = c == null || c.Asked && !c.RayTracing || SoftwareRt == "on";
        Action<string, string> move = (from, to) => { string a = Path.Combine(GameSettings.SetsDir, "Mode " + from + ".ini"), b = Path.Combine(GameSettings.SetsDir, "Mode " + to + ".ini"); if (File.Exists(a) && !File.Exists(b)) File.Move(a, b); };
        if (Config.Path == null || !Quiet) { move("Performance Quality", "Balanced"); if (none) move("Performance", "Ultra Performance"); }
        if (none && m == "performance") Config.Set("potato", "mode", "fastest");
        if (SoftwareRt == "on") Config.Set("game", "SoftwareRTMode", "auto");
        Config.Set("potato", "modes", "5"); Config.Save();
    }
    /// Before version 5 the modes were quality, speed and stable.
    public static void Upgrade()
    {
        // Up to 5.0.4 every potato.ini came with the pad's triggers switched off. Once only: who switches them off later keeps that.
        if (Get("potato", "pad_features", "") != "1") { if (Get("fast", "LARP_DUALSENSE", "") == "0") Config.Set("fast", "LARP_DUALSENSE", "auto"); Config.Set("potato", "pad_features", "1"); Config.Save(); }
        string m = Get("potato", "mode", "");
        // Up to 5.0.4 Performance had no ray tracing on any card. Who plays in it keeps that.
        if (Config.Get("game", "SoftwareRTMode") == null) { Config.Set("game", "SoftwareRTMode", m == "performance" ? "on" : "auto"); Config.Save(); }
        if (Get("potato", "modes", "") == "4" && Modes.Contains(m)) { FiveModes(m); return; }
        if (Modes.Contains(m) && Get("potato", "modes", "") == "5") return;
        Config.Set("potato", "mode", m == "speed" || m == "performance" ? "fastest" : Modes.Contains(m) ? m : "balanced"); if (SoftwareRt == "on") Config.Set("game", "SoftwareRTMode", "auto"); Config.Set("potato", "modes", "5");
        foreach (var k in new[] { "overlay", "pad_shortcut" }) Config.Set("potato", k, null);
        foreach (var s in new[] { "speed", "stable" }) foreach (var kv in Config.Items(s)) Config.Set(s, kv.Key, null);
        Config.Save();
    }
    public static string GameDir { get { return Full(Get("potato", "game_folder", @"..\Game")); } }
    /// A folder as the launcher shows it: a part that names the game reads "...", so a picture of the window never does.
    public static string Shown(string path) { return System.Text.RegularExpressions.Regex.Replace(path ?? "", @"[^\\/]*(grand\s*theft|\bgta)[^\\/]*", "...", System.Text.RegularExpressions.RegexOptions.IgnoreCase); }
    public static string GameExe { get { return Path.Combine(GameDir, "game_scarlett_master.exe"); } }
    public static string DataDir { get { return Full(Get("potato", "data_folder", "data")); } }
    public static string TitleDir { get { return Path.Combine(DataDir, TitleId); } }
    public static string SavesDir { get { return Path.Combine(TitleDir, "saves"); } }
    public static string CacheDir(string mode) { return Path.Combine(Full(Get("potato", "cache_folder", "cache")), "quality"); }
    /// Engine backend toggle: "classic" (Classic 6.0) or "native" (Potato Native 6.0).
    public static string Engine { get { var e = Get("potato", "engine", "classic").Trim().ToLowerInvariant(); return e == "native" ? "native" : "classic"; } }
    public static bool NativeMode { get { return Engine == "native"; } }
    public static string NativeTrial; // another folder beside it, for one run
    public static string NativeDir { get { return Path.Combine(Root, "engines", NativeTrial ?? "native"); } }
    public static string NativeExe { get { return Path.Combine(NativeDir, "potato-native.exe"); } }
    public static string NativeDll { get { return Path.Combine(NativeDir, "potato_native.dll"); } }
    public static string NativePackExe { get { return Path.Combine(NativeDir, "potato-pack.exe"); } }
    public static string NativePack { get { return Path.Combine(NativeDir, "render.pack"); } }
    public static bool NativeReady { get { return File.Exists(NativeExe) && File.Exists(NativeDll); } }
    public static string EngineDir(string mode) { return Path.Combine(Root, "engines", "fast"); }
    /// A folder in engines\fast with another build of the engine, for one start with --engine=folder.
    public static string Trial;
    public static string RunDir(string mode) { return NativeMode && Trial == null ? NativeDir : Trial != null ? Path.Combine(EngineDir(mode), Trial) : EngineDir(mode); }
    /// The NVIDIA driver keeps its shader memory setting under this name.
    public const string Program = "larp.exe";
    public static string EngineExe(string mode) { return NativeMode && Trial == null ? NativeExe : Path.Combine(RunDir(mode), Program); }
    /// Extra content of the game, by its number in the store. The game only shows it when it is listed at the start.
    public static readonly KeyValuePair<string, string>[] AddOns = { new KeyValuePair<string, string>("ultimate_edition", "9PN4LLBR8RCH"), new KeyValuePair<string, string>("vice_city_pack", "9PLVSSH8849X") };
    public static string ShaderDir(string mode) { return Path.Combine(RunDir(mode), NoRays(mode) ? "shader-replace-no-rays" : "shader-replace"); }
    public static string KeysFile(string mode) { return Path.Combine(Root, "controls.ini"); }
    /// Player-selected console profile: "series-s", "series-x", "ps5", or "ps5-pro".
    public static string ConsoleProfile { get { var p = Get("game", "console", "series-s").Trim().ToLowerInvariant(); return p == "series-x" || p == "ps5" || p == "ps5-pro" ? p : "series-s"; } }
    /// Engine `--console` target (`series-s` or `series-x`; `ps5`/`ps5-pro` run on the `series-x` memory/shader tier with console profile overrides).
    public static string Console { get { return ConsoleProfile == "series-s" ? "series-s" : "series-x"; } }
    public static string LogsDir { get { return Path.Combine(Root, "logs"); } }
    public static string Name(string mode) { return mode == "fastest" ? "Ultra Performance" : mode == "high" ? "Quality" : mode == "ultra" ? "Ultra Quality" : char.ToUpperInvariant(mode[0]) + mode.Substring(1); }

    public static void Log(string text)
    {
        try { Directory.CreateDirectory(LogsDir); File.AppendAllText(Path.Combine(LogsDir, "potato.log"), DateTime.Now.ToString("s") + " " + text.Replace("\r", "").Replace("\n", " ") + "\r\n"); } catch { }
    }
    public static Stream Resource(string name) { return Assembly.GetExecutingAssembly().GetManifestResourceStream(name); }
    /// What an engine program on this PC is doing, whichever launcher started it: "game", "shaders" or null.
    public static string Busy()
    {
        try
        {
            string found = null;
            using (var q = new System.Management.ManagementObjectSearcher("SELECT CommandLine FROM Win32_Process WHERE CommandLine LIKE '%game_scarlett_master.exe%' OR CommandLine LIKE '% precompile %' OR CommandLine LIKE '%prepare-shaders%'")) using (var all = q.Get())
                foreach (System.Management.ManagementObject o in all) using (o) { string c = o["CommandLine"] as string; if (c == null) continue; if (Regex.IsMatch(c, @"\s(prepare-shaders|precompile)\b")) found = found ?? "shaders"; else if (Regex.IsMatch(c, @"\srun\s.*--execute\b")) found = "game"; }
            return found;
        }
        catch { return Process.GetProcessesByName(Path.GetFileNameWithoutExtension(Program)).Length > 0 ? "game" : null; }
    }
}

/// An ini file that keeps its comments and order when it is saved.
class IniFile
{
    class Line { public string Section, Key, Value, Raw; }
    readonly List<Line> lines = new List<Line>();
    public string Path;

    public static IniFile Load(string path, bool strict)
    {
        var f = new IniFile { Path = path }; string section = "";
        if (!File.Exists(path)) return f;
        foreach (var raw in File.ReadAllLines(path))
        {
            string t = raw.Trim(); var l = new Line { Section = section, Raw = raw };
            if (t.StartsWith("[") && t.EndsWith("]")) { section = l.Section = t.Substring(1, t.Length - 2).Trim(); }
            else if (t != "" && t[0] != ';' && t[0] != '#')
            {
                int eq = t.IndexOf('=');
                if (eq < 1) { if (strict) throw new FormatException(System.IO.Path.GetFileName(path) + " has a line Potato cannot read:\n" + t); }
                else { l.Key = t.Substring(0, eq).Trim(); l.Value = t.Substring(eq + 1).Trim(); }
            }
            f.lines.Add(l);
        }
        return f;
    }
    static bool Eq(string a, string b) { return string.Equals(a, b, StringComparison.OrdinalIgnoreCase); }
    Line Find(string s, string k) { return lines.LastOrDefault(l => l.Key != null && Eq(l.Key, k) && (s == null || Eq(l.Section, s))); }
    /// Section null looks in the whole file.
    public string Get(string s, string k) { var l = Find(s, k); return l == null ? null : l.Value; }
    public IEnumerable<KeyValuePair<string, string>> Items(string s) { return lines.Where(l => l.Key != null && (s == null || Eq(l.Section, s))).Select(l => new KeyValuePair<string, string>(l.Key, l.Value)).ToList(); }
    /// Value null removes the line. A key that exists elsewhere is changed where it is when anySection is set.
    public void Set(string s, string k, string v, bool anySection = false)
    {
        var l = Find(anySection ? null : s, k);
        // The last one counts. Older copies go, or they would come back once that one is removed.
        lines.RemoveAll(x => x != l && x.Key != null && Eq(x.Key, k) && (anySection || Eq(x.Section, s)));
        if (v == null) { if (l != null) lines.Remove(l); return; }
        if (l != null) { l.Value = v; l.Raw = l.Key + " = " + v; return; }
        var n = new Line { Section = s, Key = k, Value = v, Raw = k + " = " + v };
        int at = lines.FindLastIndex(x => Eq(x.Section, s) && (x.Key != null || x.Raw.Trim().StartsWith("[")));
        if (at < 0 && s != "")
        {
            if (lines.Count > 0 && lines[lines.Count - 1].Raw.Trim() != "") lines.Add(new Line { Section = lines[lines.Count - 1].Section, Raw = "" });
            lines.Add(new Line { Section = s, Raw = "[" + s + "]" }); at = lines.Count - 1;
        }
        lines.Insert(at + 1, n);
    }
    public void Save()
    {
        Directory.CreateDirectory(System.IO.Path.GetDirectoryName(Path));
        string part = Path + ".part";
        File.WriteAllLines(part, lines.Select(l => l.Raw), new UTF8Encoding(false));
        if (File.Exists(Path)) File.Replace(part, Path, null); else File.Move(part, Path);
    }
}

/// d: the game's own value (read on a Series S). w: when a change in the F10 menu counts, 1 at once, 2 at the next start, 0 not in that menu.
class Names { public string k, e, n, d; public string[] c; public bool r; public int s, w; }

/// One setting of the engine.
class Setting
{
    public string Label, Help, Group, Section, Store, Engine; public int Place;
    public Dictionary<string, string> Texts; // how a value is shown, when that differs from the value
    public Names A;
    public string[] Choices;
    /// What each engine takes, from the engines' own source (engine-settings.json, made by parity.py). An engine that is not in it does not have the setting.
    public Dictionary<string, string[]> Takes = new Dictionary<string, string[]>();
    public bool Works { get { return Takes.Count == 0 || Takes.ContainsKey(App.Engine); } }
    /// The choices the chosen engine accepts.
    public string[] Offered { get { string[] t; if (!Takes.TryGetValue(App.Engine, out t) || A.k == "resolution") return Choices; var l = Choices.Where(c => t.Contains(c, StringComparer.OrdinalIgnoreCase)).ToArray(); return l.Length == 0 ? Choices : l; } }
    public bool MatchesEngine { get { return string.IsNullOrEmpty(Engine) || string.Equals(Engine, App.Engine, StringComparison.OrdinalIgnoreCase); } }
    public string Id { get { return A.k; } }
    public bool NeedsRestart { get { return Store != null || A.r || Note != ""; } }
    public string Note { get { return A.n; } }
}

static class Catalog
{
    public static List<Setting> All = new List<Setting>();
    public static Dictionary<string, string[]> Options = new Dictionary<string, string[]>();
    /// The pages of the settings, each in sections. Often has the ones most players look for, which stand on their own page as well.
    public const string Often = "Most used";
    static readonly string[] pages = {
        "Screen|Window|display_mode resolution stretch scaling_mode larp_no_tearing sync_interval frame_rate menu_fps_cap high_res_timer desired_fps",
        "Screen|Brightness and color|gamma exposure color_temperature shadow_lift dark_edges yellow_filter",
        "Screen|HDR|hdr hdr_peak_brightness hdr_paper_white hdr_ui_nits hdr_brightness hdr_black_level",
        "Screen|Game interface|language hud_placement hud_scale larp_ui_half map_msaa",
        "Upscaling and frames|Upscaler|upscaler upscaler_mode upscaler_sharpening upscaler_sharpener sharpen_intensity despeckle sharpen_moving larp_dlss_preset fsr4_int8 ray_reconstruction rr_preset taa",
        "Upscaling and frames|Frame generation|frame_generation frame_generator mvfg_async mvfg_hudless ngx_fg_hudless_self fg_turn_reset xefg_frame_time larp_anr fg_even fg_even_ticks xess_fg_interface fg_backend mfg_unlocker",
        "Upscaling and frames|Neural Rendering & Warp|neural_rendering neural_rendering_scale nr_preset nr_intensity nr_passes nr_color_tone frame_warp frame_warp_reach",
        "Upscaling and frames|Button delay|reflex reflex_with_xess",
        "Upscaling and frames|Extras|larp_optiscaler nvapi_cvv",
        "World|People and traffic|crowd_density traffic_density cutscene_full vehicle_hd_count vehicle_lod_bias damage_models_enabled",
        "World|What you see far away|object_detail_distance grass_lod small_cull_threshold imposter_quality",
        "World|Trees, ground and weather|tree_quality tree_tessellation_enabled tessellation weather",
        "World|Water and rain|rain_fix water_quality water_reflection_res_x water_reflection_res_y water_reflection_ssr water_simulation_quality water_surface_wave_sim_quality water_tessellation_quality water_lighting_quality",
        "Textures|Sharpness|texture_detail sharper_textures mip_bias larp_force_af texture_quality texture_level_bias pom_quality decal_quality decoration_texture_shift",
        "Textures|Graphics memory|larp_tier_a_tune larp_extreme_tune vram_reserve memory_governor compact_backoff kept_mips_mb dstorage_lift larp_dstorage_cache_gb texture_streaming_quality texture_upgrades_a_frame hair_gpu_memory_budget",
        "Textures|Limits|people_texture_limit people_props_texture_limit vehicle_texture_limit weapon_texture_limit",
        "Textures|Texture distance|texture_distance_all texture_distance_high_mat texture_distance_medium_mat texture_distance_low_mat texture_distance_buildings texture_distance_objects texture_distance_hd_models texture_distance_lone_hd texture_distance_distant texture_distance_far_1 texture_distance_far_2 texture_distance_far_3 texture_distance_far_4",
        "Light and shadows|Light|lighting_quality global_illumination_quality reflection_quality mirror_quality room_light alpha_transmission ssro_sample_count timecycle_quality",
        "Light and shadows|Shadows|directional_shadow_quality local_shadow_quality directional_screen_space_shadow_quality shadow_soft_shadows shadow_long_shadows shadow_grass_shadows shadow_particle_shadows shadow_alpha_shadow_quality shadow_alpha_tinted_shadows world_height_shadow_quality sun_tile_pack sun_tile_lean twins_rest",
        "Light and shadows|Ray tracing|ray_tracing software_rt path_tracing standalone_rtao full_reflections distant_rt_shadows bvh_quality rt_directional_shadows rt_local_shadows rt_lod_light_shadows rt_dynamic_shadows",
        "Light and shadows|Fog and light beams|volumetrics_quality volumetrics_lighting_quality volumetrics_raymarch_resolution_unclamped fog_cap fog_replace",
        "Effects|Far away|distance_blur distance_haze",
        "Effects|Blur|depth_of_field motion_blur motion_blur_limit motion_blur_scale",
        "Effects|Picture filter|color_filter color_filter_strength filter_vibrance filter_contrast filter_sharpen",
        "Effects|Camera lens|light_glow lens_flares heat_haze lens_flares_screen_res_div_exponent vignette film_grain chromatic_aberration",
        "Effects|Camera|first_person first_person_fov fov_on_foot fov_in_vehicle third_person_fov",
        "Controls|Input|controls prompts larp_aim_assist larp_lmb_melee",
        "Controls|PlayStation controller|larp_dualsense ds_triggers ds_trigger_strength ds_haptics haptics_gain ds_speaker ds_lightbar",
        "Performance panel|Panel|perf_overlay panel_scale panel_corner panel_opacity panel_color panel_small_detail perf_alerts advisor achievements",
        "Fine tuning|Detail|graphics_quality_preset particle_quality subsurface_scatter_quality deepsurface_quality fur_display_quality hair_simulation_quality",
        "Fine tuning|Memory and CPU|pso_lru pso_first_bind_lock pso_create_in_turn defer_depth_twins twin_narrow_sync pre_rt_build_narrow card_awake memory_settle core_policy",
        "Fine tuning|Audio|audio_lock audio_buffer_ms",
        "Fine tuning|Graphics card|async_compute_enabled transfer_queues_enabled vrs_enabled" };
    static readonly string[] often = "display_mode resolution upscaler upscaler_mode frame_generation frame_generator distance_blur distance_haze texture_detail crowd_density traffic_density object_detail_distance motion_blur light_glow gamma hud_scale larp_aim_assist perf_overlay".Split(' ');
    public static readonly string[] Groups = new[] { Often }.Concat(pages.Select(p => p.Split('|')[0]).Distinct()).ToArray();
    /// The settings of a page in their order, filtered to the currently active engine.
    public static IEnumerable<Setting> Page(string group) { return (group == Often ? often.Select(k => All.First(s => s.Id == k)) : All.Where(s => s.Group == group).OrderBy(s => s.Place)).Where(s => s.MatchesEngine); }
    /// Puts each setting where the table has it. One the table does not name comes last, so none is lost.
    static void Arrange()
    {
        int n = 0; foreach (var p in pages) { var x = p.Split('|'); foreach (var k in x[2].Split(' ')) { var s = All.FirstOrDefault(i => i.Id == k); if (s == null) { App.Log("settings: no " + k); continue; } s.Group = x[0]; s.Section = x[1]; s.Place = ++n; } }
        foreach (var s in All.Where(i => i.Place == 0)) { App.Log("settings: no place for " + s.Id); s.Group = "Fine tuning"; s.Section = "More"; s.Place = ++n; }
    }

    public static void Load()
    {
        string text; using (var r = new StreamReader(App.Resource("catalog.json"), Encoding.UTF8)) text = r.ReadToEnd();
        var js = new JavaScriptSerializer { MaxJsonLength = int.MaxValue };
        var root = (Dictionary<string, object>)js.DeserializeObject(text);
        foreach (Dictionary<string, object> d in (object[])root["settings"])
        {
            var s = new Setting { Label = (string)d["label"], Help = (string)d["help"], Group = (string)d["group"], Store = d.ContainsKey("store") ? (string)d["store"] : null, Engine = d.ContainsKey("engine") ? (string)d["engine"] : "", A = Read(d, "a") }; object t; if (d.TryGetValue("t", out t)) s.Texts = ((Dictionary<string, object>)t).ToDictionary(x => x.Key, x => (string)x.Value);
            s.Choices = s.A.c.Distinct(StringComparer.OrdinalIgnoreCase).ToArray();
            All.Add(s);
        }
        string facts; using (var r = new StreamReader(App.Resource("engine-settings.json"), Encoding.UTF8)) facts = r.ReadToEnd();
        var by = (Dictionary<string, object>)js.DeserializeObject(facts); foreach (var s in All) { object f; if (by.TryGetValue(s.Id, out f)) foreach (var kv in (Dictionary<string, object>)f) s.Takes[kv.Key] = ((object[])kv.Value).Cast<string>().ToArray(); }
        Arrange();
        foreach (var kv in (Dictionary<string, object>)root["options"]) Options[kv.Key] = ((object[])kv.Value).Cast<string>().ToArray();
    }
    static Names Read(Dictionary<string, object> d, string engine)
    {
        object o; if (!d.TryGetValue(engine, out o) || o == null) return null;
        var x = (Dictionary<string, object>)o;
        return new Names { k = (string)x["k"], e = (string)x["e"] ?? "", n = (string)x["n"] ?? "", r = (bool)x["r"], s = (int)x["s"], c = ((object[])x["c"]).Cast<string>().ToArray() };
    }
}

/// The in-game settings: settings.ini for most, menu_style.ini for start options that the in-game menu changes too, and
/// potato.ini for the few that only work as start options.
static class GameSettings
{
    static readonly string[] sections = { "picture", "untested", "controller" };
    static IniFile file, defaults, menu, menuDefaults;
    static readonly Dictionary<Setting, string> pending = new Dictionary<Setting, string>();
    public static int Pending { get { return pending.Count; } }
    public static string FilePath { get { return Path.Combine(App.TitleDir, "settings.ini"); } }
    public static string SetsDir { get { return Path.Combine(App.Root, "sets"); } } // saved settings and automatic backups
    static string MenuPath { get { return Path.Combine(App.TitleDir, "menu_style.ini"); } }
    static string MenuDefaults { get { return Path.Combine(App.Root, "defaults", "menu_style.ini"); } }
    public static string DefaultPath { get { return Path.Combine(App.Root, "defaults", "settings.ini"); } }

    public static void Load()
    {
        // A new data folder starts with the settings for this card; settings that exist are never replaced.
        bool fresh = false; if (!File.Exists(FilePath) && File.Exists(DefaultPath)) { Directory.CreateDirectory(App.TitleDir); File.Copy(DefaultPath, FilePath); fresh = true; }
        if (!File.Exists(MenuPath) && File.Exists(MenuDefaults)) { Directory.CreateDirectory(App.TitleDir); File.Copy(MenuDefaults, MenuPath); }
        ClearFog(); MorePeople(); LightEdges(); FinerPicture(); FasterTextures(); menu = IniFile.Load(MenuPath, false); menuDefaults = IniFile.Load(MenuDefaults, false);
        file = IniFile.Load(FilePath, false); defaults = IniFile.Load(DefaultPath, false); var c = Hardware.Best(); if (c == null) return;
        Change(defaults, Hardware.Changes(c, App.Mode)); Change(defaults, Hardware.ConsoleProfileChanges(c, App.ConsoleProfile));
        if (fresh) { Change(file, Hardware.Changes(c, App.Mode)); Change(file, Hardware.ConsoleProfileChanges(c, App.ConsoleProfile)); file.Save(); }
    }
    /// Up to 5.0.4 Potato set the quality of fog and light beams itself, which made the beams of coloured lamps blurred and speckled.
    /// Once, the value it had put in is taken out, so the game uses its own; any other is the player's choice and stays.
    static void ClearFog()
    {
        if (App.Quiet || App.Get("potato", "fog_own", "") == "1") return;
        Action<string, string> clear = (f, mode) =>
        {
            if (!File.Exists(f)) return; var i = IniFile.Load(f, false); string v = i.Get(null, "volumetrics_quality");
            if (v == "low" || v == "medium" && (mode == "high" || mode == "ultra") || v == "high" && mode == "ultra") { i.Set(sections[1], "volumetrics_quality", null, true); i.Save(); }
        };
        clear(FilePath, App.Mode); foreach (var m in App.Modes) clear(ModeFile(m), m);
        App.Put("potato", "fog_own", "1");
    }
    /// Once, from 5.0.7 on: more texture steps a frame. The 20 of before are 1,200 a second at 60 frames and only 300 at 15, so
    /// what lies ahead stayed flat for long. 80 at 15 frames is what 20 are at 60.
    static void FasterTextures()
    {
        if (App.Quiet) return;
        // 6.0.0 wrote 32 and 60 here, which neither engine takes.
        Action<string> valid = f => { if (!File.Exists(f)) return; var i = IniFile.Load(f, false); string v = i.Get(null, "texture_upgrades_a_frame"); if (v != "32" && v != "60") return; i.Set(sections[1], "texture_upgrades_a_frame", v == "32" ? "40" : "80", true); i.Save(); };
        valid(FilePath); foreach (var m in App.Modes) valid(ModeFile(m));
        if (App.Get("potato", "textures_own", "") == "1") return;
        Action<string, string> more = (f, mode) =>
        {
            if (!File.Exists(f)) return; var i = IniFile.Load(f, false);
            if (i.Get(null, "texture_upgrades_a_frame") == "20") { i.Set(sections[1], "texture_upgrades_a_frame", mode == "high" || mode == "ultra" ? "40" : "80", true); i.Save(); }
        };
        more(FilePath, App.Mode); foreach (var m in App.Modes) more(ModeFile(m), m);
        App.Put("potato", "textures_own", "1");
    }
    /// Once, from 5.0.7 on: no darkened edges in Performance and on cards without ray tracing. On, chosen by the player, stays.
    static void LightEdges()
    {
        if (App.Quiet || App.Get("potato", "edges_own", "") == "1") return; var c = Hardware.Best(); if (c == null || !c.Asked) return;
        Action<string, string> clear = (f, mode) =>
        {
            if (!Hardware.DarkEdges(c, mode) || !File.Exists(f)) return; var i = IniFile.Load(f, false); string v = i.Get(null, "vignette");
            if (v == null || v == "" || v == "default") { i.Set(sections[1], "vignette", "off", true); i.Save(); }
        };
        clear(FilePath, App.Mode); foreach (var m in App.Modes) clear(ModeFile(m), m);
        App.Put("potato", "edges_own", "1");
    }
    /// Once, from 5.0.7 on: Performance Quality on an RTX card with 4 GB gets its finer picture (Hardware.Changes), but only where the
    /// whole picture is still as 5.0.6 set it. One value of the player's own in it, and all of it stays.
    static void FinerPicture()
    {
        if (App.Quiet || App.Get("potato", "picture_own", "") == "1") return; var c = Hardware.Best(); if (c == null || !c.Asked) return;
        if (c.Rtx && c.Gb > 3.3 && c.Gb <= 5.2)
        {
            string f = App.Mode == "balanced" ? FilePath : ModeFile("balanced");
            if (File.Exists(f))
            {
                var i = IniFile.Load(f, false); Func<string, string, bool> old = (k, v) => i.Get(null, k) == v;
                if (old("resolution", "1280x720") && old("upscaler", "dlss") && old("upscaler_mode", "quality") && old("upscaler_sharpening", "0.6") && old("texture_detail", "2 levels down"))
                {
                    i.Set(sections[1], "upscaler_mode", "ultra quality", true); i.Set(sections[1], "upscaler_sharpening", "0.2", true); i.Set(sections[1], "texture_detail", "1 level down", true);
                    foreach (var k in new[] { "depth_of_field", "motion_blur", "chromatic_aberration", "film_grain" }) if (old(k, "off")) i.Set(sections[1], k, "default", true);
                    i.Save();
                }
            }
        }
        App.Put("potato", "picture_own", "1");
    }
    /// Until 5.0.4 the launcher had put in 40 % people and cars (50 to 75 % in Quality and Ultra Quality), which left streets empty.
    /// Once, that value becomes the new one of the mode; any other is the player's choice and stays.
    static void MorePeople()
    {
        if (App.Quiet || App.Get("potato", "people_own", "") == "1") return;
        Action<string, string> more = (f, mode) =>
        {
            if (!File.Exists(f)) return; var i = IniFile.Load(f, false); bool changed = false;
            string now = mode == "performance" || mode == "fastest" ? "50%" : mode == "high" ? "75%" : mode == "ultra" ? "85%" : "65%";
            foreach (var k in new[] { "crowd_density", "traffic_density" })
            {
                string v = i.Get(null, k);
                if (v == "40%" || mode == "high" && v == "50%" || mode == "ultra" && (v == "50%" || v == "65%" || v == "75%")) { i.Set(sections[1], k, now, true); changed = true; }
            }
            if (changed) i.Save();
        };
        more(FilePath, App.Mode); foreach (var m in App.Modes) more(ModeFile(m), m);
        App.Put("potato", "people_own", "1");
    }
    static string From(IniFile f, Setting s) { return f.Get(null, s.A.k); }
    public static string Get(Setting s)
    {
        string p; if (pending.TryGetValue(s, out p)) return p;
        if (s.Store == "menu") return menu.Get(null, s.A.k);
        if (s.Store == "env") return App.Config.Get("fast", s.A.e);
        if (s.Store == "game") return App.Config.Get("game", s.A.e);
        return From(file, s);
    }
    /// How many pictures are shown for each one the game draws.
    public static int Times { get { int n; string v = file.Get(null, "frame_generation"); return v != null && int.TryParse(v.TrimEnd('x'), out n) ? Math.Max(1, n) : 1; } }
    public static string Default(Setting s) { return s.Store == "menu" ? menuDefaults.Get(null, s.A.k) : s.Store != null ? null : From(defaults, s); }
    /// An option in potato.ini wins over settings.ini, so the choice shown here would not be used.
    public static bool Overruled(Setting s) { return s.Store == null && s.A.e != "" && App.Config.Get("fast", s.A.e) != null; }

    /// While the game runs the engine owns settings.ini, so changes wait until it has closed.
    public static void Set(Setting s, string v, bool running)
    {
        if (running) { pending[s] = v; return; }
        Write(s, v); Save(s);
    }
    static void Write(Setting s, string v)
    {
        if (s.Store == "menu") { menu.Set("", s.A.k, v); return; }
        if (s.Store == "env") { App.Config.Set("fast", s.A.e, v); return; }
        if (s.Store == "game") { App.Config.Set("game", s.A.e, v); return; }
        file.Set(sections[s.A.s], s.A.k, v, true);
    }
    static void Save(Setting s) { if (s.Store == "menu") menu.Save(); else if (s.Store != null) App.Config.Save(); else file.Save(); }
    public static void ApplyPending()
    {
        file = IniFile.Load(FilePath, false); menu = IniFile.Load(MenuPath, false); // the in-game menu may have changed them
        if (pending.Count == 0) return;
        foreach (var kv in pending) Write(kv.Key, kv.Value);
        pending.Clear(); file.Save(); menu.Save(); App.Config.Save();
    }
    /// Every mode keeps its own settings: the ones in use are put away for `from`, and those of `to` come back, or are made for this card.
    public static void SwitchMode(string from, string to)
    {
        file = IniFile.Load(FilePath, false); Directory.CreateDirectory(SetsDir); if (File.Exists(FilePath)) File.Copy(FilePath, ModeFile(from), true);
        App.Put("potato", "mode", to); var c = Hardware.Best(); defaults = IniFile.Load(DefaultPath, false); if (c != null) { Change(defaults, Hardware.Changes(c, to)); Change(defaults, Hardware.ConsoleProfileChanges(c, App.ConsoleProfile)); }
        var old = file; bool kept = File.Exists(ModeFile(to)); file = kept ? IniFile.Load(ModeFile(to), false) : Made(null); file.Path = FilePath;
        foreach (var kv in old.Items(null).Where(kv => Free(kv.Key))) { var s = Find(kv.Key); if (s != null) file.Set(sections[s.A.s], kv.Key, kv.Value, true); }
        file.Save(); App.Log("mode " + from + " -> " + to + (kept ? ", its own settings" : ", settings made for this card"));
    }
    /// Another card: what the modes kept was made for the old one, so each is made anew when it is chosen. The old files stay as backups.
    public static void ForgetModes()
    {
        foreach (var m in App.Modes) { string f = ModeFile(m); if (!File.Exists(f)) continue; string to = Path.Combine(SetsDir, "Backup " + DateTime.Now.ToString("yyyy-MM-dd HH.mm.ss") + " " + App.Name(m) + ".ini"); if (File.Exists(to)) File.Delete(to); File.Move(f, to); }
    }
    static string ModeFile(string mode) { return Path.Combine(SetsDir, "Mode " + App.Name(mode) + ".ini"); }
    /// The settings in use, put away for a mode, so choosing that mode again brings them back.
    public static void PutAway(string mode) { Directory.CreateDirectory(SetsDir); if (File.Exists(FilePath)) File.Copy(FilePath, ModeFile(mode), true); }
    public static Setting Find(string key) { return Catalog.All.FirstOrDefault(s => s.A.k == key); }
    public static string Keep()
    {
        if (!File.Exists(FilePath)) return null;
        Directory.CreateDirectory(SetsDir); string to = Path.Combine(SetsDir, "Backup " + DateTime.Now.ToString("yyyy-MM-dd HH.mm.ss") + ".ini"); File.Copy(FilePath, to, true); return to;
    }
    /// The settings Potato has for this card. The ones in use now are kept as a backup.
    static IniFile Made(string kind) { var f = IniFile.Load(DefaultPath, false); var c = Hardware.Best(); if (c != null) { Change(f, Hardware.Changes(c, App.Mode)); Change(f, Hardware.ConsoleProfileChanges(c, App.ConsoleProfile)); if (kind != null) Change(f, Hardware.Preset(c, kind)); } return f; }
    static bool Free(string k) { return k == "frame_generation" || k == "frame_generator" || k == "rain_fix" || k == "first_person" || k == "fov_on_foot" || k == "fov_in_vehicle"; } // chosen on their own, so a look leaves them alone
    /// The look in use: "faster", "card" or "sharper". Null when the settings are the player's own.
    public static string Look() { foreach (var k in new[] { "card", "faster", "sharper" }) { var f = Made(k == "card" ? null : k); if (f.Items(null).All(kv => Free(kv.Key) || string.Equals(file.Get(null, kv.Key) ?? "default", kv.Value, StringComparison.OrdinalIgnoreCase))) return k; } return null; }
    /// The settings the player chose by hand: they differ from what Potato has for this card and are not one of its looks.
    /// The engine leaves these alone when it thins a heavy scene, so what is set here is what is seen.
    public static string Own()
    {
        file = IniFile.Load(FilePath, false); if (Look() != null) return "";
        var made = Made(null); Func<string, string> show = v => v ?? "default";
        return string.Join(",", Catalog.All.Where(s => s.Store == null && !Free(s.A.k) && From(file, s) != null && !string.Equals(show(From(file, s)), show(From(made, s)), StringComparison.OrdinalIgnoreCase)).Select(s => s.A.k));
    }
    public static void Restore(string kind = null)
    {
        Keep(); var old = file; file = Made(kind); file.Path = FilePath;
        foreach (var kv in old.Items(null).Where(kv => Free(kv.Key))) { var s = Catalog.All.First(x => x.A.k == kv.Key); file.Set(sections[s.A.s], kv.Key, kv.Value, true); }
        file.Save();
    }
    static void Change(IniFile f, Dictionary<string, string> d)
    {
        foreach (var s in Catalog.All.Where(s => s.Store == null && d.ContainsKey(s.A.k))) f.Set(sections[s.A.s], s.A.k, d[s.A.k], true);
    }
    // ---- settings as one file to share ---------------------------------------------
    // The same form as the in-game menu's own export, so one file works in both: every setting is named, and one that is
    // left to the game says "default". An import can then put back what an earlier file had changed.
    const string Head = "larp-settings";
    static IEnumerable<Setting> Shared { get { return Catalog.All.Where(s => s.Store == null); } }
    public static void Export(string path)
    {
        var f = IniFile.Load(FilePath, false); var t = new StringBuilder();
        t.Append("; Potato settings for " + App.Name(App.Mode) + "\n; To use: Potato > Settings > Import settings, or in the game F10 > Import settings.\n\n");
        t.Append("[" + Head + "]\nformat = " + Head + "\nversion = 1\nmode = " + App.Mode + "\nmade_with = Potato " + App.Version + "\n\n[settings]\n");
        foreach (var s in Shared) t.Append(s.A.k + " = " + (From(f, s) ?? "default") + "\n");
        // Window, controller, panels and start options. Only what was chosen is named. The in-game menu reads [menu] and passes over [potato].
        foreach (var part in new[] { "menu", "potato" }) { t.Append("\n[" + part + "]\n"); foreach (var s in Catalog.All.Where(s => s.Store != null && Part(s.Store) == part)) { string v = Get(s); if (v != null) t.Append(s.A.k + " = " + v + "\n"); } }
        File.WriteAllText(path, t.ToString(), new UTF8Encoding(false));
    }
    static string Part(string store) { return store == "menu" ? "menu" : "potato"; }
    /// Whether a file also has the window, controller, panel and start options of the PC it comes from.
    public static bool HasMore(string path) { if (new FileInfo(path).Length > 1 << 20) return false; var f = IniFile.Load(path, false); return Catalog.All.Any(s => s.Store != null && f.Get(Part(s.Store), s.A.k) != null); }
    /// The mode a file was made for. Null when it does not say.
    public static string ModeOf(string path) { var m = IniFile.Load(path, false).Get(Head, "mode"); return m == null ? null : App.Modes.FirstOrDefault(x => x == m.ToLowerInvariant()); }
    static bool Takes(Setting s, string v) { return s.Choices.Contains(v, StringComparer.OrdinalIgnoreCase) || s.A.k == "resolution" && Regex.IsMatch(v, @"^\d{3,5}x\d{3,5}$"); }
    /// What cannot work on this card is changed to what does. The rest of the file is taken as it is.
    static string Fitting(Card c, string k, string v)
    {
        if (c == null) return v;
        if (k == "upscaler" && v == "dlss" && !c.Rtx) return c.Intel ? "xess" : "fsr";
        if (k == "frame_generator" && v == "dlss" && !c.Rtx) return "xess";
        if (k == "ray_reconstruction" && v == "on" && !c.Rtx) return "off";
        if (k == "reflex" && v != "off" && !c.Nvidia) return "off";
        return v;
    }
    /// Takes over a settings file, from here or from the in-game menu. What it does not mention goes back to the settings for this
    /// card, so nothing of the old ones is mixed in. Returns how many it set; `left` names those with a value the game does not take.
    public static int Import(string path, List<string> left, bool more = true)
    {
        if (new FileInfo(path).Length > 1 << 20) return 0;
        var from = IniFile.Load(path, false); var given = Shared.Where(s => From(from, s) != null).ToList(); if (given.Count == 0) return 0;
        Keep(); var old = IniFile.Load(FilePath, false); file = Made(null); file.Path = FilePath; var c = Hardware.Best(); int n = 0;
        foreach (var kv in old.Items(null).Where(kv => Free(kv.Key))) { var s = Find(kv.Key); if (s != null) Write(s, kv.Value); }
        foreach (var s in given)
        {
            string v = From(from, s).ToLowerInvariant();
            if (v == "default") Write(s, null); else if (Takes(s, v)) Write(s, Fitting(c, s.A.k, s.Choices.FirstOrDefault(x => x.Equals(v, StringComparison.OrdinalIgnoreCase)) ?? v)); else { left.Add(s.Label); continue; }
            n++;
        }
        if (more)
        {
            // A file from the launcher names everything that was chosen, so what is not in it goes back to the default. One from the game may name less.
            bool whole = (from.Get(Head, "made_with") ?? "").StartsWith("Potato") && HasMore(path);
            foreach (var s in Catalog.All.Where(s => s.Store != null))
            {
                string v = from.Get(Part(s.Store), s.A.k);
                if (v == null) { if (whole) Write(s, null); continue; }
                var c1 = s.Choices.FirstOrDefault(x => x.Equals(v, StringComparison.OrdinalIgnoreCase)); if (c1 == null) { left.Add(s.Label); continue; }
                Write(s, c1); n++;
            }
            menu.Save(); App.Config.Save();
        }
        file.Save(); App.Log("settings loaded: " + n + ", left out: " + left.Count); return n;
    }
}

static class Files
{
    public static void CopyTree(string from, string to)
    {
        Directory.CreateDirectory(to);
        foreach (var f in Directory.GetFiles(from)) { string t = Path.Combine(to, Path.GetFileName(f)); File.Copy(f, t); File.SetLastWriteTimeUtc(t, File.GetLastWriteTimeUtc(f)); }
        foreach (var d in Directory.GetDirectories(from)) CopyTree(d, Path.Combine(to, Path.GetFileName(d)));
        Directory.SetLastWriteTimeUtc(to, Directory.GetLastWriteTimeUtc(from));
    }
    public static long Size(string dir) { try { return Directory.Exists(dir) ? new DirectoryInfo(dir).EnumerateFiles("*", SearchOption.AllDirectories).Sum(f => f.Length) : 0; } catch { return 0; } }
    public static bool Same(string a, string b) { if (!File.Exists(a) || !File.Exists(b) || new FileInfo(a).Length != new FileInfo(b).Length) return false; using (var h = System.Security.Cryptography.SHA256.Create()) using (var x = File.OpenRead(a)) using (var y = File.OpenRead(b)) return h.ComputeHash(x).SequenceEqual(h.ComputeHash(y)); }
    public static string Nice(long b) { return b >= 1L << 30 ? (b / 1073741824.0).ToString("0.0", CultureInfo.InvariantCulture) + " GB" : (b >> 20) + " MB"; }
    public static string Ago(DateTime t)
    {
        var d = DateTime.Now - t; if (d.TotalSeconds < 60) return "less than a minute ago";
        if (d.TotalMinutes < 60) return (int)d.TotalMinutes + " min ago"; if (d.TotalHours < 24) return (int)d.TotalHours + " h ago"; return t.ToString("d MMM, HH:mm", CultureInfo.InvariantCulture);
    }
}

class SaveCopy { public bool Own; public string Path; public DateTime Time; public string Title { get { return Time.ToString("dddd d MMMM, HH:mm", CultureInfo.InvariantCulture); } } public string Detail { get { return Files.Ago(Time) + ", " + Files.Nice(Files.Size(Path)); } } }

static class Saves
{
    public static string Home { get { return Path.Combine(App.Root, "save-backups"); } }
    public static List<SaveCopy> List()
    {
        var l = new List<SaveCopy>(); if (!Directory.Exists(Home)) return l;
        foreach (var d in Directory.GetDirectories(Home)) { DateTime t; string n = Path.GetFileName(d); bool own = n.EndsWith(Own); if (DateTime.TryParseExact(own ? n.Substring(0, n.Length - Own.Length) : n, "yyyyMMdd-HHmmss", null, DateTimeStyles.None, out t)) l.Add(new SaveCopy { Path = d, Time = t, Own = own }); }
        return l.OrderByDescending(x => x.Time).ToList();
    }
    public static bool Any(string saves) { return Directory.Exists(saves) && Directory.EnumerateFiles(saves, "*", SearchOption.AllDirectories).Any(); }
    const string Own = "-own"; // copies the player asked for: never removed automatically
    public static void Backup(int keep, string never = null, bool own = false)
    {
        if (keep <= 0 || !Any(App.SavesDir)) return;
        string to = Path.Combine(Home, DateTime.Now.ToString("yyyyMMdd-HHmmss") + (own ? Own : "")), part = to + ".part";
        if (Directory.Exists(to)) return;
        if (Directory.Exists(part)) Directory.Delete(part, true);
        Files.CopyTree(App.SavesDir, part); Directory.Move(part, to); // a copy with a final name is always complete
        // Only folders Potato made (its own name pattern) are ever removed.
        foreach (var o in List().Where(o => !o.Own).Skip(keep).Where(o => o.Path != never)) Directory.Delete(o.Path, true);
    }
    /// Replaces the current saves with a copy of another folder. The current saves are backed up first.
    public static void Replace(string from)
    {
        if (!Any(from)) throw new InvalidOperationException("There are no saves in:\n" + from);
        Backup(Math.Max(1, Keep), from);
        string part = App.SavesDir + ".part", old = App.SavesDir + ".old";
        foreach (var d in new[] { part, old }) if (Directory.Exists(d)) Directory.Delete(d, true);
        Files.CopyTree(from, part);
        if (Directory.Exists(App.SavesDir)) Directory.Move(App.SavesDir, old);
        Directory.Move(part, App.SavesDir);
        if (Directory.Exists(old)) Directory.Delete(old, true);
        App.Log("saves replaced from " + from);
    }
    /// The folder of saves in what someone chose: it holds a folder named by 16 hex digits. Null when there is none.
    public static string Root(string from)
    {
        if (!Directory.Exists(from)) return null; Func<string, bool> holds = d => Directory.GetDirectories(d).Any(x => Regex.IsMatch(Path.GetFileName(x), "^[0-9A-Fa-f]{16}$") && Any(x));
        foreach (var d in new[] { Path.Combine(from, App.TitleId, "saves"), Path.Combine(from, "saves"), from }) if (Directory.Exists(d) && holds(d)) return d;
        // A folder deeper down, as in a zip that holds the whole launcher folder: the first four levels are looked through.
        var level = new List<string> { from };
        for (int i = 0; i < 4; i++) { level = level.SelectMany(d => { try { return Directory.GetDirectories(d); } catch { return new string[0]; } }).Take(2000).ToList(); var found = level.FirstOrDefault(d => { try { return holds(d); } catch { return false; } }); if (found != null) return found; }
        return null;
    }
    /// Writes the current saves into one zip file. It holds the saves only, nothing about this PC.
    public static void Export(string file)
    {
        if (!Any(App.SavesDir)) throw new InvalidOperationException("There are no saves yet.");
        string part = file + ".part", copy = Path.Combine(Home, "export.part"); if (File.Exists(part)) File.Delete(part); if (Directory.Exists(copy)) Directory.Delete(copy, true);
        try
        {
            // Zipped from a copy, so that a game that saves meanwhile is not held up.
            Files.CopyTree(App.SavesDir, Path.Combine(copy, "saves"));
            System.IO.Compression.ZipFile.CreateFromDirectory(copy, part, System.IO.Compression.CompressionLevel.Optimal, false);
            if (File.Exists(file)) File.Delete(file); File.Move(part, file); App.Log("saves exported");
        }
        finally { if (Directory.Exists(copy)) Directory.Delete(copy, true); if (File.Exists(part)) File.Delete(part); }
    }
    static string Opened { get { return Path.Combine(Home, "import.part"); } }
    /// Unpacks a zip of saves beside the backups and gives the folder of saves in it. Call Tidy when done.
    public static string Open(string file)
    {
        Tidy(); string to = Path.GetFullPath(Opened) + Path.DirectorySeparatorChar; long all = 0;
        using (var zip = System.IO.Compression.ZipFile.OpenRead(file))
        {
            if (zip.Entries.Count > 20000) throw new InvalidOperationException("This zip holds too many files to be a save.");
            foreach (var e in zip.Entries)
            {
                string at = Path.GetFullPath(Path.Combine(to, e.FullName)); if (!at.StartsWith(to, StringComparison.OrdinalIgnoreCase)) throw new InvalidOperationException("This zip is not a save: it names files outside its own folder.");
                if (e.FullName.EndsWith("/") || e.FullName.EndsWith("\\")) continue;
                if ((all += e.Length) > 2L << 30) throw new InvalidOperationException("This zip is too big to be a save.");
                Directory.CreateDirectory(Path.GetDirectoryName(at)); System.IO.Compression.ZipFileExtensions.ExtractToFile(e, at);
            }
        }
        // A zip keeps the times of files, not of folders, and the time of a save is its folder's.
        foreach (var d in Directory.GetDirectories(to, "*", SearchOption.AllDirectories).OrderByDescending(d => d.Length)) { var times = Directory.GetFileSystemEntries(d).Select(File.GetLastWriteTime).ToList(); if (times.Count > 0) Directory.SetLastWriteTime(d, times.Max()); }
        string root = Root(to); if (root == null) { Tidy(); throw new InvalidOperationException("There are no saves of this game in that file."); }
        return root;
    }
    public static void Tidy() { if (Directory.Exists(Opened)) Directory.Delete(Opened, true); }
    public static int Keep { get { int n; return int.TryParse(App.Get("potato", "save_backups", "5"), out n) ? n : 5; } }
    /// The newest version folder (v1234) of the story save.
    public static DateTime? LastSave(string saves)
    {
        try
        {
            if (!Directory.Exists(saves)) return null;
            var v = new DirectoryInfo(saves).EnumerateDirectories("v*", SearchOption.AllDirectories).Where(d => d.FullName.Contains("SARC0015") && Regex.IsMatch(d.Name, @"^v\d+$")).ToList();
            return v.Count == 0 ? (DateTime?)null : v.Max(d => d.LastWriteTime);
        }
        catch { return null; }
    }
}

class Sample { public DateTime Time; public double Fps, Longest; public int Draws; public bool Playing { get { return Draws >= 1500; } } }

/// Reads the frame rate lines both engines write to their log every five seconds.
class LogReader
{
    static readonly Regex line = new Regex(@"T(\d\d:\d\d:\d\d).*?host: ([\d.]+) fps,.*?(\d+) draws/frame", RegexOptions.Compiled);
    static readonly Regex longest = new Regex(@"times between presents.*longest ([\d.]+)", RegexOptions.Compiled);
    static readonly Regex making = new Regex(@"\((\d+) being made\)", RegexOptions.Compiled), made = new Regex(@"pipelines: every queued one is made|the title gets its input", RegexOptions.Compiled);
    readonly string path; long at; string rest = ""; double last;
    public readonly List<Sample> Samples = new List<Sample>();
    public int ShadersLeft, ShadersMost; public bool Loaded; public bool Loading { get { return !Loaded; } } // loaded: the game got past its shaders
    public LogReader(string path) { this.path = path; }
    public void Update() { lock (path) Read(); }
    void Read()
    {
        try
        {
            using (var f = new FileStream(path, FileMode.Open, FileAccess.Read, FileShare.ReadWrite | FileShare.Delete))
            {
                f.Seek(at, SeekOrigin.Begin);
                using (var r = new StreamReader(f, Encoding.UTF8))
                {
                    string text = rest + r.ReadToEnd(); at = f.Position; int cut = text.LastIndexOf('\n'); rest = text.Substring(cut + 1);
                    foreach (var raw in text.Substring(0, cut + 1).Split('\n'))
                    {
                        if (!Loaded && made.IsMatch(raw)) Loaded = true;
                        if (raw.IndexOf("presents", StringComparison.Ordinal) < 0 && raw.IndexOf("draws/frame", StringComparison.Ordinal) < 0) continue;
                        string l = Regex.Replace(raw, "\x1b\\[[0-9;]*m", "");
                        var m = longest.Match(l); if (m.Success) { last = double.Parse(m.Groups[1].Value, CultureInfo.InvariantCulture); continue; }
                        m = line.Match(l); if (!m.Success) continue;
                        var s = new Sample { Time = DateTime.UtcNow.Date + TimeSpan.Parse(m.Groups[1].Value), Fps = double.Parse(m.Groups[2].Value, CultureInfo.InvariantCulture), Draws = int.Parse(m.Groups[3].Value), Longest = last };
                        lock (Samples) Samples.Add(s);
                        m = making.Match(l); ShadersLeft = m.Success ? int.Parse(m.Groups[1].Value) : 0; ShadersMost = Math.Max(ShadersMost, ShadersLeft); if (s.Playing) Loaded = true;
                    }
                }
            }
        }
        catch (IOException) { }
    }
}

class Session
{
    public string Path, Mode; public DateTime Start; public List<double> Fps; public double Average, Longest; public int Below15;
    public string Title { get { return Start.ToString("ddd d MMM, HH:mm", CultureInfo.InvariantCulture) + "  " + App.Name(Mode); } }
    public string Detail
    {
        get
        {
            if (Fps.Count == 0) return "Did not reach the game world";
            var t = TimeSpan.FromSeconds(Fps.Count * 5);
            return string.Format(CultureInfo.InvariantCulture, "{0:0.0} fps average, {1}% of the time below 15, longest pause {2:0.00} s, {3}", Average, Below15, Longest / 1000, t.TotalMinutes < 1 ? "under a minute" : (int)t.TotalMinutes + " min of play");
        }
    }
    static readonly Dictionary<string, Session> seen = new Dictionary<string, Session>();
    public static List<Session> List()
    {
        var l = new List<Session>(); if (!Directory.Exists(App.LogsDir)) return l;
        foreach (var f in Directory.GetFiles(App.LogsDir, "play-*.log").OrderByDescending(f => f))
        {
            var m = Regex.Match(System.IO.Path.GetFileName(f), @"^play-(\d{8}-\d{6})-(fastest|performance|balanced|high|ultra|quality|speed|stable)\.log$"); if (!m.Success) continue;
            var info = new FileInfo(f); if (!info.Exists) continue; // removed since the list was made, by a game that just started
            string key = f + info.Length; Session s;
            lock (seen) if (!seen.TryGetValue(key, out s))
                {
                    var r = new LogReader(f); r.Update(); var p = r.Samples.Where(x => x.Playing && x.Fps > 0).ToList();
                    s = new Session { Path = f, Mode = m.Groups[2].Value == "quality" ? "balanced" : m.Groups[2].Value, Start = DateTime.ParseExact(m.Groups[1].Value, "yyyyMMdd-HHmmss", null), Fps = p.Select(x => x.Fps).ToList() };
                    if (p.Count > 0) { s.Average = p.Count / p.Sum(x => 1 / x.Fps); s.Below15 = 100 * p.Count(x => x.Fps < 15) / p.Count; s.Longest = p.Max(x => x.Longest); }
                    seen[key] = s;
                }
            l.Add(s);
        }
        return l;
    }
}

