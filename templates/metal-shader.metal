#include <metal_stdlib>
using namespace metal;

struct Params {
    float exposure;
};

kernel void shade(
    texture2d<float, access::read> input [[texture(0)]],
    texture2d<float, access::write> output [[texture(1)]],
    constant Params& params [[buffer(0)]],
    uint2 gid [[thread_position_in_grid]])
{
    if (gid.x >= input.get_width() || gid.y >= input.get_height()) {
        return;
    }

    float4 color = input.read(gid) * params.exposure;
    output.write(color, gid);
}
