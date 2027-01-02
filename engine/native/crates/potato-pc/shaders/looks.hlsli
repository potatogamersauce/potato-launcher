// SPDX-License-Identifier: GPL-3.0-or-later
// The looks of `color_filter` and what goes with them, word for word those of the other way to run the game
// (crates/larp-gpu/src/planes.rs). `vibrance` and `contrast` are the constants of the file that includes this.
float luma709(float3 c) {
    return dot(c, float3(0.2126, 0.7152, 0.0722));
}
float3 filmic_scurve(float3 c, float amt) {
    float3 s = saturate(c);
    return c + amt * s * (1.0 - s) * (s - 0.5) * 3.6;
}
float3 graded(float3 c, uint preset) {
    float lum = saturate(luma709(c));
    float sh = pow(1.0 - lum, 2.2);
    float hi = pow(lum, 1.8);
    float mid = saturate(1.0 - sh - hi);
    float mx = max(c.r, max(c.g, c.b));
    float mn = min(c.r, min(c.g, c.b));
    float sat = mx - mn;

    if (preset == 1u) {
        // Vice 35mm (Kodak 2383 Print): emerald-teal shadows, warm golden highlights, natural skin
        float3 print_c = float3(
            dot(c, float3(1.035, -0.020, -0.015)),
            dot(c, float3(-0.010, 1.015, -0.005)),
            dot(c, float3(-0.018, 0.012, 1.006))
        );
        print_c += float3(-0.022, 0.010, 0.020) * sh;
        print_c += float3(0.032, 0.014, -0.022) * hi;
        return filmic_scurve(print_c, 0.14);
    } else if (preset == 2u) {
        // Noir (Potato): black and white, slightly cool; the dark end is held back so that nights stay readable
        float to = lum + 0.9 * lerp(0.5, 1.0, smoothstep(0.0, 0.25, lum)) * lum * (1.0 - lum) * (lum - 0.5);
        return to * float3(0.975, 1.0, 1.035);
    } else if (preset == 3u) {
        // Golden Coast (Fuji Velvia Luxury): deep ocean aqua/blues + warm amber-peach sunlight
        float3 vel = c;
        float blue_w = smoothstep(0.05, 0.35, c.b - c.r);
        vel += float3(-0.018, 0.010, 0.028) * blue_w * (0.4 + 0.6 * mid);
        vel += float3(0.034, 0.013, -0.018) * hi;
        float vl = luma709(vel);
        vel = vl + (vel - vl) * (1.0 + 0.14 * (1.0 - sat));
        return filmic_scurve(vel, 0.12);
    } else if (preset == 4u) {
        // Silver Action (Bleach Bypass ENR): graphite silver contrast, selective red preservation
        float l = luma709(c);
        float red_keep = smoothstep(0.08, 0.32, c.r - max(c.g, c.b));
        float desat = lerp(0.66, 1.04, red_keep);
        float3 bb = lerp(l.xxx, c, desat);
        float3 overlay = (l < 0.5) ? (2.0 * bb * l) : (1.0 - 2.0 * (1.0 - bb) * (1.0 - l));
        bb = lerp(bb, overlay, 0.30);
        bb += float3(-0.012, -0.010, -0.004) * sh;
        return filmic_scurve(bb, 0.16);
    } else if (preset == 5u) {
        // Natural Optics (ARRI Neutral): removes mild green-warm haze, crisp true blacks & balance
        float3 clean = c - 0.014 * smoothstep(0.0, 0.18, lum) * (1.0 - lum);
        clean += float3(-0.008, -0.005, 0.011) * sh;
        clean += float3(0.004, 0.002, 0.004) * hi;
        float cl = luma709(clean);
        clean = cl + (clean - cl) * 1.05;
        return filmic_scurve(clean, 0.10);
    } else if (preset == 6u) {
        // Midnight 800T (CineStill Tungsten): cool tungsten shadows + warm amber-red highlight halation
        float3 cs = c;
        cs += float3(-0.020, 0.005, 0.028) * (sh + 0.45 * mid);
        float hal = smoothstep(0.74, 1.0, mx);
        cs += float3(0.065, 0.026, 0.010) * hal;
        return filmic_scurve(cs, 0.15);
    } else if (preset == 7u) {
        // Editorial 400 (Kodak Portra): soft lifted shadow toe, silky shoulder, flattering warm skin
        float3 pt = c;
        pt += float3(0.016, 0.012, 0.008) * sh;
        pt += float3(0.018, 0.007, -0.012) * mid;
        pt = lerp(pt, pt / (1.0 + 0.18 * max(pt - 0.72, 0.0)), hi);
        float pl = luma709(pt);
        pt = pl + (pt - pl) * 1.04;
        return filmic_scurve(pt, 0.06);
    } else if (preset == 8u) {
        // OLED (Potato): deep darks and full colours, by the light alone, so that no hue turns. The very dark
        // end is held back (rooms at night stay readable), bright things keep their light, skin its colour.
        float depth = 0.66 * lerp(0.6, 1.0, smoothstep(0.0, 0.2, lum));
        float to = lum + depth * lum * (1.0 - lum) * (lum - 0.53);
        float3 o = c * (to / max(lum, 1e-4));
        float s = saturate(max(o.r, max(o.g, o.b)) - min(o.r, min(o.g, o.b)));
        float skin = smoothstep(0.02, 0.18, o.r - o.g) * smoothstep(0.01, 0.15, o.g - o.b);
        return to + (o - to) * (1.0 + 0.34 * (1.0 - s * 0.75) * (1.0 - 0.6 * skin));
    }
    return c;
}
// The film looks moved a colour by a few steps of 255, which nobody saw (the user, 2026-12-28): their colour is taken
// further here, their change of the light as it is, so that no look makes the dark parts darker than it did.
float3 apply_preset(float3 c, uint preset) {
    float3 g = graded(c, preset);
    if (preset == 2u || preset == 8u) return g;
    float far = preset == 4u ? 1.9 : (preset == 5u ? 2.6 : 3.4);
    float3 d = g - c;
    float dl = luma709(d);
    return c + dl + (d - dl) * far;
}
float3 apply_vibrance_and_contrast(float3 c) {
    if (abs(vibrance) > 0.001) {
        float lum = luma709(c);
        float mx = max(c.r, max(c.g, c.b));
        float mn = min(c.r, min(c.g, c.b));
        float sat = saturate(mx - mn);
        float skin = smoothstep(0.02, 0.18, c.r - c.g) * smoothstep(0.01, 0.15, c.g - c.b);
        float amt = vibrance * (1.0 - sat * 0.75) * lerp(1.0, 0.55, skin);
        c = lum + (c - lum) * (1.0 + amt);
    }
    if (abs(contrast) > 0.001) {
        c = filmic_scurve(c, contrast * 1.6);
    }
    return c;
}
