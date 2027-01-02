// Seasons: pictures taped onto a country of watercolour. It comes after `carousel.hlsl`. Here `hole.rgb` is the second
// colour, `world.x` the mood, 0 to 3 from spring to winter, and `world.y` whether it is evening.
#define MOOD ((int)(world.x + 0.5))
static const float3 HIGH[8] = { float3(0.80, 0.89, 0.95), float3(0.30, 0.62, 0.90), float3(0.98, 0.85, 0.64), float3(0.76, 0.85, 0.94),
                                float3(0.16, 0.14, 0.24), float3(0.05, 0.13, 0.27), float3(0.20, 0.10, 0.14), float3(0.07, 0.11, 0.20) };
static const float3 LOW[8] = { float3(0.99, 0.90, 0.91), float3(0.86, 0.95, 0.98), float3(0.99, 0.94, 0.86), float3(0.98, 0.94, 0.90),
                               float3(0.42, 0.25, 0.34), float3(0.16, 0.34, 0.44), float3(0.52, 0.26, 0.18), float3(0.30, 0.28, 0.36) };
static const float3 LAND[8] = { float3(0.66, 0.80, 0.56), float3(0.36, 0.64, 0.42), float3(0.80, 0.47, 0.27), float3(0.90, 0.94, 0.98),
                                float3(0.20, 0.27, 0.22), float3(0.07, 0.20, 0.20), float3(0.30, 0.14, 0.11), float3(0.30, 0.37, 0.50) };
static const float3 LEAF[8] = { float3(0.96, 0.69, 0.76), float3(0.25, 0.56, 0.31), float3(0.85, 0.36, 0.19), float3(0.97, 0.98, 1.00),
                                float3(0.62, 0.38, 0.48), float3(0.10, 0.30, 0.22), float3(0.58, 0.22, 0.13), float3(0.72, 0.79, 0.90) };

float soft3(float2 p) { return noise(p, 4096.0) * 0.55 + noise(p * 2.1 + 7.3, 4096.0) * 0.30 + noise(p * 4.3 + 1.7, 4096.0) * 0.15; }
float2 spun(float2 p, float a) { float s, c; sincos(a, s, c); return float2(p.x * c - p.y * s, p.x * s + p.y * c); }
// How far outside of a petal, a leaf, a maple leaf or a flake of size 1 this is.
float falls(float2 p, int mood) {
    if (mood == 0) return length(p * float2(1.55 - 0.35 * p.y, 1.0)) - 0.92 + 0.34 * smoothstep(0.22, 0.0, abs(p.x)) * step(p.y, 0.0);
    if (mood == 1) return max(abs(p.x) - 0.46 * (1.0 - p.y * p.y), abs(p.y) - 1.0);
    if (mood == 2) { float a = atan2(p.x, -p.y), k = 1.0 - abs(frac(a * 1.1 + 0.5) * 2.0 - 1.0); return abs(a) > 2.8 ? max(length(p) - 0.9, abs(p.x) - 0.05) : length(p) - (0.34 + 0.70 * pow(k, 1.35)) * (0.74 + 0.26 * cos(a)); }
    return length(p) - 0.42;
}
// A tree that hangs into the picture: leaves as large as 1 / n, where `much` lets them be. Coverage, and how light it is.
float2 crown(float2 P, float n, float seed, float much, int mood, float px) {
    float2 g = P * n, i = floor(g);
    float2 best = 0.0;
    [loop] for (int k = 0; k < 9; k++) {
        float2 c = i + float2(k % 3 - 1, k / 3 - 1);
        float h = hash(c + seed);
        if (h > much) continue;
        float2 o = c + 0.5 + (float2(hash(c + seed + 3.1), hash(c + seed + 5.7)) - 0.5) * 0.9;
        float d = falls(spun(g - o, h * 91.0) / 0.74, mood);
        float a = smoothstep(px * n * 1.4, -px * n * 1.4, d * 0.74);
        if (a > best.x) best = float2(a, hash(c + seed + 9.9));
    }
    return best;
}
float ridge(float x, int i, int mood) {
    float f = i;
    if (mood == 2) { float t = x * (2.6 + f * 0.9) + f * 3.7, c = frac(t); return 0.17 + 0.085 * f - 0.15 * hash(float2(floor(t), f)) * (1.0 - abs(c * 2.0 - 1.0)) - 0.03 * soft3(float2(x * 9.0, f)); }
    return 0.17 + 0.095 * f - 0.14 * noise(float2(x * (1.3 + f * 0.5) + f * 5.3 + 40.0, f), 4096.0) - 0.012 * noise(float2(x * 14.0 + 90.0, f), 4096.0);
}
float4 ps_seasons(VSOut o) : SV_TARGET {
    float2 P = o.q;
    float px = 0.75 / size.y, night = world.y;
    int mood = MOOD, at = mood + (night > 0.5 ? 4 : 0);
    float3 real = desktop(P, 4.6 * open_), two = hole.rgb;
    // The paper, and how the colour ran on it.
    float wet = soft3(P * 2.6 + 11.0), fine = noise(P * size.y * 0.23, 4096.0);
    float3 c = lerp(HIGH[at], LOW[at], smoothstep(-0.52, 0.22, P.y + (wet - 0.5) * 0.35));
    c = lerp(c, lamp.rgb, 0.10 + 0.05 * wet);
    // Clouds: heaps in summer, thin sheets otherwise. Like this they have an edge above and none below.
    float2 q = P * float2(mood == 1 ? 2.2 : 1.1, mood == 1 ? 3.0 : 5.5) + float2(flow * 0.012 + 20.0, 31.0);
    float heap = soft3(q) + (mood == 1 ? 0.16 * soft3(q * 3.7) : 0.0) - abs(P.y + 0.06) * (mood == 1 ? 0.55 : 0.75);
    float cloud = smoothstep(0.44, 0.50, heap), rim = smoothstep(0.44, 0.475, heap) * smoothstep(0.53, 0.475, heap);
    float3 white_ = lerp(float3(1.0, 1.0, 1.0), LOW[at] * 1.5, night);
    c = lerp(c, white_, cloud * lerp(0.62, 0.22, night) * smoothstep(0.42, 0.62, heap + 0.10)) + rim * lerp(0.05, 0.03, night);
    // The sun of an afternoon, or a lamp.
    float2 s = P - float2(mood == 2 ? -wide * 0.27 : wide * 0.30, mood == 2 ? 0.02 : -0.30);
    float far = length(s);
    if (mood != 3) c = lerp(c, lerp(mood == 0 ? LOW[at] : two, 1.0, 0.55), (smoothstep(0.062 + px, 0.062 - px, far) * 0.9 + exp(-far * 5.5) * 0.45) * lerp(1.0, 0.55, night) * (mood == 0 ? 0.5 : 1.0));
    // Four rows of hills, paler the farther they are, each darker where its colour dried.
    [loop] for (int i = 0; i < 4; i++) {
        float y = ridge(P.x, i, mood), fi = i;
        if (mood == 3 && i < 3) {
            // Firs in the snow.
            float t = P.x * (34.0 - 7.0 * fi) + fi * 3.3, k = hash(float2(floor(t), fi + 2.0)), e = abs(frac(t) - 0.5) * 2.0;
            y -= step(0.45, k) * max(0.0, 1.0 - e * 1.25) * (0.030 + 0.030 * k) * (1.0 - 0.28 * frac((1.0 - e) * 3.0));
        }
        float d = P.y - y, in_ = smoothstep(-px, px, d);
        // Most of the picture is not on this hill, or is on a nearer one.
        [branch] if (in_ <= 0.0 || (i < 3 && P.y > 0.17 + 0.095 * (fi + 1.0) + px)) continue;
        float3 col = lerp(lerp(LOW[at], LAND[at], 0.34 + 0.22 * fi), lamp.rgb, 0.08) * (0.93 + 0.14 * soft3(P * (6.0 + fi) + fi * 9.0));
        if (mood == 3) col = lerp(col, LOW[at] * lerp(0.82, 0.55, night), smoothstep(0.03, 0.0, d) * 0.55);
        col *= 1.0 - 0.10 * smoothstep(0.012, 0.0, d);
        col = lerp(col, LOW[at], smoothstep(0.02, 0.22, d) * 0.28);
        c = lerp(c, col, in_);
    }
    if (mood == 3) {
        // Light in a window, far down in the snow.
        float2 l = P - float2(-wide * 0.33, 0.275);
        float w = smoothstep(px, -px, box(l, float2(0.006, 0.008), 0.001));
        c += two * (exp(-length(l) * 15.0) * 0.40 + exp(-length(l * float2(0.5, 1.6)) * 7.0) * 0.16) * lerp(0.55, 1.0, night);
        c = lerp(c, lerp(two, 1.0, 0.5), w);
    } else {
        // Trees hang in from above at both sides.
        float2 e = float2(wide * 0.5 - abs(P.x), P.y + 0.5);
        float much = 1.05 - e.x * 2.3 - e.y * 2.9 + (soft3(P * 4.5 + 3.0) - 0.5) * 0.9;
        [branch] if (much > 0.0) {
        float sway = sin(flow * 1.3 + P.x * 5.0) * 0.0025;
        [loop] for (int k = 0; k < 2; k++) {
            float2 w = crown(P + sway * (k + 1.0), 21.0 - 5.0 * k, 3.0 + 40.0 * k, saturate(much - 0.14 * k), mood, px);
            float3 leaf = lerp(LEAF[at], k ? lamp.rgb : two, w.y * 0.42) * (0.84 + 0.10 * k + 0.22 * w.y);
            c = lerp(c, leaf, w.x * (0.62 + 0.24 * k));
        }
        }
        if (mood == 1) {
            // Sunlight between the leaves.
            float2 r = spun(P - float2(wide * 0.42, -0.6), 0.42);
            c += two * smoothstep(0.52, 0.78, noise(float2(r.x * 7.0, r.y * 0.5 + flow * 0.05), 4096.0)) * smoothstep(1.15, 0.1, length(r)) * lerp(0.17, 0.10, night);
        }
    }
    // What falls, in three depths; the nearest is out of focus.
    [loop] for (int k = 0; k < 3; k++) {
        float n = 9.0 - 2.6 * k, blur = k == 2 ? 0.34 : 0.05;
        float2 g = P * n + float2(sin(flow * 0.9 + k * 2.0 + P.y * 3.0) * 0.22 + flow * 0.16 * (k + 1.0), -flow * (0.42 + 0.20 * k));
        float2 cell = floor(g);
        float h = hash(cell + 17.0 * k);
        if (h > (mood == 3 ? 0.62 : 0.30)) continue;
        float2 v = g - cell - 0.5 - (float2(hash(cell + 2.3), hash(cell + 6.1)) - 0.5) * 0.6;
        float turn = flow * (0.9 + h) + h * 60.0, r = mood == 3 ? 0.055 + 0.05 * hash(cell + 8.8) : 0.12 + 0.05 * hash(cell + 8.8);
        v = spun(v, turn) / r;
        if (mood != 3) v.x /= 0.45 + 0.55 * abs(cos(turn * 1.3));
        float a = smoothstep(blur + px * n / r, -blur - px * n / r, falls(v, mood) * 0.8);
        c = lerp(c, lerp(LEAF[at] * (mood == 1 ? 1.25 : 1.06), lerp(two, lamp.rgb, 0.4), hash(cell + 4.4) * (mood == 3 ? 0.0 : 0.5)), a * (k == 2 ? 0.45 : 0.85));
    }
    c *= 0.975 + 0.05 * fine;
    return float4(lerp(real, saturate(c), saturate(open_ * 1.5)), 1.0);
}
float4 ps_seasons_card(VSOut o) : SV_TARGET {
    uint i = o.i;
    float px = o.P.z * 0.75 / size.y / focus;
    float2 h = float2(length(rgt[i].xyz), length(dwn[i].xyz)), p = o.q * h;
    float lit = max(more[i].z, 0.55 * rgt[i].w), night = world.y;
    // A print with a white edge.
    float b = 0.021 * hole.w, rad = 0.014 * hole.w, d = box(p, h + b, rad), m = smoothstep(px, -px, d);
    float inner = smoothstep(px, -px, box(p, h, 0.006 * hole.w));
    float3 sheet = lerp(float3(0.995, 0.985, 0.965), float3(0.86, 0.83, 0.82), night) * (0.975 + 0.05 * noise(p * 260.0, 4096.0));
    sheet = lerp(sheet, lamp.rgb, 0.85 * smoothstep(0.0032 + px, 0.0032 - px, abs(d + 0.0055)) * lit);
    float3 c = lerp(sheet, glass(i, clamp(o.q, -1.0, 1.0), px * 2.0 / h) * more[i].y, inner);
    // Its tape, a strip of coloured paper that light comes through.
    float id = mid[i].w;
    float2 t = spun(p + float2((hash(float2(id * 37.0, 3.3)) - 0.5) * 0.10 * h.x, h.y + b), (hash(float2(id * 37.0, 7.7)) - 0.5) * 0.22);
    float long = min(0.095, h.x * 0.34), e = box(t, float2(long + 0.003 * step(0.5, frac(t.y * 150.0)), 0.0165), 0.0);
    float tape = smoothstep(px, -px, e) * 0.86 * hole.w;
    float3 band = lerp(lerp(lamp.rgb, hole.rgb, step(0.5, hash(float2(id * 37.0 + 5.0, 11.3)))), 1.0, 0.36 - 0.24 * night);
    band *= 0.95 + 0.09 * step(0.5, frac((t.x + t.y) * 42.0));
    // The shadow of something that lies close to the wall.
    float shade = exp(-max(box(p - float2(0.006, 0.014 + 0.010 * lit), h + b, rad), 0.0) * lerp(34.0, 19.0, lit)) * lerp(0.30, 0.55, night);
    float glow_ = exp(-max(d, 0.0) * 24.0) * 0.30 * lit;
    float fade = saturate((0.20 - d) / 0.08), a = more[i].x;
    float4 r = float4(c * m + (1.0 - m) * lamp.rgb * glow_ * fade, m + (1.0 - m) * max(shade, glow_) * fade);
    r = float4(band * tape, tape) + r * (1.0 - tape);
    return r * a;
}
