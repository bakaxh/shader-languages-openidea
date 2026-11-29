Texture2D AlbedoTexture : register(t0);
SamplerState LinearSampler : register(s0);

struct PS_INPUT {
    float4 Position : SV_POSITION;
    float3 Normal   : NORMAL;
    float2 UV       : TEXCOORD0;
};

float4 PS_MAIN(PS_INPUT input) : SV_Target {
    float3 albedo = AlbedoTexture.Sample(LinearSampler, input.UV).rgb;
    float3 lightDir = normalize(float3(0.4, 0.8, 0.5));
    float diffuse = max(dot(normalize(input.Normal), lightDir), 0.0);
    return float4(albedo * (0.2 + 0.8 * diffuse), 1.0);
}
