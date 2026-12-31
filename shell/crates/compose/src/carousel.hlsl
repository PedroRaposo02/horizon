// Alt+Tab as a scene. One full picture for what is around and behind the windows, then a quad for every window, all with
// premultiplied alpha. The camera is at 0 and looks along z, y goes down; on the screen, lengths are in its heights.
Texture2D screen_ : register(t0);   // the desktop as it was, with smaller ones of it
Texture2D live : register(t1);      // all windows as they are now, side by side
SamplerState samp : register(s0);

#define ROOM 14
cbuffer Params : register(b0) {
    float2 size;        // of the screen, in pixels
    float wide, open_;  // open_: how much of the scene there is
    float flow, at_, speed, focus;
    float4 lamp;        // the colour of light, and how many windows there are
    float4 hole;        // Orbit: where it is; how much is left when a window takes the screen
    float4 world;       // a step between two, the wall, the ring, how much the camera looks down
    float4 big;         // where the chosen window is once more, larger
    float4 mid[ROOM];   // middle; which it is, 0 to 1
    float4 rgt[ROOM];   // to its right edge; how near the pointer is
    float4 dwn[ROOM];   // to its lower edge; sharp
    float4 slot[ROOM];  // where it is in `live`
    float4 more[ROOM];  // there, light, chosen, seen
};
static const float PI = 3.14159265;

float hash(float2 p) { p = frac(p * float2(123.34, 456.21)); p += dot(p, p + 45.32); return frac(p.x * p.y); }
// `per`: after so many it begins again, across.
float noise(float2 p, float per) {
    float2 i = floor(p), f = p - i;
    f = f * f * (3.0 - 2.0 * f);
    float x0 = i.x - per * floor(i.x / per), x1 = i.x + 1.0 - per * floor((i.x + 1.0) / per);
    return lerp(lerp(hash(float2(x0, i.y)), hash(float2(x1, i.y)), f.x), lerp(hash(float2(x0, i.y + 1.0)), hash(float2(x1, i.y + 1.0)), f.x), f.y);
}
float thread(float d, float w, float px) { return smoothstep(w + px, max(w - px, 0.0), abs(d)) * min(1.0, (w + px) / (2.0 * px)); }

float3 desktop(float2 P, float soft) {
    float3 c = 0.0;
    float2 uv = P / float2(wide, 1.0) + 0.5, o = soft * 0.004 / float2(wide, 1.0);
    c += screen_.SampleLevel(samp, uv + o * float2(1.0, 0.4), soft).rgb;
    c += screen_.SampleLevel(samp, uv + o * float2(-0.4, 1.0), soft).rgb;
    c += screen_.SampleLevel(samp, uv + o * float2(-1.0, -0.4), soft).rgb;
    c += screen_.SampleLevel(samp, uv + o * float2(0.4, -1.0), soft).rgb;
    return c * 0.25;
}
float3 stars(float2 P, float n, float seed) {
    float2 g = P * n, i = floor(g), f = g - i;
    float h = hash(i + seed);
    if (h < 0.80) return 0.0;
    float2 o = 0.25 + 0.5 * float2(hash(i + seed + 7.1), hash(i + seed + 3.7));
    float s = hash(i + seed + 11.3), px = n / size.y;
    float d = length(f - o), r = 0.55 * px * (0.8 + 1.3 * s * s);
    float l = smoothstep(r + px, r, d) * (0.18 + 0.8 * s * s * s);
    return l * lerp(float3(0.75, 0.85, 1.0), lamp.rgb, step(0.72, hash(i + seed + 5.5)) * 0.8);
}

// Four looks at it, so that small letters do not crumble.
float3 look(float4 where_, float2 uv, float2 foot) {
    float2 n; live.GetDimensions(n.x, n.y);
    float2 edge = 0.75 / n, p = where_.xy + uv * where_.zw, d = foot * where_.zw * 0.25;
    float2 lo = where_.xy + edge, hi = where_.xy + where_.zw - edge;
    float3 c = 0.0;
    c += live.SampleLevel(samp, clamp(p + d * float2(1.0, 0.4), lo, hi), 0).rgb;
    c += live.SampleLevel(samp, clamp(p + d * float2(-0.4, 1.0), lo, hi), 0).rgb;
    c += live.SampleLevel(samp, clamp(p + d * float2(-1.0, -0.4), lo, hi), 0).rgb;
    c += live.SampleLevel(samp, clamp(p + d * float2(0.4, -1.0), lo, hi), 0).rgb;
    return c * 0.25;
}
float3 glass(uint i, float2 q, float2 foot) {
    float2 uv = q * 0.5 + 0.5;
    float3 bare = lerp(0.075, 0.03, uv.y) + lamp.rgb * 0.05 * (1.0 - uv.y);
    if (more[i].w <= 0.0) return bare;
    float3 w = look(slot[i], uv, foot);
    if (dwn[i].w > 0.0) w = lerp(w, look(big, uv, foot), dwn[i].w);
    return lerp(bare, w, more[i].w);
}
float box(float2 p, float2 h, float r) { float2 q = abs(p) - h + r; return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r; }

struct VSOut { float4 pos : SV_POSITION; float2 q : TEXCOORD0; float3 P : TEXCOORD1; nointerpolation uint i : TEXCOORD2; };
VSOut vs_all(uint id : SV_VertexID) {
    VSOut o;
    float2 c = float2((id << 1) & 2, id & 2) * 2.0 - 1.0;
    o.pos = float4(c, 0.0, 1.0);
    o.q = float2(c.x * wide, -c.y) * 0.5;
    o.P = 0.0; o.i = 0;
    return o;
}
VSOut quad(uint id, uint i, float2 rim, float3 off) {
    VSOut o;
    float2 c = float2(id & 1, id >> 1) * 2.0 - 1.0;
    // Room for its light and its shadow.
    o.q = c * (1.0 + rim / float2(length(rgt[i].xyz), length(dwn[i].xyz)));
    o.P = mid[i].xyz + off + o.q.x * rgt[i].xyz + o.q.y * dwn[i].xyz;
    float z = max(o.P.z, 0.05);
    o.pos = float4(o.P.x * focus * 2.0 / wide, -o.P.y * focus * 2.0, 0.5 * z, z);
    o.i = i;
    return o;
}
VSOut vs_card(uint id : SV_VertexID, uint i : SV_InstanceID) { return quad(id, i, 0.22, 0.0); }

// ---- Orbit

// The hole bends what is behind it, and with it the far side of its own disk: over and under it that is seen as well.
struct Ray { float3 p, v; float3 light; float dark; };
float3 fire(float t) { return lerp(lamp.rgb * lamp.rgb * 0.55, lerp(lamp.rgb, 1.0, saturate(t * 1.5 - 0.45)), saturate(t * 1.6)); }
Ray bend(float3 v, float rs) {
    Ray r;
    float3 p = -hole.xyz;
    r.light = 0.0; r.dark = 1.0;
    float out_ = 5.7 * rs, b = dot(p, v), c = dot(p, p) - out_ * out_, D = b * b - c;
    if (D <= 0.0 || rs < 0.004) { r.p = p; r.v = v; return r; }
    p += v * (-b - sqrt(D));
    float3 h = cross(p, v);
    float h2 = dot(h, h), hit = sqrt(h2) / rs;
    float3 n = normalize(float3(0.14, -0.94, -0.33));
    int seen = 0;
    float side = dot(p, n), inner = 2.55 * rs, outer = 5.5 * rs;
    [loop] for (int k = 0; k < 64; k++) {
        float R = length(p);
        if (R < rs) { r.dark = 0.0; break; }
        if (R > out_ * 1.01) break;
        // It is bent in the middle of every step: at its end, the disk would be made of stairs.
        float dt = max(0.05 * rs, 0.105 * (R - 0.6 * rs));
        float3 was = p, half_ = p + v * dt * 0.5;
        float Q = length(half_), fade = smoothstep(0.0, 1.0, (out_ - Q) / (3.2 * rs));
        v -= half_ * (1.5 * rs * h2 / (Q * Q * Q * Q * Q)) * fade * dt;
        p = half_ + v * dt * 0.5;
        float now = dot(p, n);
        if (now * side < 0.0 && seen < 2) {
            seen++;
            float3 x = lerp(was, p, side / (side - now));
            float rr = length(x);
            if (rr > inner && rr < outer) {
                float t = (rr - inner) / (outer - inner);
                float3 e1 = normalize(cross(n, float3(0.0, 0.0, 1.0))), e2 = cross(n, e1);
                float a = atan2(dot(x, e2), dot(x, e1)) / (2.0 * PI), w = 1.6 * pow(inner / rr, 1.5);
                float turn = a + flow * w * 0.35 + 0.25 / (0.3 + t);
                float g = 0.55 * noise(float2(turn * 9.0, t * 13.0), 9.0) + 0.45 * noise(float2(turn * 26.0, t * 34.0 + 5.0), 26.0);
                float rings = 0.72 + 0.28 * sin(t * 46.0 + 5.0 * noise(float2(turn * 5.0, t * 4.0), 5.0));
                float dens = smoothstep(0.0, 0.05, t) * pow(1.0 - t, 1.35) * (0.35 + 1.15 * g) * rings;
                // What comes towards us is brighter.
                float3 way = normalize(cross(n, x));
                float toward = pow(max(1.0 - 0.5 * dot(way, normalize(v)), 0.1), 2.6);
                float heat = saturate(pow(1.0 - t, 1.7) * (0.55 + 0.5 * g));
                r.light += r.dark * fire(heat) * dens * toward * 2.3;
                r.dark *= 1.0 - saturate(dens * 1.5);
            }
        }
        side = now;
    }
    // The light that went round it once.
    float ring = exp(-abs(hit - 2.63) * 42.0) * 0.9 + exp(-max(hit - 2.6, 0.0) * 1.7) * 0.16 * step(2.6, hit);
    r.light += lerp(lamp.rgb, 1.0, 0.45) * ring * max(r.dark, 0.0);
    r.p = p; r.v = normalize(v);
    return r;
}
float4 orbit_face(uint i, float2 q, float px) {
    float2 h = float2(length(rgt[i].xyz), length(dwn[i].xyz)), p = q * h;
    float rad = 0.035, d = box(p, h, rad), m = smoothstep(px, -px, d), lit = max(more[i].z, 0.6 * rgt[i].w);
    float3 c = glass(i, q, px * 2.0 / h) * more[i].y;
    // Lit by the disk, from where that is.
    float2 to = normalize(hole.xy - mid[i].xy + float2(0.0, -0.001));
    float edge = smoothstep(0.0035 + px, 0.0015, abs(d + 0.003)) + 0.28 * exp(-max(-d, 0.0) * 60.0), side = saturate(dot(normalize(p / h + 0.0001), to) * 0.6 + 0.5);
    c += lerp(lamp.rgb, 1.0, 0.3 * lit) * edge * (0.22 + 0.55 * side + 0.7 * lit) * lerp(more[i].y, 1.0, 0.35);
    float halo = exp(-max(d, 0.0) * 17.0) * 0.38 * lit * (0.35 + 0.65 * side);
    float shade = exp(-max(box(p - float2(0.0, 0.02), h, rad), 0.0) * 15.0) * 0.6;
    float fade = saturate((0.21 - d) / 0.08);
    float a = more[i].x;
    return float4((c * m + (1.0 - m) * lamp.rgb * halo * fade) * a, (m + (1.0 - m) * shade * fade) * a);
}
float4 over(float4 a, float4 b) { return a + b * (1.0 - a.a); }
float way(float3 p, float3 v, float3 up, float px, float half_) {
    float t = -dot(p, up) / dot(v, up);
    float3 x = p + v * t;
    if (t <= 0.0 || x.z * half_ < 0.0) return 0.0;
    float far = length(x), pz = (x.z + hole.z) * px / focus / max(abs(dot(v, up)), 0.1);
    float dash = smoothstep(0.02, 0.0, abs(frac(atan2(x.x, -x.z) / (2.0 * PI) * 72.0 - at_ * 6.0) - 0.5) - 0.40);
    return thread(far - world.z, 0.004, pz) * 0.55 + thread(far - world.z - 0.07, 0.022, pz) * 0.18 * dash;
}
float4 ps_orbit(VSOut o) : SV_TARGET {
    float2 P = o.q;
    float px = 0.75 / size.y;
    float3 rd = normalize(float3(P / focus, 1.0));
    float grow = open_ * (2.0 - open_);
    Ray r = bend(rd, 0.262 * grow * hole.w);
    float2 S = r.v.z > 0.05 ? r.v.xy / r.v.z * focus : P * 3.0;
    // Near the hole the sky is drawn round it.
    float3 real = desktop(S, 4.6 * open_), night = float3(0.006, 0.011, 0.028);
    float cloud = noise(S * 2.3 + 3.0, 512.0) * 0.6 + noise(S * 5.1 + 9.0, 512.0) * 0.4;
    float band = exp(-pow(dot(S, normalize(float2(0.42, 1.0))) * 2.6 + 0.35, 2.0));
    float3 sky = night + float3(0.020, 0.036, 0.085) * cloud * cloud * 1.8 + lerp(float3(0.05, 0.07, 0.13), lamp.rgb * 0.16, 0.45) * band * cloud * cloud;
    sky += (stars(S, 34.0, 1.0) + stars(S * 1.03, 74.0, 21.0) * 0.6) * (0.65 + band);
    sky += real * 0.075;
    float3 back = lerp(real, sky, open_);
    // The way the windows take, before the hole and behind it, and those of them that are behind it.
    float3 up = float3(0.0, -cos(world.w), -sin(world.w)), start = r.p + hole.xyz;
    back += lamp.rgb * (way(-hole.xyz, rd, up, px, -1.0) * 0.8 + way(r.p, r.v, up, px, 1.0) * 0.4) * open_ * hole.w;
    float4 w = 0.0;
    [loop] for (int i = 0; i < (int)lamp.w; i++) {
        if (mid[i].z < hole.z) break;
        float3 n = cross(rgt[i].xyz, dwn[i].xyz);
        float k = dot(mid[i].xyz - start, n) / dot(r.v, n);
        if (k <= 0.0) continue;
        float3 x = start + r.v * k - mid[i].xyz;
        float2 q = float2(dot(x, rgt[i].xyz) / dot(rgt[i].xyz, rgt[i].xyz), dot(x, dwn[i].xyz) / dot(dwn[i].xyz, dwn[i].xyz));
        w = over(orbit_face(i, q, mid[i].z * px / focus), w);
    }
    // Its light, on everything around.
    float D = length(P - hole.xy * focus / hole.z);
    back += lamp.rgb * 0.055 * exp(-D * 4.0) * grow * hole.w;
    back = lerp(back, 1.0 - exp(-back * 1.3), open_);
    float3 c = (back * (1.0 - w.a) + w.rgb) * r.dark;
    c = 1.0 - (1.0 - saturate(c)) * exp(-r.light * 1.3);
    return float4(c, 1.0);
}

// ---- Cockpit

float ring3(float3 rd, float3 c, float3 n, float R, float ticks, float turn, float px, out float tick) {
    float t = dot(c, n) / dot(rd, n);
    tick = 0.0;
    if (t <= 0.0) return 0.0;
    float3 x = rd * t - c;
    float r = length(x), pz = t * px / focus / max(abs(dot(rd, n)), 0.12);
    float3 e1 = normalize(cross(n, float3(0.0, 1.0, 0.02))), e2 = cross(n, e1);
    float a = frac(atan2(dot(x, e2), dot(x, e1)) / (2.0 * PI) + turn) * ticks;
    float near = abs(frac(a + 0.5) - 0.5) / ticks * 2.0 * PI * R, tall = fmod(floor(a + 0.5), 5.0) < 0.5 ? 0.055 : 0.026;
    tick = smoothstep(0.0015 + pz, 0.0015, near) * step(R, r) * step(r, R + tall);
    return thread(r - R, 0.0022, pz) + 0.35 * thread(r - R - 0.075, 0.001, pz);
}
float2 turned(float2 p, float a) { float s, c; sincos(a, s, c); return float2(p.x * c - p.y * s, p.x * s + p.y * c); }
float4 ps_cockpit(VSOut o) : SV_TARGET {
    float px = 0.75 / size.y;
    // The ship leans into the turn.
    float2 P = o.q, T = turned(P, clamp(speed * 0.022, -0.16, 0.16));
    float3 rd = normalize(float3(T / focus, 1.0));
    float3 real = desktop(P, 4.2 * open_);
    float az = atan2(rd.x, rd.z) * 180.0 / PI + at_ * 24.0, el = -asin(rd.y) * 180.0 / PI, deg = 57.3 * px / focus * dot(rd, float3(0, 0, 1));
    float3 c = lerp(float3(0.012, 0.020, 0.027), float3(0.020, 0.034, 0.044), saturate(0.5 - P.y)) + dot(real, 0.333) * float3(0.05, 0.065, 0.075);
    c += (stars(float2(az, el) / 24.0, 20.0, 2.0) + 0.5 * stars(float2(az, el) / 24.0, 43.0, 9.0)) * 0.8;
    float2 g = abs(frac(float2(az, el) / 8.0 + 0.5) - 0.5) * 8.0, G = abs(frac(float2(az, el) / 24.0 + 0.5) - 0.5) * 24.0;
    float2 cs = float2(max(cos(el / 57.3), 0.2), 1.0);
    float grid = max(thread(g.x * cs.x, 0.012, deg), thread(g.y, 0.012, deg)) * 0.07 + max(thread(G.x * cs.x, 0.03, deg), thread(G.y, 0.03, deg)) * 0.16;
    float cross_ = (thread(G.x * cs.x, 0.05, deg) * step(G.y, 1.1) + thread(G.y, 0.05, deg) * step(G.x * cs.x, 1.1)) * 0.55;
    float3 cold = float3(0.62, 0.78, 0.86);
    c += cold * (grid + cross_ * 0.6);
    // The gimbals round the target.
    float k = open_ * hole.w, a = at_ * 0.9 + 0.35, b;
    float3 m = float3(0.0, -0.05, 2.75);
    float l = ring3(rd, m, normalize(float3(sin(a) * 0.55, 0.30 * cos(a), 1.0)), 1.02, 72.0, at_ / 9.0, px, b) + b * 0.8;
    c += lamp.rgb * l * 0.75 * k;
    l = ring3(rd, m, normalize(float3(-0.45 * cos(a * 0.7), sin(a * 0.7) * 0.8 + 0.25, 1.0)), 1.18, 60.0, -at_ / 6.0, px, b) + b * 0.7;
    c += cold * l * 0.38 * k;
    l = ring3(rd, m, normalize(float3(0.12 * sin(a), -1.0, 0.24 + 0.1 * cos(a))), 1.34, 90.0, at_ / 15.0, px, b) + b * 0.7;
    c += cold * l * 0.30 * k;
    // The frame of the window we look through.
    float2 A = float2(abs(P.x), P.y);
    float hw = wide * 0.5;
    float strut = max(dot(A - float2(hw - 0.30, -0.5), normalize(float2(0.62, -1.0))), dot(A - float2(hw - 0.25, 0.5), normalize(float2(0.70, 1.0))));
    strut = max(strut, max(A.x - hw + 0.012, abs(P.y) - 0.488));
    float metal = smoothstep(-px, px, strut);
    float3 plate = float3(0.030, 0.037, 0.043) * (1.0 + 0.5 * noise(P * float2(9.0, 260.0), 4096.0)) + 0.05 * smoothstep(0.012, 0.0, strut);
    c = lerp(c * (1.0 - 0.35 * smoothstep(-0.10, 0.0, strut)), plate, metal) + lamp.rgb * 0.35 * thread(strut + 0.010, 0.0008, px);
    return float4(lerp(real, saturate(c), saturate(open_ * 1.4) * lerp(1.0, 1.0, hole.w)), 1.0);
}
float4 cockpit_face(uint i, float2 q, float px) {
    float2 h = float2(length(rgt[i].xyz), length(dwn[i].xyz)), p = q * h;
    float lit = more[i].z, near = rgt[i].w;
    // Cut corners.
    float2 e = abs(p) - h;
    float cut = 0.045, d = max(max(e.x, e.y), (e.x + e.y + cut) * 0.7071), m = smoothstep(px, -px, d);
    float3 c = glass(i, q, px * 2.0 / h), cold = float3(0.62, 0.78, 0.86);
    // What is not locked is only an echo on the screen of the ship.
    float g = dot(c, float3(0.3, 0.55, 0.15)), hot = saturate(lit * 1.3 + near * 0.8);
    float lines = 0.86 + 0.14 * sin(p.y / px * 0.9);
    float3 echo = (g * 0.85 + 0.05) * lerp(cold, lamp.rgb, 0.25) * lines;
    c = lerp(lerp(echo, c, 0.38), c, hot) * more[i].y;
    float line_ = thread(d + 0.003, 0.0022, px);
    c = lerp(c, lerp(cold * 0.55, lamp.rgb, max(lit, near)), line_ * 0.9);
    float shade = exp(-max(d, 0.0) * 20.0) * 0.55, fade = saturate((0.2 - d) / 0.08), a = more[i].x;
    // The corners of an echo, a little outside of it.
    float2 u = abs(p) - h - 0.030;
    float corner = max(thread(u.x, 0.0028, px) * step(u.y, 0.003), thread(u.y, 0.0028, px) * step(u.x, 0.003)) * step(-0.075, u.x) * step(-0.075, u.y) * (1.0 - lit);
    float3 far = lerp(cold * 0.6, lamp.rgb, near) * corner;
    return float4((c * m + (1.0 - m) * far) * a, max(m, (1.0 - m) * max(shade * fade, corner)) * a);
}

// ---- Eclipse

// How bright a strand is while light runs along it, outwards. `s`: how far along.
float runs(float s, float seed) { float f = frac(s * 0.32 - flow * 0.62 + seed); return 0.55 + 1.7 * exp(-(1.0 - f) * 9.0) * smoothstep(1.0, 0.94, f) * 1.5; }
float sun() { return lerp(0.02, 0.305, open_ * (2.0 - open_)) * lerp(1.7, 1.0, hole.w); }
float4 ps_eclipse(VSOut o) : SV_TARGET {
    float px = 0.75 / size.y;
    float2 P = o.q, C = float2(0.0, 0.004);
    float3 real = desktop(P, 4.4 * open_), white = lerp(lamp.rgb, 1.0, 0.62);
    float2 d = (P - C) / focus;
    float r = length(P - C), a = atan2(P.y - C.y, P.x - C.x) / (2.0 * PI) + 0.5;
    // The moon before its sun, whose light breathes and turns.
    float R = sun(), e = r - R, breath = 1.0 + 0.16 * sin(flow * 3.1) + 0.07 * sin(flow * 7.3 + 1.0);
    float rays = 0.5 * noise(float2(a * 11.0 + flow * 0.22, 1.7 + flow * 0.5), 11.0) + 0.3 * noise(float2(a * 37.0 - flow * 0.5, 5.0 + flow * 0.8), 37.0) + 0.2 * noise(float2(a * 140.0 + flow, 9.0), 140.0);
    float corona = exp(-max(e, 0.0) * 9.5 / breath) * (0.24 + 0.85 * rays * rays) + exp(-max(e, 0.0) * 62.0) * 0.95;
    float shaft = pow(rays, 3.0) * exp(-max(e, 0.0) * 2.6 / breath) * 0.75;
    float3 c = (white * corona + lamp.rgb * (shaft + 0.06 * exp(-max(e, 0.0) * 3.2))) * step(0.0, e + px);
    float moon = smoothstep(px, -px, e);
    // Shelves without an end: walls beside walls, floors under floors, all of light. They drift towards us.
    float3 net = 0.0;
    float z0 = 2.6 + world.x * 0.5 - (at_ + flow * 0.42) * world.x;
    [loop] for (int k = 0; k < 3; k++) {
        float X = world.y * (1.0 + 1.05 * k) + 0.36, Y = 0.62 + 1.24 * k;
        float t = X / max(abs(d.x), 1e-4), s = Y / max(abs(d.y), 1e-4);
        float weak = 1.0 / (1.0 + 1.1 * k);
        float pz = t * px / focus;
        if (t < 40.0) {
            float2 q = float2(d.y * t + 0.62, t - z0);
            float post = thread((frac(q.y / world.x + 0.5) - 0.5) * world.x, 0.0035, pz * max(1.0, 1.0 / max(abs(d.x), 0.05) * 0.8));
            float beam = thread((frac(q.x / 1.24 + 0.5) - 0.5) * 1.24, 0.004, pz);
            float n = floor(q.y / world.x + 0.5), some = 0.25 + 0.75 * pow(hash(float2(n, k + 3.0)), 2.0);
            float depth = exp(-t * 0.10);
            net += (lamp.rgb * post * some * runs(abs(d.y) * t, hash(float2(n, 9.0 + k))) * 0.6 + white * beam * runs(-t, hash(float2(floor(q.x / 1.24 + 0.5), 4.0 + k + (d.x > 0.0 ? 7.0 : 0.0)))) * 0.42) * depth * weak;
            // Books of light on the shelves.
            float v = frac(q.y / 0.082), id = floor(q.y / 0.082), up = frac(q.x / 1.24);
            float b = hash(float2(id, floor(q.x / 1.24) + 17.0 * k + (d.x > 0.0 ? 5.0 : 0.0)));
            float pw = pz / 0.082 * max(1.0, 1.0 / max(abs(d.x), 0.05) * 0.8);
            net += lamp.rgb * step(0.55, b) * smoothstep(0.5, 0.1, abs(v - 0.5)) * saturate(0.6 / max(pw, 0.05) * 0.12) * pow(up, 2.0) * 0.16 * b * (1.0 + 0.8 * sin(flow * 4.0 + b * 40.0)) * depth * weak;
        }
        pz = s * px / focus;
        if (s < 40.0) {
            float2 q = float2(d.x * s, s - z0);
            float rail = thread((frac(q.x / 0.405 + 0.5) - 0.5) * 0.405, 0.0028, pz);
            float bar = thread((frac(q.y / world.x + 0.5) - 0.5) * world.x, 0.003, pz * max(1.0, 1.0 / max(abs(d.y), 0.05) * 0.8));
            float n = floor(q.x / 0.405 + 0.5), some = 0.2 + 0.8 * pow(hash(float2(n, k + 31.0)), 2.0);
            net += (white * rail * some * runs(-s, hash(float2(n, k + 13.0 + (d.y > 0.0 ? 5.0 : 0.0)))) * 0.5 + lamp.rgb * bar * 0.22) * exp(-s * 0.10) * weak;
        }
    }
    // Where they meet there is only light, and the moon hides that.
    c += net * (0.36 + 0.85 * exp(-max(e, 0.0) * 3.0)) * saturate(open_ * 1.5 - 0.2);
    c += lamp.rgb * 0.006 + real * 0.02;
    c = lerp(c, 0.0, moon);
    // Its last pearl.
    float2 g = P - C - R * normalize(float2(0.62, -0.78));
    float pearl = exp(-dot(g, g) * 5200.0) * 1.6 + exp(-length(g) * 26.0) * 0.5 + exp(-abs(g.y) * 260.0) * exp(-abs(g.x) * 9.0) * 0.3;
    c += white * pearl * breath * hole.w * smoothstep(0.5, 1.0, open_);
    c = saturate(1.0 - exp(-c * 1.35));
    return float4(lerp(real, c, saturate(open_ * 1.5)), 1.0);
}

// The light that a window throws into the shelves: its own picture, drawn out into strands. Four sheets each: up and down
// in its own plane, over it and under it into the depth, and beside it.
VSOut vs_light(uint id : SV_VertexID, uint inst : SV_InstanceID) {
    VSOut o;
    uint i = inst / 4, k = inst % 4;
    float2 c = float2(id & 1, id >> 1) * 2.0 - 1.0;
    float3 R = rgt[i].xyz, D = dwn[i].xyz;
    if (k == 0) {
        o.q = float2(c.x, c.y * (1.0 + 3.2 / length(D)));
        o.P = mid[i].xyz + o.q.x * R + o.q.y * D;
    } else {
        float w = c.y < 0.0 ? -(mid[i].z - abs(R.z) - 0.42) : 9.0;
        o.q = float2(c.x, w);
        o.P = mid[i].xyz + float3(0.0, 0.0, w) + (k == 1 ? c.x * R - D : k == 2 ? c.x * R + D : c.x * D - sign(mid[i].x + 1e-5) * R);
    }
    float z = max(o.P.z, 0.05);
    o.pos = float4(o.P.x * focus * 2.0 / wide, -o.P.y * focus * 2.0, 0.5 * z, z);
    o.i = inst;
    return o;
}
float4 ps_light(VSOut o) : SV_TARGET {
    uint i = o.i / 4, k = o.i % 4;
    float h = length(dwn[i].xyz), n = k == 3 ? 17.0 : 34.0, x = (o.q.x * 0.5 + 0.5) * n, wx = max(fwidth(x), 1e-4);
    float t = k == 0 ? (abs(o.q.y) - 1.0) * h : o.q.y;
    if (k == 0 && t < 0.0) discard;
    float id = min(floor(x), n - 1.0), own = hash(float2(id, k + 3.0)), way = t < 0.0 ? -t * 1.5 : t;
    float body = pow(saturate(1.0 - abs(frac(x) - 0.5) * 2.0), 1.6);
    // Close to the window it is still a reflection of it, and further off only light.
    float near = k == 3 ? 0.0 : exp(-way * (k == 0 ? 2.0 : 4.0));
    body = lerp(0.06 + 1.5 * body * (0.25 + 0.75 * own), 0.5, max(saturate(wx * 1.5 - 0.4), near * 0.7));
    // Every strand breaks it a little differently.
    float bend_ = (own - 0.5) * 0.055 * (1.0 - near) + 0.012 * sin(flow * 3.0 + id * 1.7), across = lerp((id + 0.5) / n, x / n, max(0.45, near)) + bend_;
    float along = (k == 0 ? way * 0.42 / h : way * 0.42) - flow * 0.16 + (own - 0.5) * 0.10 * (1.0 - near);
    along = abs(frac(along * 0.5) * 2.0 - 1.0);
    if (k == 1 || (k == 0 && o.q.y < 0.0)) along = 1.0 - along;
    float2 uv = k == 3 ? float2(mid[i].x > 0.0 ? along : 1.0 - along, across) : float2(across, along);
    float3 bare = lamp.rgb * 0.35;
    float3 w = bare;
    if (more[i].w > 0.0) {
        float2 smear = k == 3 ? float2(0.06, 0.012) : float2(0.012, 0.06);
        w = lerp(bare, look(slot[i], saturate(uv), smear * 4.0 * (1.0 - 0.75 * near)), more[i].w);
    }
    // Also a dark window has a colour.
    float top = max(w.r, max(w.g, w.b)), g = dot(w, 0.3333);
    w = max(lerp(g, w, 1.8), 0.0) * (0.30 + 0.42 / (top + 0.32)) + lamp.rgb * 0.035;
    float far = k == 0 ? exp(-way * 0.75) : exp(-way * 0.42) * 0.72;
    if (k == 3) far *= 0.8 * saturate(abs(mid[i].x) * 3.0 - 0.2);
    // Where it leaves the window it burns.
    far *= 1.0 + 1.1 * exp(-way * 16.0);
    if (more[i].z > 0.0) far *= lerp(1.0, 0.62, more[i].z);
    float2 S = o.P.xy * focus / max(o.P.z, 0.05);
    float e = length(S - float2(0.0, 0.004)) - sun(), dark = smoothstep(0.0, 0.035, e) * smoothstep(0.05, 0.7, o.P.z);
    float all = body * far * runs(way, own) * dark * more[i].x * lerp(0.75, 1.0, more[i].y) * hole.w * saturate(open_ * 1.6 - 0.4);
    return float4((1.0 - exp(-w * all * 1.3)) * 0.9, 0.0);
}
float4 ps_copy(VSOut o) : SV_TARGET { return float4(screen_.SampleLevel(samp, o.q / float2(wide, 1.0) + 0.5, 0).rgb, 1.0); }
float4 eclipse_face(uint i, float2 q, float px) {
    float2 h = float2(length(rgt[i].xyz), length(dwn[i].xyz)), p = q * h;
    float d = box(p, h, 0.012), m = smoothstep(px, -px, d), lit = max(more[i].z, 0.7 * rgt[i].w);
    float3 c = glass(i, q, px * 2.0 / h) * more[i].y, white = lerp(lamp.rgb, 1.0, 0.62);
    float a = more[i].x;
    // The light comes from behind the middle: the edge that is turned to it burns.
    float side = saturate(0.5 - 0.5 * sign(mid[i].x) * q.x) * (1.0 - more[i].z) + more[i].z;
    c += white * (smoothstep(0.004 + px, 0.0015, abs(d + 0.003)) + 0.25 * exp(-max(-d, 0.0) * 70.0)) * (0.16 + 0.9 * side * side);
    c += lamp.rgb * 0.18 * side * exp(-max(-d, 0.0) * 9.0) * (1.0 - more[i].z);
    float halo = (exp(-max(d, 0.0) * 24.0) * 0.55 * lit + exp(-max(d, 0.0) * 80.0) * 0.22 * side) * saturate((0.21 - d) / 0.08);
    return float4((c * m + (1.0 - m) * lerp(lamp.rgb, white, 0.4) * halo) * a, max(m, (1.0 - m) * halo * 0.6) * a);
}

float4 ps_orbit_card(VSOut o) : SV_TARGET {
    if (mid[o.i].z >= hole.z) discard;
    return orbit_face(o.i, o.q, o.P.z * 0.75 / size.y / focus);
}
float4 ps_cockpit_card(VSOut o) : SV_TARGET { return cockpit_face(o.i, o.q, o.P.z * 0.75 / size.y / focus); }
float4 ps_eclipse_card(VSOut o) : SV_TARGET { return eclipse_face(o.i, o.q, o.P.z * 0.75 / size.y / focus); }
