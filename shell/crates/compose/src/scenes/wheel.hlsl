// Corona wheel. `world.x`: how many steps the sun has turned, `world.y`: how far it still has to turn to be there.
float turned_() { return world.x * 0.47 - world.y; }
float4 ps_ground(Lit o) : SV_TARGET {
    float2 P = o.q, d = P - hole.xy;
    float px = 0.75 / size.y, r = length(d), x = r - hole.z, a = atan2(d.x, -d.y) + turned_();
    a = frac(a / (2.0 * PI) + 0.5);
    float3 c = stars(P, 46.0, 1.0) * 0.8 * smoothstep(0.08, 0.5, x);
    if (x > -0.004) c += corona(a, x / 0.40, 4.0) * 0.95;
    float in_ = min(x, 0.0);
    c = lerp(c, lamp.rgb * (0.050 * exp(in_ * 10.0) + 0.025 * exp(in_ * 5.0) * noise(float2(a * 420.0, r * 26.0), 420.0)), smoothstep(px, -px, x));
    return shown(c + lamp.rgb * 0.004, P);
}
#define FLAME 1000
// After the light of the windows come flames on the edge, three at the foot of every window that stands there.
Lit vs_throw(uint id : SV_VertexID, uint inst : SV_InstanceID) {
    if (inst < COUNT * 3) return rays(id, inst, -0.60, 6.0);
    uint n = inst - COUNT * 3, i = n / 3, k = n % 3;
    float2 c = float2(id & 1, id >> 1) * 2.0 - 1.0;
    float2 at = mid[i].xy * focus / max(mid[i].z, 0.05) - hole.xy, foot = (mid[i].xy + dwn[i].xy) * focus / max(mid[i].z, 0.05) - hole.xy;
    float own = hash(float2(k + 1.0, frac(slot[i].x * 7.3 + slot[i].y * 3.1) * 9.0 + 2.0)), half_ = length(rgt[i].xyz) * focus / max(mid[i].z, 0.05);
    float a = atan2(at.x, -at.y) + (k == 0 ? -1.0 : k == 1 ? 1.0 : 0.1) * (half_ + 0.012) / hole.z * lerp(0.75, 1.05, own);
    float tall = (0.045 + 0.05 * own) * (1.0 + 0.12 * sin(flow * 2.0 + own * 9.0)) * smoothstep(0.12, 0.05, length(foot) - hole.z);
    float2 up = float2(sin(a), -cos(a)), side = float2(-up.y, up.x);
    float2 p = hole.xy + up * (hole.z + (c.y * 0.5 + 0.5) * tall * 1.5) + side * c.x * tall * 1.5;
    Lit o;
    o.pos = float4(p.x * 2.0 / wide, -p.y * 2.0, 0.5, 1.0);
    o.q = float2(c.x, c.y * 0.5 + 0.5) * 1.5; o.P = float3(own, tall, more[i].x); o.hue = hue(i); o.i = FLAME;
    return o;
}
float4 ps_throw(Lit o) : SV_TARGET {
    if (o.i < FLAME) return strands(o, 1.2, 1.9);
    // An arch of fire, not quite round and never still.
    float2 q = o.q;
    q += (float2(grain(q * 3.0 + float2(flow * 0.9, o.P.x * 40.0)), grain(q * 3.0 + float2(40.0 * o.P.x, -flow * 0.8))) - 0.5) * 0.30 * saturate(q.y * 2.0);
    q.x += q.y * (o.P.x - 0.5) * 0.7;
    float e = abs(length(q * float2(1.5, 1.0)) - 0.85);
    float l = (0.030 / (e + 0.030)) * exp(-e * 5.0) * (0.45 + 1.1 * grain(q * 7.0 + float2(0.0, flow * 2.0))) * smoothstep(1.5, 1.2, max(abs(o.q.x), o.q.y)) * smoothstep(0.004, 0.03, o.P.y);
    return float4((1.0 - exp(-lerp(o.hue, float3(1.0, 0.55, 0.6), 0.22) * l * 1.6)) * o.P.z * hole.w * saturate(open_ * 1.6 - 0.4), 0.0);
}
float4 ps_face(Lit o) : SV_TARGET {
    float2 S = o.P.xy * focus / o.P.z;
    return lit_face(o.i, o.q, S, o.P.z * 0.75 / size.y / focus, o.hue, hole.xy);
}
