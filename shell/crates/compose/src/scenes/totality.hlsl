// Totality. The sun is the first window; the moon (`hole`) goes over it. `world`: how dark it is, half of the window's
// width and height, and whether it is on its way to its own place: then it comes last.
#define SUN_Y (-0.200 * hole.z / 0.440)
#define SHORE (0.128 * hole.z / 0.440)
float3 sky(float2 P, float3 tone) {
    float2 d = P - float2(0.0, SUN_Y);
    float dark = world.x, e = length(d) - hole.z, b = box(d, world.yz, 0.02);
    // By day the light stands round the window, in the dark round the moon.
    float x = lerp(b / 0.30, e / 0.42, dark);
    float3 c = corona(round_(d), x, 1.0) * lerp(0.72, 1.20, dark) * smoothstep(-0.06, 0.0, x);
    c *= lerp(1.0, tone * 1.1 + 0.25, 0.55 * saturate(0.3 + x));
    c += stars(P, 44.0, 1.0) * (0.5 + 0.5 * dark);
    // At noon the sun sets all round.
    float up = max(SHORE - P.y, 0.0);
    float cloud = 0.5, low = smoothstep(0.40, 0.25, up);
    if (low > 0.0) cloud = lerp(0.5, 0.6 * grain(P * float2(2.2, 16.0) + float2(flow * 0.10 + 50.0, 50.0)) + 0.4 * grain(P * float2(6.0, 46.0) + 90.0), low);
    c += (float3(1.0, 0.36, 0.10) * exp(-up * 19.0) * 1.25 + float3(0.9, 0.14, 0.36) * exp(-up * 8.0) * 0.34 + lamp.rgb * 0.05 * exp(-up * 3.0)) * (0.45 + cloud) * (0.62 + 0.75 * dark);
    if (up > 0.06) return c;
    float hills = SHORE - 0.010 - 0.024 * grain(float2(P.x * 5.0 + 60.0, 1.0)) - 0.011 * grain(float2(P.x * 22.0 + 90.0, 4.0));
    return c * lerp(0.03, 1.0, smoothstep(hills + 0.002, hills - 0.002, P.y));
}
float4 ps_ground(Lit o) : SV_TARGET {
    float2 P = o.q;
    float3 c;
    if (P.y < SHORE) c = sky(P, o.hue);
    else {
        // The sea: the same once more, drawn out and restless.
        float z = P.y - SHORE;
        float w = grain(float2(P.x * 7.0 / (z + 0.10) * 0.3 + 40.0, 2.4 / (z + 0.035) + flow * 1.6)) - 0.5, v = grain(float2(P.x * 26.0 + 70.0, 7.0 / (z + 0.04) - flow * 2.2)) - 0.5;
        float2 q = float2(P.x + (w * 0.10 + v * 0.05) * saturate(z * 6.0), SHORE - z * 1.25 - 0.014 + (w + v) * z * 0.25);
        float2 d = q - float2(0.0, SUN_Y);
        float b = lerp(max(box(d, world.yz, 0.02), 0.0) / 0.30, abs(length(d) - hole.z) / 0.30, world.x);
        float up = max(SHORE - q.y, 0.0);
        c = lerp(lamp.rgb, o.hue, 0.65) * exp(-b * 3.0) * lerp(0.50, 0.85, world.x) + (float3(1.0, 0.36, 0.10) * exp(-up * 11.0) * 0.75 + float3(0.9, 0.14, 0.36) * exp(-up * 5.0) * 0.22) * (0.5 + 0.8 * world.x);
        c *= (0.45 + 1.1 * (w + v + 0.5) * saturate(z * 9.0 + 0.3)) * exp(-z * 2.4) * 0.9;
        c += float3(1.0, 0.42, 0.16) * exp(-z * 90.0) * 0.55 * (0.5 + world.x);
    }
    return shown(c, P);
}

#define MOON 99
// The window in front, then the moon, then the others.
Lit vs_face(uint id : SV_VertexID, uint n : SV_InstanceID) {
    uint first = min(1, COUNT);
    if (n != first) return window(id, n > first ? n - 1 : n);
    float2 c = float2(id & 1, id >> 1) * 2.0 - 1.0, p = hole.xy + c * (hole.z + 0.30);
    Lit o;
    o.pos = float4(p.x * 2.0 / wide, -p.y * 2.0, 0.5, 1.0);
    o.q = p; o.P = 0.0; o.i = MOON; o.hue = hue(world.w > 0.5 ? max(COUNT, 1) - 1 : 0);
    return o;
}
float4 moon(float2 P, float3 tone) {
    float2 d = P - hole.xy, u = d / max(length(d), 1e-4);
    float px = 0.75 / size.y, x = length(d) - hole.z, m = smoothstep(px, -px, x), in_ = min(x, 0.0), side = hole.x > 0.0 ? -1.0 : 1.0;
    float there = saturate(open_ * 3.0) * saturate(1.0 - 3.0 * (1.0 - hole.w));
    // Most of it is as good as black, and that is a lot of the screen.
    if (x < -0.32) return float4(1.0 - exp(-lamp.rgb * 0.0034), 1.0) * there;
    float near = lerp(exp(-(1.0 - u.x * side) * 3.2), 1.0, world.x), far = abs(hole.x) / (world.y + hole.z);
    float3 l = lerp(tone, 1.0, 0.65);
    float land = 0.5;
    if (in_ > -0.16) land = lerp(0.5, 0.6 * grain(d * 9.0 + 50.0) + 0.4 * grain(d * 28.0 + 90.0), smoothstep(-0.16, -0.10, in_));
    float3 c = lamp.rgb * 0.010 * land * land + l * (exp(in_ * 170.0) * 0.95 + exp(in_ * 34.0) * 0.11) * near + tone * 0.05 * near * land * exp(in_ * 6.0);
    float3 out_ = l * (0.0014 / (abs(x) + 0.0014)) * exp(-abs(x) * 55.0) * near * (1.0 - m);
    // The pearl: small where it waits, and bright just before and after the dark.
    float s = 0.62 * smoothstep(0.90, 0.985, far) + 1.35 * exp(-pow((far - 0.20) / 0.09, 2.0));
    float turn = -0.42 * smoothstep(0.95, 0.6, far);
    float3 g = l * pearl(d - hole.z * float2(side * cos(turn), sin(turn)), s) * smoothstep(0.0, 0.2, s) * smoothstep(0.30, 0.16, x);
    c = 1.0 - exp(-(c * m + out_ + g) * 1.35);
    return float4(c, m) * there;
}
float4 ps_face(Lit o) : SV_TARGET {
    if (o.i == MOON) return moon(o.q, o.hue);
    float px = o.P.z * 0.75 / size.y / focus;
    float2 h = float2(length(rgt[o.i].xyz), length(dwn[o.i].xyz)), S = o.P.xy * focus / o.P.z;
    float4 c = lit_face(o.i, o.q, S, px, o.hue, float2(more[o.i].z > 0.5 ? hole.x : 0.0, SUN_Y));
    // It stands at the water, and once more in it.
    float z = (o.q.y - 1.0) * h.y - 0.008;
    if (more[o.i].z < 0.5 && z > 0.0 && z < 0.12 && abs(o.q.x) < 1.0) {
        float2 q = float2(o.q.x + (grain(float2(o.q.x * 9.0 + 40.0, z * 190.0 + flow * 2.0)) - 0.5) * z * 0.7, 1.0 - 2.0 * z / (2.0 * h.y) * 1.2);
        float a = 0.50 * pow(1.0 - z / 0.12, 1.7) * more[o.i].x * smoothstep(1.0, 0.985, abs(o.q.x)) * step(-1.0, q.y);
        c = c * (1.0 - a) + float4(glass(o.i, clamp(q, -1.0, 1.0), 0.03) * more[o.i].y * a, a);
    }
    return c;
}
