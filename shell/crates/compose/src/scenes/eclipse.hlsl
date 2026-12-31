// What the other scenes of Eclipse share; it comes after `carousel.hlsl`. Here `hole` is a black disc on the screen, its
// middle and how large it is, and `world` says what each scene needs besides.
#define COUNT ((uint)lamp.w)
struct Lit { float4 pos : SV_POSITION; float2 q : TEXCOORD0; float3 P : TEXCOORD1; nointerpolation float3 hue : TEXCOORD2; nointerpolation uint i : TEXCOORD3; };

float3 white() { return lerp(lamp.rgb, 1.0, 0.68); }
float grain(float2 p) { return noise(p, 4096.0); }
// The colour of a window: also a dark one has some.
float3 hue(uint i) {
    if (i >= COUNT || more[i].w <= 0.0) return lamp.rgb;
    float3 c = 0.0; float all = 0.02;
    [loop] for (int k = 0; k < 24; k++) {
        float2 at = float2(frac(k * 0.618 + 0.11), (k + 0.5) / 24.0);
        float3 w = live.SampleLevel(samp, slot[i].xy + at * slot[i].zw, 0).rgb;
        float s = max(w.r, max(w.g, w.b)) - min(w.r, min(w.g, w.b));
        c += w * (0.03 + s * s); all += 0.03 + s * s;
    }
    c /= all;
    float g = dot(c, 0.3333);
    c = max(lerp(g, c, 1.9), 0.0);
    c = c / max(max(c.r, max(c.g, c.b)), 0.08) * 0.92;
    return lerp(lamp.rgb, lerp(c, lamp.rgb, 0.10), more[i].w);
}
Lit vs_whole(uint id : SV_VertexID) {
    Lit o;
    float2 c = float2((id << 1) & 2, id & 2) * 2.0 - 1.0;
    o.pos = float4(c, 0.0, 1.0);
    o.q = float2(c.x * wide, -c.y) * 0.5;
    o.P = 0.0; o.i = 0;
    o.hue = hue(world.w > 0.5 ? max(COUNT, 1) - 1 : 0);
    return o;
}
Lit window(uint id, uint i) {
    VSOut c = quad(id, i, 0.22, 0.0);
    Lit o;
    o.pos = c.pos; o.q = c.q; o.P = c.P; o.i = i; o.hue = hue(i);
    return o;
}
Lit vs_window(uint id : SV_VertexID, uint i : SV_InstanceID) { return window(id, i); }

// The light round a black disc. `a`: where on its edge, 0 to 1; `x`: how far from it; `f`: how many times finer.
float3 corona(float a, float x, float f) {
    x = max(x, 0.0);
    float r = 1.0 + x, l = log(r);
    float w = noise(float2(a * 7.0 * f, l * 1.3 - flow * 0.25), 7.0 * f) * 1.6;
    float fil = 0.50 * noise(float2(a * 41.0 * f + w, l * 1.7 - flow * 0.75), 41.0 * f)
              + 0.31 * noise(float2(a * 131.0 * f + w * 2.0, l * 2.2 - flow * 1.0), 131.0 * f)
              + 0.19 * noise(float2(a * 409.0 * f + w * 3.0, l * 2.0), 409.0 * f);
    fil = pow(fil, 3.2) * 7.5;
    float pet = pow(noise(float2(a * 9.0 * f + 0.5, flow * 0.22), 9.0 * f), 2.2) * 3.0;
    float breath = 1.0 + 0.10 * sin(flow * 3.1) + 0.05 * sin(flow * 7.3 + 1.0);
    float s = (pow(r, -5.2) * (0.10 + 1.25 * fil) + pet * fil * 0.62 * pow(r, -1.75)) * 0.70 * breath;
    return white() * (1.4 * exp(-x * 34.0) + 0.55 * exp(-x * 10.0) * (0.12 + fil)) + lerp(lamp.rgb, white(), exp(-x * 4.5) * 0.6) * s
         + float3(1.0, 0.22, 0.40) * exp(-x * 62.0) * 0.7;
}
float round_(float2 d) { return atan2(d.y, d.x) / (2.0 * PI) + 0.5; }
// The last pearl of the sun.
float pearl(float2 d, float s) {
    return exp(-dot(d, d) * 5200.0 / max(s, 0.05)) * 1.7 + exp(-length(d) * 24.0) * 0.5 * s + exp(-abs(d.y) * 300.0) * exp(-abs(d.x) * 6.5 / max(s, 0.05)) * 0.42;
}
float4 shown(float3 c, float2 P) {
    c = saturate(1.0 - exp(-c * 1.35));
    // Without it large dark places show steps.
    c += (hash(P * size.y) - 0.5) / 255.0;
    return float4(lerp(desktop(P, 4.4 * open_), c, saturate(open_ * 1.5)), 1.0);
}

// A window that is lit from the point `L`: the edge that is turned to it burns.
float4 lit_face(uint i, float2 q, float2 S, float px, float3 tone, float2 L) {
    float2 h = float2(length(rgt[i].xyz), length(dwn[i].xyz)), p = q * h;
    float d = box(p, h, 0.012), m = smoothstep(px, -px, d), front = more[i].z, lit = max(front, 0.75 * rgt[i].w);
    float2 to = L - S;
    // Along the window, however it stands.
    float2 u = normalize(float2(dot(to, normalize(rgt[i].xy + 1e-5)), dot(to, normalize(dwn[i].xy + 1e-5))) + 1e-5);
    float2 e = exp((abs(p) - h) * 90.0), n = normalize(sign(p) * e + 1e-6);
    float face = lerp(smoothstep(-0.35, 0.95, dot(n, u)), 1.0, front * 0.7);
    float shade = lerp(lerp(0.62, 1.10, smoothstep(-0.2, 1.1, dot(q, u) * 0.5 + 0.5)), 1.0, max(front, rgt[i].w));
    float3 c = glass(i, q, px * 2.0 / h) * more[i].y * shade, w = lerp(tone, white(), 0.70);
    c += w * (smoothstep(0.0035 + px, 0.0012, abs(d + 0.0022)) * (0.13 + 0.95 * face) + 0.20 * exp(min(d, 0.0) * 95.0) * face);
    d = max(d, 0.0);
    float halo = (exp(-d * 24.0) * 0.50 * lit + exp(-d * 90.0) * (0.18 + 0.30 * face)) * saturate((0.21 - d) / 0.08);
    return float4((c * m + (1.0 - m) * lerp(tone, white(), 0.30) * halo) * more[i].x, max(m, (1.0 - m) * halo * 0.6) * more[i].x);
}

// The light a window throws: its own picture drawn out into strands, to the middle of the disc and away from it. Three
// sheets each: from its upper and its lower edge, and from the one at the side of the sun.
Lit rays(uint id, uint inst, float near, float far) {
    Lit o;
    uint i = inst / 3, k = inst % 3;
    float2 c = float2(id & 1, id >> 1) * 2.0 - 1.0;
    float3 R = rgt[i].xyz, D = dwn[i].xyz;
    float3 e = mid[i].xyz + (k == 0 ? c.x * R - D : k == 1 ? c.x * R + D : c.x * D - (mid[i].x < 0.0 ? -R : R));
    float2 E = e.xy * focus / max(e.z, 0.05);
    float w = c.y < 0.0 ? near : far;
    float3 P = float3(hole.xy * (1.0 + w) + E - hole.xy, 1.0 + w);
    o.pos = float4(P.x * 2.0 / wide, -P.y * 2.0, 0.5 * P.z, P.z);
    o.q = float2(c.x, w);
    o.P = P; o.i = inst; o.hue = hue(i);
    return o;
}
// How bright a strand is while light runs along it.
float along_(float s, float seed) { float f = frac(s * 0.32 - flow * 0.62 + seed); return 0.60 + 2.2 * exp(-(1.0 - f) * 9.0) * smoothstep(1.0, 0.94, f); }
float4 strands(Lit o, float fade, float away) {
    uint i = o.i / 3, k = o.i % 3;
    float n = k == 2 ? 22.0 : 38.0, x = (o.q.x * 0.5 + 0.5) * n, wx = max(fwidth(x), 1e-4);
    float id = min(floor(x), n - 1.0), own = hash(float2(id, k + 3.0 + i)), t = o.q.y, way = abs(t);
    float body = pow(saturate(1.0 - abs(frac(x) - 0.5) * 2.0), 1.6) * 1.7 * (0.12 + 0.88 * own * own);
    float near = exp(-way * 5.0);
    body = lerp(body, 0.42, max(saturate(wx * 1.5 - 0.4), near * 0.5));
    float across = lerp((id + 0.5) / n, x / n, max(0.4, near)), deep = abs(frac(way * 0.21 - flow * 0.10 + own * 0.1) * 2.0 - 1.0) * 0.5;
    float2 uv = k == 0 ? float2(across, deep) : k == 1 ? float2(across, 1.0 - deep) : float2(mid[i].x < 0.0 ? 1.0 - deep : deep, across);
    float3 w = o.hue * 0.5;
    if (more[i].w > 0.0) {
        w = lerp(w, look(slot[i], saturate(uv), 0.10), more[i].w);
        float top = max(w.r, max(w.g, w.b)), g = dot(w, 0.3333);
        w = max(lerp(g, w, 1.7), 0.0) * (0.32 + 0.40 / (top + 0.32)) + o.hue * 0.16;
    }
    float2 S = (o.pos.xy / size - 0.5) * float2(wide, 1.0);
    float dark = smoothstep(0.0, 0.03, length(S - hole.xy) - hole.z), side = saturate(1.0 - pow(abs(o.q.x), 12.0));
    float all = body * along_(way, own) * exp(-way * (t < 0.0 ? away : fade)) * (1.0 + 1.0 * exp(-way * 14.0)) * dark * side;
    all *= more[i].x * hole.w * saturate(open_ * 1.6 - 0.4);
    return float4((1.0 - exp(-w * all)) * 0.9, 0.0);
}
