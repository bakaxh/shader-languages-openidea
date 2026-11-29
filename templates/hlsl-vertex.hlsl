cbuffer Constants : register(b0) {
    float4x4 Model : packoffset(c0);
    float4x4 ViewProjection : packoffset(c4);
};

struct VS_INPUT {
    float3 Position : POSITION;
    float3 Normal   : NORMAL;
    float2 UV       : TEXCOORD0;
};

struct VS_OUTPUT {
    float4 Position : SV_POSITION;
    float3 Normal   : NORMAL;
    float2 UV       : TEXCOORD0;
};

VS_OUTPUT VS_MAIN(VS_INPUT input) {
    VS_OUTPUT output;
    output.Position = mul(ViewProjection, mul(Model, float4(input.Position, 1.0)));
    output.Normal = normalize(mul((float3x3)Model, input.Normal));
    output.UV = input.UV;
    return output;
}
