sampler MaskSampler : register(s0);
sampler EnvSampler : register(s1);
sampler DepthSampler : register(s2);

const float4 cBoxMin : register(c0);
const float4 cBoxMax : register(c1);
const float4 cOrigin : register(c2);
const float4 cTint : register(c3);
const float3 cEyePos : register(c10);
const float4 cLightScale : register(c30);

struct PS_INPUT
{
    float2 uv : TEXCOORD0;
    float3 world : TEXCOORD1;
    float3 normal : TEXCOORD2;
    float fade : TEXCOORD3;
};

float BoxExit(float3 p, float3 d)
{
    float3 safe = d + (abs(d) < 1e-5) * 1e-5;
    float3 inv = 1.0 / safe;
    float3 tf = max((cBoxMax.xyz - p) * inv, (cBoxMin.xyz - p) * inv);
    return max(min(min(tf.x, tf.y), tf.z), 0.0);
}

float3 Refine(float3 p, float3 r, float3 q)
{
    float3 dir = normalize(q - cOrigin.xyz);
    float ratio = texCUBE(DepthSampler, dir).r;
    float3 h = cOrigin.xyz + dir * (ratio * BoxExit(cOrigin.xyz, dir));
    return p + r * max(dot(h - p, r), 0.0);
}

float4 main(PS_INPUT i) : COLOR
{
    float3 n = normalize(i.normal);
    float3 v = normalize(cEyePos - i.world);
    float3 r = reflect(-v, n);
    float3 q = i.world + r * BoxExit(i.world, r);
    q = Refine(i.world, r, q);
    q = Refine(i.world, r, q);
    float3 spec = texCUBE(EnvSampler, q - cOrigin.xyz).rgb;
    spec = lerp(spec, spec * spec, cOrigin.w);
    float4 m = tex2D(MaskSampler, i.uv);
    float mode = cBoxMin.w;
    float mask = 1.0;
    float3 mask3 = float3(1.0, 1.0, 1.0);
    if (mode > 2.5) mask3 = m.rgb;
    else if (mode > 1.5) mask = m.a;
    else if (mode > 0.5) mask = 1.0 - m.a;
    float f = cBoxMax.w + (1.0 - cBoxMax.w) * pow(1.0 - saturate(dot(n, v)), 5.0);
    float3 c = spec * cTint.rgb * mask * mask3 * f * cLightScale.x * i.fade;
    return float4(c, 1.0);
}
