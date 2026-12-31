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
    o.depth = max(-o.d, 0.0);
    // Rounder than the outline, or there would be a crease along the diagonal of every corner.
    float r = min(max(radius, wide) * 1.2, o.m);
    float2 q = abs(o.c) - h + r;
    float2 a = q.x > 0.0 && q.y > 0.0 ? normalize(q) : (q.x > q.y ? float2(1.0, 0.0) : float2(0.0, 1.0));
    o.n = a * (o.c < 0.0 ? -1.0 : 1.0);
    return o;
}

// What is behind, at `q`; `fine`: how much of its detail comes through.
float3 through(float2 q, float fine) {
    float3 mist = frost(q);
    float3 d = clear_at(q) - mist;
    d *= lerp(0.95 / (1.0 + abs(lum(d)) * 8.0), 1.0, fine);
    return vivid(mist + d, 1.35);
}
// Coloured glass swallows light: the brighter, the more. The letters need that.
float3 dye(float3 col, float l) {
    if (dark > 0.5) {
        float keep = (l * (1.0 + 0.18 * saturate(1.0 - l / 0.7)) - max(l - 0.3, 0.0) * 0.86) / max(l, 0.01);
        col *= keep * (1.0 - 0.75 * cover.a);
        return col + cover.rgb * (0.12 + 0.62 * cover.a);
    }
    float3 pale = lerp(1.0, tint.rgb, 0.3);
    col = lerp(col, pale, 0.25 + 0.40 * (1.0 - l));
    return lerp(col, cover.rgb, 0.75 * cover.a);
}
// A wide lamp above, seen in the surface. The eye is near, so that even a flat face shows a part of it only.
float lamp(float3 nrm, float2 u, float from, float to) {
    float3 v = normalize(float3(-u * 0.42, 1.0));
    float3 r = reflect(-v, nrm);
    return smoothstep(from, to, dot(r, LAMP));
}
float3 done(Piece o, float3 col, float l) {
    float2 away = (o.lp - glow.xy) / scale;
    col *= 1.0 + glow.z * (0.9 * exp(-dot(away, away) / 5184.0) + 0.08) * (1.0 - 0.8 * l);
    // Half a step of noise: slow gradients on black would show their steps.
    return saturate(col + (frac(52.9829189 * frac(dot(o.p, float2(0.06711056, 0.00583715)))) - 0.5) / 255.0);
}

// A: a thick slab, its edge milled round, its face flat and a little nearer than what is behind.
float4 ps_slab(VSOut i) : SV_TARGET {
    float wide = min(min(size.x, size.y) * 0.21, 30.0 * scale);
    Piece o = piece(i, wide);
    float x = saturate(o.depth / wide);
    float e = 1.0 - x;
    float s = e * e * (1.5 - 0.5 * e) * 0.93;
    float3 nrm = float3(o.n * s, sqrt(1.0 - s * s));
    float bend = 1.0 - nrm.z;
    float2 q = o.p - o.n * bend * min(o.m * 2.0, 64.0 * scale) - o.c * 0.05;
    float3 col = through(q, bend);
    float l = lum(frost(q));
    col = dye(col, l);

    float3 light = lerp(1.0, tint.rgb, 0.2);
    float up = dot(o.n, normalize(LAMP.xy));
    // The side away from the lamp is seen through more glass.
    col *= 1.0 - s * (0.34 - 0.2 * up);
    // Where the rounding ends, it lays a soft shade on the face.
    float on = saturate((o.depth - wide * 0.72) / (wide * 0.9));
    col *= 1.0 - 0.3 * (1.0 - on) * x * x * (0.55 + 0.45 * up);
    // The lamp in the rounding, and in the face as one slanting field.
    col += light * lamp(nrm, o.u, 0.80, 1.0) * s * 0.42;
    col += light * lamp(nrm, o.u, 0.50, 0.72) * (1.0 - s) * 0.085 * (1.0 - 0.5 * l);
    // What came in above leaves below.
    float gone = saturate(-up);
    col += lerp(tint.rgb, 1.0, 0.25) * gone * gone * e * e * x * 1.1 * (0.35 + 0.65 * saturate(o.u.x * 0.5 + 0.5));
    col += frost(o.p + o.n * 14.0 * scale) * pow(s, 5.0) * 0.4;
    return float4(done(o, col, l), 1.0);
}

// B: a drop: the surface curves from edge to edge, so everything behind it is bent, most of all at the rim.
float4 ps_drop(VSOut i) : SV_TARGET {
    float wide = min(min(size.x, size.y) * 0.3, 40.0 * scale);
    Piece o = piece(i, wide);
    float2 h = size * 0.5;
    // Something long is a rod: it only curves lengthwise near its ends.
    float2 reach = min(h, o.m * 2.2);
    float2 a = max(abs(o.c) - (h - reach), 0.0) / reach;
    float2 t = a * a * (1.6 - 0.6 * a) * (1.0 - 0.55 * (a * a).yx) * (o.c < 0.0 ? -1.0 : 1.0);
    float e = 1.0 - saturate(o.depth / wide);
    float2 tilt = t * 0.42 + o.n * e * e * e * 0.62;
    float len = min(length(tilt), 0.95);
    tilt *= len / max(length(tilt), 1e-4);
    float3 nrm = float3(tilt, sqrt(1.0 - len * len));
    float bend = 1.0 - nrm.z;
    float2 q = o.p - (o.c * 0.1 + t * min(o.m, 150.0 * scale) * 0.24 + o.n * e * e * e * min(o.m, 34.0 * scale));
    float3 col = through(q, bend);
    float l = lum(frost(q));
    col = dye(col, l);

    float3 light = lerp(1.0, tint.rgb, 0.2);
    // More glass towards the rim, so darker there.
    col *= 1.0 - 0.55 * len * len;
    col += light * lamp(nrm, o.u, 0.62, 0.98) * (0.05 + 0.25 * e * e) * (1.0 - 0.4 * l);
    col += light * lamp(nrm, o.u, 0.955, 1.0) * (0.10 + 0.3 * e);
    // Bundled on the side away from the lamp.
    float far = saturate(dot(tilt, float2(0.45, 0.9)));
    col += lerp(tint.rgb, 1.0, 0.2) * far * far * (0.35 + 0.5 * e);
    col += frost(o.p + o.n * 14.0 * scale) * pow(len, 5.0) * 0.6;
    return float4(done(o, col, l), 1.0);
}

// C: cast in a mould: a round lip, a sunken face, and the light that falls in above gathers at the bottom.
float4 ps_cast(VSOut i) : SV_TARGET {
    float wide = min(min(size.x, size.y) * 0.2, 22.0 * scale);
    Piece o = piece(i, wide * 1.8);
    float x = o.depth / wide;
    float s = cos(min(x, 1.0) * 3.1416) * (1.0 - smoothstep(0.75, 1.8, x)) * 0.86;
    float2 tilt = o.n * s - o.u * abs(o.u) * 0.16 * saturate(x - 0.6);
    float3 nrm = float3(tilt, sqrt(saturate(1.0 - dot(tilt, tilt))));
    float2 q = o.p - o.n * s * abs(s) * min(o.m, 34.0 * scale) + o.c * 0.05;
    float3 col = through(q, s * s);
    float l = lum(frost(q));
    col = dye(col, l);

    float3 light = lerp(1.0, tint.rgb, 0.2);
    float face = smoothstep(0.7, 1.7, x);
    // The lip throws a shadow into the hollow.
    float below = edge(o.lp + LAMP.xy * 22.0 * scale) + wide * 1.1;
    col *= 1.0 - 0.42 * face * smoothstep(-16.0 * scale, 6.0 * scale, below);
    col *= 1.0 - 0.3 * abs(s);
    col += light * lamp(nrm, o.u, 0.78, 1.0) * abs(s) * 0.5;
    col += light * lamp(nrm, o.u, 0.45, 0.80) * face * 0.06 * (1.0 - 0.5 * l);
    // It glows from within, most at the bottom.
    float low = saturate(o.u.y * 0.5 + 0.5);
    col += lerp(tint.rgb, 1.0, 0.15) * (0.10 * face + 0.34 * abs(s)) * low * low * low;
    col += frost(o.p + o.n * 14.0 * scale) * saturate(1.0 - x * 2.0) * 0.25;
    return float4(done(o, col, l), 1.0);
}
