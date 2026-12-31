// Fourth wall. `world.x`: how many steps the cube has turned, `world.y`: how far it still has to unfold.
float4 ps_ground(Lit o) : SV_TARGET {
    float2 P = o.q, d = P - hole.xy;
    float px = 0.75 / size.y, r = length(d), x = r - hole.z;
    float3 c = corona(round_(d), x / (hole.z * 0.72), 1.0) * 0.80;
    // Walls beside walls and floors under floors, all of light.
    float3 net = 0.0;
    [loop] for (int k = 0; k < 2; k++) {
        float weak = 1.0 / (1.0 + 1.4 * k), t = (1.02 + 1.0 * k) / max(abs(d.x), 1e-4), s = (0.66 + 1.0 * k) / max(abs(d.y), 1e-4);
        float turn = world.x * sign(d.x) * 1.28;
        if (t < 24.0) {
            float2 q = float2(d.y * t + 0.5, t + flow * 0.62 + turn);
            float pz = t * px, id = floor(q.y / 0.32 + 0.5);
            float post = thread((frac(q.y / 0.32 + 0.5) - 0.5) * 0.32, 0.0032, pz * max(1.0, 0.8 / max(abs(d.x), 0.05)));
            float beam = thread(frac(q.x) - 0.5, 0.0035, pz);
            net += (lamp.rgb * post * (0.15 + 0.85 * hash(float2(id - 512.0 * floor(id / 512.0), k + 3.0))) * along_(abs(d.y) * t, hash(float2(id, 9.0))) * 0.62 + white() * beam * along_(-t, 0.3 * k) * 0.34) * exp(-t * 0.13) * weak;
        }
        if (s < 24.0) {
            float2 q = float2(d.x * s, s + flow * 0.62);
            float pz = s * px, id = floor(q.x / 0.30 + 0.5);
            float rail = thread((frac(q.x / 0.30 + 0.5) - 0.5) * 0.30, 0.0028, pz);
            float bar = thread((frac(q.y / 0.32 + 0.5) - 0.5) * 0.32, 0.0026, pz * max(1.0, 0.8 / max(abs(d.y), 0.05)));
            net += (lamp.rgb * rail * (0.15 + 0.85 * hash(float2(id, k + 31.0))) * along_(-s, hash(float2(id, k + 5.0))) * 0.58 + lamp.rgb * bar * 0.12) * exp(-s * 0.13) * weak;
        }
    }
    c += net * (0.30 + 0.75 * exp(-max(x, 0.0) * 4.5)) * saturate(open_ * 1.5 - 0.2) + lamp.rgb * 0.006;
    c = lerp(c, lamp.rgb * 0.030 * exp(min(x, 0.0) * 14.0), smoothstep(px, -px, x));
    c += white() * pearl(d - hole.z * normalize(float2(0.62, -0.78)), 0.55) * hole.w * smoothstep(0.5, 1.0, open_);
    return shown(c, P);
}

// A corner of the cube on the screen, and how near it is.
float3 corner(uint n) {
    float4 v = float4(n & 1, (n >> 1) & 1, (n >> 2) & 1, (n >> 3) & 1) * 2.0 - 1.0;
    float s, c, k;
    sincos(world.x * PI * 0.5 + 0.16 + world.y, s, c);
    float x = v.x * c - v.w * s, w = v.x * s + v.w * c;
    sincos(0.10 + 0.03 * sin(flow * 0.7), s, c);
    float2 yz = float2(v.y * c - v.z * s, v.y * s + v.z * c);
    k = 1.0 / (2.05 - w);
    float z = 1.9 - yz.y * k * 0.7;
    return float3(hole.xy + float2(x * 1.45, yz.x) * k / z * 1.55 * hole.z / 0.335, (w + 1.4) / 2.8);
}
#define EDGE 1000
// After the light of the windows come the edges of the cube.
Lit vs_throw(uint id : SV_VertexID, uint inst : SV_InstanceID) {
    if (inst < COUNT * 3) return rays(id, inst, -0.62, 9.0);
    uint e = inst - COUNT * 3, b = e / 8, low = e % 8, bit = 1u << b;
    uint n = (low & (bit - 1)) | ((low & ~(bit - 1)) << 1);
    float3 A = corner(n), B = corner(n | bit);
    float2 c = float2(id & 1, id >> 1) * 2.0 - 1.0, t = normalize(B.xy - A.xy + 1e-5);
    float2 p = (c.x < 0.0 ? A.xy - t * 0.03 : B.xy + t * 0.03) + c.y * 0.03 * float2(-t.y, t.x);
    Lit o;
    o.pos = float4(p.x * 2.0 / wide, -p.y * 2.0, 0.5, 1.0);
    o.q = float2(c.x * (length(B.xy - A.xy) * 0.5 + 0.03), c.y * 0.03);
    o.P = float3(c.x < 0.0 ? A.z : B.z, length(B.xy - A.xy) * 0.5, 0.0);
    o.hue = hash(float2(e, 3.0)); o.i = EDGE;
    return o;
}
float4 ps_throw(Lit o) : SV_TARGET {
    if (o.i < EDGE) return strands(o, 0.62, 3.0);
    float e = length(float2(max(abs(o.q.x) - o.P.y, 0.0), o.q.y)), near = 0.14 + 0.62 * saturate(o.P.x);
    float2 S = (o.pos.xy / size - 0.5) * float2(wide, 1.0);
    float x = length(S - hole.xy) - hole.z, dark = lerp(smoothstep(0.0, 0.02, x), 1.0, smoothstep(0.40, 0.52, near));
    float run = exp(-pow(frac(o.q.x * 1.1 / max(o.P.y, 0.05) - flow * 0.55 + o.hue.x) - 0.5, 2.0) * 90.0);
    float l = near * (0.0011 / (e + 0.0011)) * exp(-e * 46.0) * saturate((0.03 - e) / 0.01) * (0.62 + 0.9 * run) * dark * hole.w * saturate(open_ * 1.5 - 0.2);
    return float4(lerp(lamp.rgb, 1.0, 0.45) * l, 0.0);
}
float4 ps_face(Lit o) : SV_TARGET { return lit_face(o.i, o.q, o.P.xy * focus / o.P.z, o.P.z * 0.75 / size.y / focus, o.hue, hole.xy); }
