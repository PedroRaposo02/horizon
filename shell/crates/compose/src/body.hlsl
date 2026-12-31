// Glass with a body: three ways to give the whole piece a surface, and one light for all of them.
// Comes after liquid.hlsl, whose names it uses.

static const float3 LAMP = float3(-0.42, -0.74, 0.525);

struct Piece {
    float2 p, lp;
    // From the middle of the piece in pixels, and -1 to 1.
    float2 c, u;
    float d, depth, m;
    // Away from the nearest edge.
    float2 n;
};

Piece piece(VSOut i, float wide) {
    Piece o;
    o.p = i.uv * canvas;
    o.lp = o.p - origin;
    o.d = edge(o.lp);
    if (o.d > 1.5) discard;
    float2 h = size * 0.5;
    o.m = min(h.x, h.y);
    o.c = o.lp - h;
    o.u = o.c / h;
    // Rounder than the outline, or there would be a crease along the diagonal of every corner.
    float r = min(max(radius, wide) * 1.2, o.m);
    float2 q = abs(o.c) - h + r;
    float2 a = q.x > 0.0 && q.y > 0.0 ? normalize(q) : (q.x > q.y ? float2(1.0, 0.0) : float2(0.0, 1.0));
    o.n = a * (o.c < 0.0 ? -1.0 : 1.0);
    // At the edge the distance to that, further in the one to the rounder outline.
    float in_ = max(-o.d, 0.0);
    o.depth = max(lerp(in_, -edge_of(o.lp, r), saturate(in_ / r)), 0.0);
    return o;
}

// What is behind, at `q`; `fine`: how much of its detail comes through.
float3 through(float2 q, float fine) {
    float3 mist = frost(q);
    float3 d = clear_at(q) - mist;
    // Least of all on a bright page: its letters would be read together with ours.
    d *= lerp(1.1 / (1.0 + abs(lum(d)) * 8.0) * (1.0 - 0.55 * smoothstep(0.3, 0.75, lum(mist))), 1.0, fine);
    return vivid(mist + d, 1.35);
}
// Coloured glass swallows light: the brighter, the more. The letters need that.
float3 dye(float3 col, float l, float down) {
    float3 own = lerp(cover.rgb, more.yzw, down * 0.5 + 0.5);
    if (dark > 0.5) {
        float keep = (l * (1.0 + 0.18 * saturate(1.0 - l / 0.7)) - max(l - 0.3, 0.0) * 0.86) / max(l, 0.01);
        // What is dark needs no cover.
        col *= keep * (1.0 - 0.8 * cover.a * smoothstep(0.08, 0.5, l));
        // White and grey behind it would only look like smoke: they take the colour of the glass, as bright as they were.
        float3 hue = pow(max(tint.rgb, 0.0), 1.3);
        float grey = 1.0 - smoothstep(0.08, 0.45, max(col.r, max(col.g, col.b)) - min(col.r, min(col.g, col.b)));
        col = lerp(col, hue * lum(col) / max(lum(hue), 0.05), 0.4 * grey * smoothstep(0.3, 0.8, l));
        // Room is left above it for the light on the glass, which the letters have to bear too.
        float much = max(lum(col), 1e-3);
        col *= 0.30 * (1.0 - exp(-much / 0.30)) / much;
        return col + own * (0.12 + 0.45 * cover.a);
    }
    float3 pale = lerp(1.0, tint.rgb, 0.3);
    col = lerp(col, pale, 0.25 + 0.40 * (1.0 - l));
    return lerp(col, own, 0.75 * cover.a);
}
// A wide lamp above, seen in the surface. The eye is near, so that even a flat face shows a part of it only.
float lamp(float3 nrm, float2 u, float from, float to) {
    float3 v = normalize(float3(-u * 0.42, 1.0));
    float3 r = reflect(-v, nrm);
    return smoothstep(from, to, dot(r, LAMP));
}
float3 done(Piece o, float3 col, float l) {
    // Where there are letters nothing gets brighter than they can bear, light on the glass included, and for dark
    // letters nothing darker, shade included. It nears that slowly, so that what is brighter still looks brighter.
    float much = max(lum(col), 1e-3);
    // The more colour is asked for, the less light.
    float most = min(0.26, 0.31 - 0.16 * cover.a);
    float held = dark > 0.5
        ? min(much, most) + 0.055 * (1.0 - exp(-max(much - most, 0.0) / 0.055))
        : max(much, 0.76) - 0.09 * (1.0 - exp(-max(0.76 - much, 0.0) / 0.09));
    col *= lerp(1.0, held / much, smoothstep(min(5.0 * scale, o.m * 0.2), min(15.0 * scale, o.m * 0.55), o.depth));
    float2 away = (o.lp - glow.xy) / scale;
    col *= 1.0 + glow.z * (0.9 * exp(-dot(away, away) / 5184.0) + 0.08) * (1.0 - 0.8 * l);
    // Half a step of noise: slow gradients on black would show their steps.
    return saturate(col + (frac(52.9829189 * frac(dot(o.p, float2(0.06711056, 0.00583715)))) - 0.5) / 255.0);
}

// A: a thick slab, its edge milled round, its face flat and a little nearer than what is behind.
float4 ps_slab(VSOut i) : SV_TARGET {
    float wide = min(min(size.x, size.y) * 0.24, 18.0 * scale);
    Piece o = piece(i, wide);
    float x = saturate(o.depth / wide);
    float e = 1.0 - x;
    float s = pow(e, 1.25) * 0.94;
    float3 nrm = float3(o.n * s, sqrt(1.0 - s * s));
    float bend = 1.0 - nrm.z;
    float2 q = o.p - (o.n * (bend * min(o.m * 2.2, 80.0 * scale) + s * 5.0 * scale) + o.c * 0.06) * more.x;
    float3 col = through(q, bend);
    float l = lum(frost(q));
    col = dye(col, l, o.u.y);

    float3 light = lerp(1.0, tint.rgb, 0.2);
    float up = dot(o.n, normalize(LAMP.xy));
    // The side away from the lamp is seen through more glass.
    col *= 1.0 - s * (0.5 - 0.25 * up);
    // Next to the rounding the face lies in its shade.
    float on = saturate((o.depth - wide) / (28.0 * scale));
    col *= 1.0 - 0.36 * (1.0 - on) * (1.0 - on) * smoothstep(0.6, 1.0, x) * (0.6 + 0.4 * up);
    // The lamp in the rounding, and in the face as two slanting bands, a window's.
    float hit = lamp(nrm, o.u, 0.70, 1.0);
    col += light * hit * hit * smoothstep(0.0, 0.3, s) * 0.55;
    float band = lamp(nrm, o.u, 0.575, 0.60) - lamp(nrm, o.u, 0.745, 0.77) + 0.6 * (lamp(nrm, o.u, 0.50, 0.52) - lamp(nrm, o.u, 0.535, 0.555));
    col += light * band * (1.0 - smoothstep(0.0, 0.25, s)) * 0.15 * (1.0 - 0.3 * l);
    // What came in above leaves below.
    float gone = saturate(-up);
    col += lerp(tint.rgb, 1.0, 0.25) * gone * gone * sin(x * 3.1416) * e * 0.75 * (0.4 + 0.6 * saturate(o.u.x * 0.5 + 0.5));
    col += frost(o.p + o.n * 14.0 * scale) * pow(s, 5.0) * 0.4;
    return float4(done(o, col, l), 1.0);
}

// B: a drop: the surface curves from edge to edge, so everything behind it is bent, most of all at the rim.
float4 ps_drop(VSOut i) : SV_TARGET {
    float wide = min(min(size.x, size.y) * 0.4, 56.0 * scale);
    Piece o = piece(i, wide);
    float2 h = size * 0.5;
    // Something long is a rod: it only curves lengthwise near its ends.
    float2 reach = min(h, o.m * 2.2);
    float2 a = max(abs(o.c) - (h - reach), 0.0) / reach;
    float2 t = a * (0.35 + 0.65 * a) * (1.0 - 0.45 * (a * a).yx) * (o.c < 0.0 ? -1.0 : 1.0);
    float e = 1.0 - saturate(o.depth / wide);
    float rim = e * e * e;
    float2 tilt = t * 0.56 + o.n * rim * 0.6;
    float len = min(length(tilt), 0.95);
    tilt *= len / max(length(tilt), 1e-4);
    float3 nrm = float3(tilt, sqrt(1.0 - len * len));
    float bend = 1.0 - nrm.z;
    float2 q = o.p - (o.c * 0.12 + t * min(o.m, 150.0 * scale) * 0.34 + o.n * rim * min(o.m, 40.0 * scale)) * more.x;
    float3 col = through(q, bend);
    float l = lum(frost(q));
    col = dye(col, l, o.u.y);

    float3 light = lerp(1.0, tint.rgb, 0.2);
    // More glass towards the rim, so darker there.
    col *= 1.18 - 1.05 * len * len;
    col += light * (lamp(nrm, o.u, 0.55, 1.0) * 0.08 + lamp(nrm, o.u, 0.885, 0.915) * (0.13 + 0.16 * rim)) * (1.0 - 0.3 * l);
    col += light * lamp(nrm, o.u, 0.972, 0.998) * (0.05 + 0.35 * e);
    // A drop shines close to its edge, where the lamp comes in and where it goes out.
    float line_ = (o.depth - min(4.0 * scale, o.m * 0.14)) / (min(2.2, o.m * 0.08 / scale) * scale);
    line_ = exp(-line_ * line_);
    float up = dot(o.n, normalize(LAMP.xy));
    col += light * line_ * pow(saturate(up), 3.0) * 0.55 + lerp(tint.rgb, 1.0, 0.4) * line_ * pow(saturate(-up), 3.0) * 0.5;
    // Bundled on the side away from the lamp.
    float far = saturate(dot(tilt, float2(0.49, 0.87)));
    col += lerp(tint.rgb, 1.0, 0.2) * far * far * (0.3 + 0.5 * e) * (1.0 - 0.75 * rim * e);
    col += frost(o.p + o.n * 14.0 * scale) * pow(len, 5.0) * 0.6;
    return float4(done(o, col, l), 1.0);
}

// C: cast in a mould: a round lip, a sunken face, and the light that falls in above gathers at the bottom.
float4 ps_cast(VSOut i) : SV_TARGET {
    float wide = min(min(size.x, size.y) * 0.15, 12.0 * scale);
    Piece o = piece(i, wide * 1.7);
    float x = o.depth / wide;
    float s = cos(min(x, 1.0) * 3.1416) * (1.0 - smoothstep(0.8, 1.7, x)) * 0.88;
    float2 tilt = o.n * s - o.u * abs(o.u) * 0.2 * saturate(x - 0.6);
    float3 nrm = float3(tilt, sqrt(saturate(1.0 - dot(tilt, tilt))));
    float2 q = o.p - (o.n * s * abs(s) * min(o.m, 34.0 * scale) - o.c * 0.06) * more.x;
    float3 col = through(q, s * s);
    float l = lum(frost(q));
    col = dye(col, l, o.u.y);

    float3 light = lerp(1.0, tint.rgb, 0.2);
    float face = smoothstep(0.7, 1.6, x);
    // The lip throws a shadow into the hollow.
    float below = edge(o.lp + LAMP.xy * 26.0 * scale) + wide * 1.2;
    col *= 1.0 - 0.6 * face * smoothstep(-22.0 * scale, 4.0 * scale, below);
    col *= 1.0 - 0.35 * abs(s);
    float hit = lamp(nrm, o.u, 0.70, 1.0);
    col += light * hit * hit * abs(s) * 0.62;
    // It glows from within, most at the bottom.
    float low = saturate(o.u.y * 0.5 + 0.5);
    low *= low;
    col += lerp(tint.rgb, 1.0, 0.1) * (0.27 * face * low + 0.4 * abs(s) * low * low);
    col += frost(o.p + o.n * 14.0 * scale) * saturate(1.0 - x * 2.5) * 0.22;
    return float4(done(o, col, l), 1.0);
}
